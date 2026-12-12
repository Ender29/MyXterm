//! When a check may run (UPDATE_SYSTEM.md "Consent and timing"). Pure: every time is passed in.
//!
//! - **Consent first**: until the first-run question is answered the state is [`Consent::Undecided`] and nothing
//!   automatic happens. A manual "Check now" is the user asking, so it is allowed in any consent state.
//! - **Automatic**: 10–60 s after the first frame if the last success is older than 6 h ("At launch and daily"),
//!   then one timer for the next due time. **Hard floor 1 h** between automatic attempts, measured from the last
//!   *attempt* (persisted before the request leaves), so a crash loop can't turn into a request loop.
//! - **Failures** back off 1 h → 6 h → 24 h, silently. Manual checks at most once a minute.
//! - The network module takes a [`Permit`]; only [`gate`] and [`download_permit`] make one.

use crate::Secs;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const HOUR: Secs = 3600;
pub const DAY: Secs = 24 * HOUR;
/// No two automatic attempts closer than this, ever.
pub const FLOOR: Secs = HOUR;
/// "Check now" at most this often.
pub const MANUAL_MIN: Secs = 60;
/// At launch, check only if the last success is older than this.
pub const LAUNCH_STALE: Secs = 6 * HOUR;

/// The first-run answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Consent {
    #[default]
    Undecided,
    On,
    Off,
}

/// Settings → Updates → "Check for updates".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Frequency {
    #[default]
    LaunchAndDaily,
    Daily,
    Weekly,
    OnlyWhenAsked,
    Off,
}

impl Frequency {
    pub const ALL: [Frequency; 5] = [
        Frequency::LaunchAndDaily,
        Frequency::Daily,
        Frequency::Weekly,
        Frequency::OnlyWhenAsked,
        Frequency::Off,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Frequency::LaunchAndDaily => "At launch and daily",
            Frequency::Daily => "Daily",
            Frequency::Weekly => "Weekly",
            Frequency::OnlyWhenAsked => "Only when I ask",
            Frequency::Off => "Off",
        }
    }

    fn interval(self) -> Option<Secs> {
        match self {
            Frequency::LaunchAndDaily | Frequency::Daily => Some(DAY),
            Frequency::Weekly => Some(7 * DAY),
            Frequency::OnlyWhenAsked | Frequency::Off => None,
        }
    }
}

/// Persisted timing state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Schedule {
    pub last_success: Option<Secs>,
    /// Stamped (and saved) before any automatic or manual request leaves.
    pub last_attempt: Option<Secs>,
    pub failures: u32,
    pub last_manual: Option<Secs>,
}

impl Schedule {
    /// Times in the future (the clock was set back, or the file was edited) count as absent, so they can't block
    /// automatic checks until the clock catches up.
    pub fn sanitized(&self, now: Secs) -> Schedule {
        let past = |t: Option<Secs>| t.filter(|t| *t <= now);
        Schedule {
            last_success: past(self.last_success),
            last_attempt: past(self.last_attempt),
            failures: self.failures,
            last_manual: past(self.last_manual),
        }
    }

    /// Call (and persist) before the request leaves.
    pub fn attempt(&mut self, now: Secs, trigger: Trigger) {
        self.last_attempt = Some(now);
        if trigger == Trigger::Manual {
            self.last_manual = Some(now);
        }
    }

    pub fn succeeded(&mut self, now: Secs) {
        self.last_success = Some(now);
        self.failures = 0;
    }

    pub fn failed(&mut self) {
        self.failures = (self.failures + 1).min(3);
    }
}

/// What started a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The one-shot 10–60 s after the first frame.
    Launch,
    /// The daily OS timer (or a re-evaluation on wake).
    Timer,
    /// "Check now".
    Manual,
}

/// Facts outside the update state that forbid network use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Environment {
    /// Air-gapped / offline mode, or the OS reports no network.
    pub offline: bool,
    /// Policy turns checks off (manual included).
    pub policy_off: bool,
    /// The checker isn't in this build, or there are no signing keys.
    pub unavailable: bool,
}

/// Proof that the schedule allowed one request. Only this module can make one (`Seal` is private).
#[derive(Debug)]
pub struct Permit {
    pub trigger: Trigger,
    #[allow(dead_code)]
    seal: Seal,
}

#[derive(Debug)]
struct Seal;

impl Permit {
    /// For tests of the network module in this crate (never reachable from outside).
    #[cfg(all(test, feature = "checker"))]
    pub(crate) fn test() -> Permit {
        Permit {
            trigger: Trigger::Manual,
            seal: Seal,
        }
    }
}

/// The schedule's answer.
#[derive(Debug)]
pub enum Gate {
    Allowed(Permit),
    /// Not before this time.
    NotYet(Secs),
    /// Not at all (with the reason shown on the Updates page).
    Refused(&'static str),
}

/// Exponential-ish backoff after `failures` consecutive failures.
pub fn backoff(failures: u32) -> Secs {
    match failures {
        0 => 0,
        1 => HOUR,
        2 => 6 * HOUR,
        _ => DAY,
    }
}

fn refused(
    consent: Consent,
    freq: Frequency,
    env: Environment,
    trigger: Trigger,
) -> Option<&'static str> {
    if env.unavailable {
        return Some("Updates are not available in this build.");
    }
    if env.policy_off {
        return Some("Update checks are turned off by your organisation.");
    }
    if env.offline {
        return Some("Offline: no update checks are made.");
    }
    if trigger == Trigger::Manual {
        return None;
    }
    match consent {
        Consent::Undecided => Some("You have not chosen yet."),
        Consent::Off => Some("Update checks are off."),
        Consent::On if freq.interval().is_none() => Some("Checks run only when you ask."),
        Consent::On => None,
    }
}

/// When the next automatic check is due (`None`: never automatically).
pub fn next_due(consent: Consent, freq: Frequency, s: &Schedule, env: Environment) -> Option<Secs> {
    if refused(consent, freq, env, Trigger::Timer).is_some() {
        return None;
    }
    let interval = freq.interval()?;
    let floor = s.last_attempt.map_or(Secs::MIN, |a| a + FLOOR);
    let base = if s.failures > 0 {
        s.last_attempt
            .map_or(Secs::MIN, |a| a + backoff(s.failures))
    } else {
        s.last_success.map_or(Secs::MIN, |t| t + interval)
    };
    Some(base.max(floor))
}

/// Whether a check may run now for `trigger`.
pub fn gate(
    consent: Consent,
    freq: Frequency,
    s: &Schedule,
    env: Environment,
    trigger: Trigger,
    now: Secs,
) -> Gate {
    if let Some(why) = refused(consent, freq, env, trigger) {
        return Gate::Refused(why);
    }
    let s = &s.sanitized(now);
    let allowed = Gate::Allowed(Permit {
        trigger,
        seal: Seal,
    });
    match trigger {
        Trigger::Manual => match s.last_manual {
            Some(t) if now >= t && now - t < MANUAL_MIN => Gate::NotYet(t + MANUAL_MIN),
            _ => allowed,
        },
        Trigger::Launch | Trigger::Timer => {
            let floor = s.last_attempt.map(|a| a + FLOOR);
            if let Some(f) = floor
                && now < f
            {
                return Gate::NotYet(f);
            }
            // "Every run": a launch checks when the last success is older than 6 h (At launch and daily).
            let launch_stale = trigger == Trigger::Launch
                && freq == Frequency::LaunchAndDaily
                && s.failures == 0
                && s.last_success
                    .is_none_or(|t| now - t >= LAUNCH_STALE || now < t);
            if launch_stale {
                return allowed;
            }
            match next_due(consent, freq, s, env) {
                Some(due) if now >= due => allowed,
                Some(due) => Gate::NotYet(due),
                None => Gate::Refused("Checks run only when you ask."),
            }
        }
    }
}

/// A permit to download an artifact the user chose to install (a user action; still never while offline).
pub fn download_permit(env: Environment) -> Option<Permit> {
    (!env.offline && !env.policy_off && !env.unavailable).then_some(Permit {
        trigger: Trigger::Manual,
        seal: Seal,
    })
}

/// The launch check's delay after the first frame: 10–60 s, from any random-ish `seed`.
pub fn launch_delay(seed: u64) -> Duration {
    Duration::from_secs(10 + seed % 51)
}

/// The launch at which an unanswered consent question comes back for the first time after launch 5.
pub const STRIP_LATER_FIRST: u32 = 20;
/// After that, it comes back every this many launches while still unanswered.
pub const STRIP_LATER_EVERY: u32 = 30;

/// Whether to show the first-run consent strip: undecided, not preset by policy or packaging, and this is the
/// first launch, the fifth, the 20th, then every 30th (50, 80, 110…). Left unanswered, the question used to stop
/// after the fifth launch and automatic checks never started (owner report); it still never repeats often, and an
/// answer (either one) ends it for good. The launch counter stops at 1000, which is not on the schedule, so a
/// saturated counter never shows it at every launch.
pub fn show_consent_strip(consent: Consent, launches: u32, preset: bool) -> bool {
    let due = launches == 1
        || launches == 5
        || (launches >= STRIP_LATER_FIRST
            && (launches - STRIP_LATER_FIRST).is_multiple_of(STRIP_LATER_EVERY));
    consent == Consent::Undecided && !preset && due
}

/// The build-age notice (no network): at 180 days old with checks off or undecided, then every 90 days.
pub fn build_age_notice(
    build_date: Option<Secs>,
    now: Secs,
    consent: Consent,
    freq: Frequency,
    last_shown: Option<Secs>,
) -> bool {
    let Some(built) = build_date else {
        return false;
    };
    let checking = consent == Consent::On && freq != Frequency::Off;
    !checking && now - built >= 180 * DAY && last_shown.is_none_or(|t| now - t >= 90 * DAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: Secs = 1_800_000_000;
    const ON: Consent = Consent::On;
    const DAILY: Frequency = Frequency::LaunchAndDaily;

    fn ok(g: &Gate) -> bool {
        matches!(g, Gate::Allowed(_))
    }

    #[test]
    fn nothing_automatic_happens_before_consent() {
        let s = Schedule::default();
        let env = Environment::default();
        for c in [Consent::Undecided, Consent::Off] {
            for t in [Trigger::Launch, Trigger::Timer] {
                assert!(
                    matches!(gate(c, DAILY, &s, env, t, T0), Gate::Refused(_)),
                    "{c:?} {t:?}"
                );
            }
            assert_eq!(next_due(c, DAILY, &s, env), None);
        }
        // The user asking is consent for that one check.
        assert!(ok(&gate(
            Consent::Undecided,
            DAILY,
            &s,
            env,
            Trigger::Manual,
            T0
        )));
    }

    #[test]
    fn offline_policy_and_unavailable_builds_refuse_everything() {
        let s = Schedule::default();
        for env in [
            Environment {
                offline: true,
                ..Default::default()
            },
            Environment {
                policy_off: true,
                ..Default::default()
            },
            Environment {
                unavailable: true,
                ..Default::default()
            },
        ] {
            for t in [Trigger::Launch, Trigger::Timer, Trigger::Manual] {
                assert!(matches!(gate(ON, DAILY, &s, env, t, T0), Gate::Refused(_)));
            }
            assert!(download_permit(env).is_none());
        }
        assert!(download_permit(Environment::default()).is_some());
    }

    #[test]
    fn launch_checks_only_when_the_last_success_is_older_than_6h() {
        let env = Environment::default();
        let mut s = Schedule::default();
        assert!(
            ok(&gate(ON, DAILY, &s, env, Trigger::Launch, T0)),
            "never checked"
        );
        s.attempt(T0, Trigger::Launch);
        s.succeeded(T0);
        let later = T0 + 5 * HOUR;
        assert!(
            matches!(gate(ON, DAILY, &s, env, Trigger::Launch, later), Gate::NotYet(t) if t == T0 + DAY)
        );
        assert!(ok(&gate(
            ON,
            DAILY,
            &s,
            env,
            Trigger::Launch,
            T0 + 6 * HOUR
        )));
        // "Daily" doesn't check at every launch, only when a day has passed.
        assert!(matches!(
            gate(
                ON,
                Frequency::Daily,
                &s,
                env,
                Trigger::Launch,
                T0 + 7 * HOUR
            ),
            Gate::NotYet(_)
        ));
        assert!(ok(&gate(
            ON,
            Frequency::Weekly,
            &s,
            env,
            Trigger::Timer,
            T0 + 7 * DAY
        )));
        assert!(matches!(
            gate(
                ON,
                Frequency::OnlyWhenAsked,
                &s,
                env,
                Trigger::Timer,
                T0 + 30 * DAY
            ),
            Gate::Refused(_)
        ));
    }

    #[test]
    fn one_hour_floor_holds_under_a_crash_loop() {
        // The app crashes 10 s after every launch, 200 times in a row, relaunching at once. Each launch that is
        // allowed stamps last_attempt (persisted) before its request.
        let env = Environment::default();
        let mut s = Schedule::default();
        let mut requests = Vec::new();
        let mut now = T0;
        for _ in 0..200 {
            now += 15;
            if let Gate::Allowed(_) = gate(ON, DAILY, &s, env, Trigger::Launch, now) {
                s.attempt(now, Trigger::Launch);
                requests.push(now);
                // The check itself fails (crash before the answer, or the network is down).
                s.failed();
            }
        }
        assert_eq!(requests.len(), 1, "50 minutes of crash loop: one request");
        for pair in requests.windows(2) {
            assert!(pair[1] - pair[0] >= FLOOR);
        }
        // Even with a "successful" check each time, the floor holds.
        let mut s = Schedule::default();
        let mut last = None;
        let mut now = T0;
        for _ in 0..2000 {
            now += 30;
            if let Gate::Allowed(_) = gate(ON, DAILY, &s, env, Trigger::Launch, now) {
                if let Some(l) = last {
                    assert!(now - l >= FLOOR);
                }
                s.attempt(now, Trigger::Launch);
                s.succeeded(now);
                last = Some(now);
            }
        }
    }

    #[test]
    fn failures_back_off_1h_6h_24h() {
        let env = Environment::default();
        let mut s = Schedule::default();
        s.attempt(T0, Trigger::Timer);
        s.failed();
        assert_eq!(next_due(ON, DAILY, &s, env), Some(T0 + HOUR));
        s.attempt(T0 + HOUR, Trigger::Timer);
        s.failed();
        assert_eq!(next_due(ON, DAILY, &s, env), Some(T0 + 7 * HOUR));
        s.attempt(T0 + 7 * HOUR, Trigger::Timer);
        s.failed();
        assert_eq!(next_due(ON, DAILY, &s, env), Some(T0 + 31 * HOUR));
        s.failed();
        assert_eq!(s.failures, 3, "capped");
        assert_eq!(backoff(9), DAY);
        // A failed state doesn't let a launch skip the backoff.
        assert!(matches!(
            gate(ON, DAILY, &s, env, Trigger::Launch, T0 + 8 * HOUR),
            Gate::NotYet(_)
        ));
        s.succeeded(T0 + 31 * HOUR);
        assert_eq!(s.failures, 0);
    }

    #[test]
    fn manual_checks_at_most_once_a_minute() {
        let env = Environment::default();
        let mut s = Schedule::default();
        assert!(ok(&gate(ON, DAILY, &s, env, Trigger::Manual, T0)));
        s.attempt(T0, Trigger::Manual);
        assert!(
            matches!(gate(ON, DAILY, &s, env, Trigger::Manual, T0 + 59), Gate::NotYet(t) if t == T0 + 60)
        );
        assert!(ok(&gate(ON, DAILY, &s, env, Trigger::Manual, T0 + 60)));
        // A manual check also counts for the automatic floor.
        assert!(matches!(
            gate(ON, DAILY, &s, env, Trigger::Timer, T0 + 120),
            Gate::NotYet(_)
        ));
    }

    #[test]
    fn the_consent_strip_returns_at_launch_1_5_20_then_every_30() {
        let shown: Vec<u32> = (1..=200)
            .filter(|&n| show_consent_strip(Consent::Undecided, n, false))
            .collect();
        assert_eq!(shown, [1, 5, 20, 50, 80, 110, 140, 170, 200]);
        assert!(!show_consent_strip(Consent::On, 1, false));
        assert!(!show_consent_strip(Consent::Off, 5, false));
        for n in [1, 5, 20, 50, 80] {
            assert!(!show_consent_strip(Consent::On, n, false), "answered: {n}");
            assert!(!show_consent_strip(Consent::Off, n, false), "answered: {n}");
            assert!(
                !show_consent_strip(Consent::Undecided, n, true),
                "policy / package preset: {n}"
            );
        }
        // The launch counter saturates at 1000 (State::count_launch): that value is off the schedule, so a very old
        // profile isn't asked at every launch.
        assert!(!show_consent_strip(Consent::Undecided, 1000, false));
        assert!(show_consent_strip(Consent::Undecided, 980, false));
    }

    #[test]
    fn build_age_notice_at_180_days_then_every_90() {
        let built = Some(T0);
        let u = Consent::Undecided;
        assert!(!build_age_notice(built, T0 + 179 * DAY, u, DAILY, None));
        assert!(build_age_notice(built, T0 + 180 * DAY, u, DAILY, None));
        assert!(!build_age_notice(
            built,
            T0 + 200 * DAY,
            u,
            DAILY,
            Some(T0 + 180 * DAY)
        ));
        assert!(build_age_notice(
            built,
            T0 + 270 * DAY,
            u,
            DAILY,
            Some(T0 + 180 * DAY)
        ));
        assert!(
            !build_age_notice(built, T0 + 400 * DAY, ON, DAILY, None),
            "checks are on"
        );
        assert!(build_age_notice(
            built,
            T0 + 400 * DAY,
            ON,
            Frequency::Off,
            None
        ));
        assert!(!build_age_notice(None, T0, u, DAILY, None));
    }

    #[test]
    fn launch_delay_is_10_to_60_seconds() {
        for seed in 0..500 {
            let d = launch_delay(seed).as_secs();
            assert!((10..=60).contains(&d));
        }
        assert_eq!(launch_delay(50).as_secs(), 60);
    }

    #[test]
    fn a_last_attempt_in_the_future_does_not_block_checks() {
        let now: Secs = 1_800_000_000;
        let s = Schedule {
            last_attempt: Some(now + 30 * DAY),
            last_success: Some(now + 30 * DAY),
            ..Schedule::default()
        };
        assert!(matches!(
            gate(
                Consent::On,
                Frequency::Daily,
                &s,
                Environment::default(),
                Trigger::Timer,
                now
            ),
            Gate::Allowed(_)
        ));
    }
}
