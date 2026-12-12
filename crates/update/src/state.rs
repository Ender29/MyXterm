//! The persisted update state (`<data dir>/updates/state.json`). No secrets, no identifiers. A missing or damaged
//! file is the default state: consent undecided, so nothing automatic happens.
//!
//! The last verified offer is kept as the raw signed bytes and re-verified on load, so editing this file can't
//! make the app offer something unsigned.

use crate::Secs;
use crate::decision::{Decisions, Offer};
use crate::schedule::{Consent, Frequency, Schedule};
use crate::source::Policy;
use crate::verify::{KeyRecord, KeyState};
use crate::version::{self, Version};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Largest state file read.
const STATE_MAX: u64 = 512 * 1024;

/// The outcome of the last check, for the Updates page ("Checked 14:02, verified").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastResult {
    pub at: Secs,
    /// One line, shown as is.
    pub text: String,
    pub ok: bool,
    /// Where the answer came from (host).
    pub source: String,
    /// Signed data was refused, expired or older than seen, or the clock is wrong: "Update check needs attention".
    #[serde(default)]
    pub attention: bool,
}

/// The signed bytes of the last offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedOffer {
    pub metadata: String,
    pub signature: String,
    pub source: String,
    pub verified_at: Secs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct State {
    pub consent: Consent,
    pub frequency: Frequency,
    /// "Include preview builds" as last set by the user (owner decision 3). Read it through [`State::previews`]:
    /// until the user sets the switch ([`State::previews_set`]), a pre-release install follows pre-releases.
    pub include_previews: bool,
    /// The user has set "Include preview builds" themselves. Every state file written before this field existed holds
    /// `include_previews: false` (all fields are saved), which nobody chose, so a missing field means "not set".
    pub previews_set: bool,
    /// "When an update is found: download it, install when I quit". Off by default ("Tell me").
    pub auto_download: bool,
    /// Launch counter for the first-run question (stops counting at 1000).
    pub launches: u32,
    pub schedule: Schedule,
    pub decisions: Decisions,
    /// Remembered key rotations. Kept in its own file (`keys.json`, [`load_keys`]) so a damaged state file can't
    /// make this client forget a rotation.
    #[serde(skip)]
    pub keys: KeyRecord,
    /// The newest signed metadata seen (signing date, version): an older file from any source is "older
    /// information", never an offer (replay of a superseded `latest.json`).
    pub newest_seen: Option<(Secs, String)>,
    pub last_result: Option<LastResult>,
    pub offer: Option<SavedOffer>,
    /// When the build-age notice was last shown.
    pub build_notice_at: Option<Secs>,
    /// The version whose "is available" toast was last shown: the toast appears once per offered version.
    pub toast_shown: Option<String>,
}

impl State {
    /// "Include preview builds" in effect for this copy (BUG-051): a policy lock (`allow_previews = false`) wins; then
    /// the user's own choice once they have set the switch; left untouched, a pre-release install (`0.1.0-rc.3`) gets
    /// pre-releases, since it is on that channel already, and a stable install gets stable releases only.
    pub fn previews(&self, policy: &Policy, installed: &Version) -> bool {
        if policy.allow_previews == Some(false) {
            return false;
        }
        if self.previews_set {
            self.include_previews
        } else {
            self.include_previews || version::is_prerelease(installed)
        }
    }

    /// The user turns "Include preview builds" on or off: from now on that choice is kept, whatever the version.
    pub fn set_previews(&mut self, on: bool) {
        self.include_previews = on;
        self.previews_set = true;
    }

    /// After a check found `offer`: whether to show the one-time "is available" toast for it. Yes once per version,
    /// and only while the offer would show in the status bar (not skipped, not snoozed, not failed here unless it
    /// is a security release). A yes is remembered (persist the state afterwards), so the same version found again by
    /// a later check, or after a restart, never toasts twice; a newer version does.
    pub fn toast_once(&mut self, offer: &Offer, now: Secs) -> bool {
        let v = offer.version.to_string();
        if self.toast_shown.as_deref() == Some(v.as_str())
            || !self.decisions.indicator_visible(offer, now)
        {
            return false;
        }
        self.toast_shown = Some(v);
        true
    }

    /// One more launch (call once per process start).
    pub fn count_launch(&mut self) {
        self.launches = self.launches.saturating_add(1).min(1000);
    }
}

/// Loads the state; anything unreadable is the default.
pub fn load(path: &Path) -> State {
    let Ok(m) = std::fs::metadata(path) else {
        return State::default();
    };
    if m.len() > STATE_MAX {
        return State::default();
    }
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Saves the state atomically.
pub fn save(path: &Path, s: &State) -> std::io::Result<()> {
    let b = serde_json::to_vec_pretty(s).map_err(std::io::Error::other)?;
    crate::swap::write_atomic(path, &b)
}

/// The key-rotation record: missing → none; present but unreadable, oversized or not JSON → damaged (fail closed).
/// Its root signature is checked where it is used ([`crate::verify::verify`]).
pub fn load_keys(path: &Path) -> KeyRecord {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => KeyRecord::None,
        Err(_) => KeyRecord::Damaged,
        Ok(m) if !m.is_file() || m.len() > 16 * 1024 => KeyRecord::Damaged,
        Ok(_) => std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice::<KeyState>(&b).ok())
            .map_or(KeyRecord::Damaged, KeyRecord::Known),
    }
}

/// Writes the key-rotation record (atomically; before the state file, so a crash between the two keeps the key).
pub fn save_keys(path: &Path, k: &KeyState) -> std::io::Result<()> {
    let b = serde_json::to_vec_pretty(k).map_err(std::io::Error::other)?;
    crate::swap::write_atomic(path, &b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_damaged_and_oversized_files_are_the_undecided_default() {
        let dir = tempfile::tempdir().expect("d");
        let p = dir.path().join("state.json");
        assert_eq!(load(&p), State::default());
        assert_eq!(load(&p).consent, Consent::Undecided);
        std::fs::write(&p, "{not json").expect("w");
        assert_eq!(load(&p), State::default());
        std::fs::write(&p, vec![b' '; 600 * 1024]).expect("w");
        assert_eq!(load(&p), State::default());
    }

    #[test]
    fn state_round_trips_and_old_files_keep_defaults() {
        let dir = tempfile::tempdir().expect("d");
        let p = dir.path().join("updates/state.json");
        let mut s = State {
            consent: Consent::On,
            frequency: Frequency::Weekly,
            include_previews: true,
            ..State::default()
        };
        s.count_launch();
        s.schedule.last_success = Some(5);
        save(&p, &s).expect("save");
        assert_eq!(load(&p), s);
        std::fs::write(&p, r#"{"consent":"off"}"#).expect("w");
        let old = load(&p);
        assert_eq!(old.consent, Consent::Off);
        assert_eq!(old.frequency, Frequency::LaunchAndDaily);
        assert!(!old.include_previews && !old.auto_download);
    }

    #[test]
    fn the_key_record_survives_a_damaged_state_file_and_fails_closed_itself() {
        let dir = tempfile::tempdir().expect("d");
        let (st, keys) = (dir.path().join("state.json"), dir.path().join("keys.json"));
        assert_eq!(load_keys(&keys), KeyRecord::None);
        let k = KeyState {
            seq: 3,
            release: "RWQ".into(),
            statement: "s".into(),
            signature: "g".into(),
        };
        save_keys(&keys, &k).expect("save");
        std::fs::write(&st, "{not json").expect("w");
        assert_eq!(load(&st), State::default());
        assert_eq!(
            load_keys(&keys),
            KeyRecord::Known(k),
            "the state file can't take it along"
        );
        std::fs::write(&keys, "{oops").expect("w");
        assert_eq!(load_keys(&keys), KeyRecord::Damaged);
        std::fs::write(&keys, vec![b' '; 20 * 1024]).expect("w");
        assert_eq!(load_keys(&keys), KeyRecord::Damaged);
    }

    fn v(s: &str) -> Version {
        version::parse(s).expect(s)
    }

    #[test]
    fn a_pre_release_install_follows_pre_releases_until_the_user_says_otherwise() {
        let open = Policy::default();
        let locked = Policy {
            allow_previews: Some(false),
            ..Policy::default()
        };
        let (rc, stable) = (v("0.1.0-rc.3"), v("1.2.0"));
        let untouched = State::default();
        assert!(
            untouched.previews(&open, &rc),
            "an RC install is on the RC channel"
        );
        assert!(
            !untouched.previews(&open, &stable),
            "stable installs stay stable"
        );
        assert!(!untouched.previews(&locked, &rc), "the policy lock wins");
        let mut off = State::default();
        off.set_previews(false);
        assert!(!off.previews(&open, &rc), "an explicit off wins");
        let mut on = State::default();
        on.set_previews(true);
        assert!(on.previews(&open, &stable));
        assert!(
            !on.previews(&locked, &stable),
            "the policy lock wins over an explicit on"
        );
        // Files from earlier versions: `include_previews: false` was always written and never chosen.
        let dir = tempfile::tempdir().expect("d");
        let p = dir.path().join("state.json");
        std::fs::write(&p, r#"{"consent":"on","include_previews":false}"#).expect("w");
        let old = load(&p);
        assert!(!old.previews_set);
        assert!(old.previews(&open, &rc) && !old.previews(&open, &stable));
        std::fs::write(&p, r#"{"consent":"on","include_previews":true}"#).expect("w");
        assert!(load(&p).previews(&open, &stable), "an earlier on stays on");
        // The explicit choice survives a save and a load.
        save(&p, &off).expect("save");
        assert!(!load(&p).previews(&open, &rc));
    }

    fn offer(v: &str, severity: crate::metadata::Severity) -> Offer {
        Offer {
            version: version::parse(v).expect(v),
            severity,
            installed_unsafe: false,
        }
    }

    #[test]
    fn the_update_toast_shows_once_per_version_and_never_for_a_skipped_or_snoozed_one() {
        use crate::decision::Snooze;
        use crate::metadata::Severity;
        const NOW: Secs = 1_800_000_000;
        let mut s = State::default();
        let o = offer("0.1.2", Severity::None);
        assert!(s.toast_once(&o, NOW), "first time this version is found");
        assert!(!s.toast_once(&o, NOW + 60), "found again: no second toast");
        // Remembered across a save and a load (a restart, then the daily check finds it again).
        let dir = tempfile::tempdir().expect("d");
        let p = dir.path().join("state.json");
        save(&p, &s).expect("save");
        let mut s = load(&p);
        assert!(!s.toast_once(&o, NOW + 86_400));
        // A newer version toasts once.
        let newer = offer("0.1.3", Severity::None);
        assert!(s.toast_once(&newer, NOW + 2 * 86_400));
        assert!(!s.toast_once(&newer, NOW + 2 * 86_400));
        // Skipped: never.
        let mut s = State::default();
        let skipped = offer("0.2.0", Severity::None);
        s.decisions.skip(&skipped, NOW);
        assert!(!s.toast_once(&skipped, NOW));
        assert_eq!(
            s.toast_shown, None,
            "nothing remembered for a refused toast"
        );
        // Snoozed: not while the snooze runs; once it ends, the toast is still owed (it was never shown).
        let mut s = State::default();
        let snoozed = offer("0.2.1", Severity::None);
        s.decisions.remind_later(&snoozed, Snooze::Day, NOW);
        assert!(!s.toast_once(&snoozed, NOW + 3600));
        assert!(s.toast_once(&snoozed, NOW + 86_400));
        // Files from earlier versions have no field: nothing was shown yet.
        std::fs::write(&p, r#"{"consent":"on"}"#).expect("w");
        assert_eq!(load(&p).toast_shown, None);
    }

    #[test]
    fn launch_counter_saturates() {
        let mut s = State {
            launches: 999,
            ..State::default()
        };
        s.count_launch();
        s.count_launch();
        assert_eq!(s.launches, 1000);
    }
}
