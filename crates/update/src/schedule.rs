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

/// The first later ask: this long after the first launch (Fable review F3: launches are the wrong clock; a user who
/// keeps the app open for weeks launches it rarely, one who opens it ten times a day launches it constantly).
pub const STRIP_LATER_FIRST: Secs = 30 * DAY;
/// The second later ask: this long after the first one. Then never.
pub const STRIP_LATER_NEXT: Secs = 90 * DAY;
/// How many later asks there are after launches 1 and 5.
pub const STRIP_LATER_MAX: u32 = 2;

/// When the first-run question was asked beyond launches 1 and 5 (persisted in the state).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StripAsks {
    /// The first launch this profile recorded (a profile from before this field: its first launch since then).
    pub first_launch: Option<Secs>,
    /// Later asks already made (at most [`STRIP_LATER_MAX`]).
    pub later: u32,
    /// When the last later ask was made.
    pub last_later: Option<Secs>,
}

/// Why the strip shows at this launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strip {
    No,
    /// Launch 1 or 5.
    Launch,
    /// A time-gated later ask (record it with [`StripAsks::asked_later`]).
    Later,
}

impl StripAsks {
    /// Call once per launch, before [`consent_strip`].
    pub fn note_launch(&mut self, now: Secs) {
        if self.first_launch.is_none_or(|t| t > now) {
            self.first_launch = Some(now);
        }
    }

    /// A later ask was shown at `now`.
    pub fn asked_later(&mut self, now: Secs) {
        self.later = (self.later + 1).min(STRIP_LATER_MAX);
        self.last_later = Some(now);
    }

    fn later_due(&self, now: Secs) -> bool {
        let since = |t: Option<Secs>, gap: Secs| t.is_some_and(|t| now >= t && now - t >= gap);
        match self.later {
            0 => since(self.first_launch, STRIP_LATER_FIRST),
            1 => since(self.last_later, STRIP_LATER_NEXT),
            _ => false,
        }
    }
}

/// Whether to show the first-run consent strip, evaluated at launch only (no timer): undecided and not preset by
/// policy or packaging, at the first and the fifth launch, then at most twice more: at the first launch 30 days or
/// more after the first one, then 90 days or more after that ask; then never. Left unanswered, the question used to
/// stop after launch 5 and automatic checks never started (owner report); unbounded repetition would be nagging.
/// After the last ask the build-age notice and the Updates page's question after "Check now" carry it. Any answer
/// ends it for good. A clock set back never brings a later ask early.
pub fn consent_strip(
    consent: Consent,
    launches: u32,
    preset: bool,
    asks: &StripAsks,
    now: Secs,
) -> Strip {
    if consent != Consent::Undecided || preset {
        Strip::No
    } else if launches == 1 || launches == 5 {
        Strip::Launch
    } else if asks.later_due(now) {
        Strip::Later
    } else {
        Strip::No
    }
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

    /// Simulates one launch a day (or `per_day` launches a day) and returns the launch numbers that showed the strip.
    fn strip_launches(per_day: u32, days: u32) -> Vec<(u32, Secs)> {
        let mut asks = StripAsks::default();
        let mut shown = Vec::new();
        let mut launches = 0u32;
        for d in 0..days {
            for k in 0..per_day {
                let now = T0 + Secs::from(d) * DAY + Secs::from(k) * HOUR;
                launches = (launches + 1).min(1000);
                asks.note_launch(now);
                match consent_strip(Consent::Undecided, launches, false, &asks, now) {
                    Strip::No => {}
                    Strip::Launch => shown.push((launches, (now - T0) / DAY)),
                    Strip::Later => {
                        asks.asked_later(now);
                        shown.push((launches, (now - T0) / DAY));
                    }
                }
            }
        }
        shown
    }

    #[test]
    fn the_consent_strip_shows_at_launch_1_and_5_then_twice_by_time_then_never() {
        // One launch a day for three years: launch 1, 5, day 30, day 120, then never.
        assert_eq!(
            strip_launches(1, 3 * 365),
            [(1, 0), (5, 4), (31, 30), (121, 120)]
        );
        // Ten launches a day: still only four asks in total (no nagging for frequent launchers).
        assert_eq!(
            strip_launches(10, 400),
            [(1, 0), (5, 0), (301, 30), (1000, 120)]
        );
        // The app kept open for months: few launches, the time-gated asks still come.
        let mut asks = StripAsks::default();
        asks.note_launch(T0);
        assert_eq!(
            consent_strip(Consent::Undecided, 2, false, &asks, T0 + 29 * DAY),
            Strip::No
        );
        assert_eq!(
            consent_strip(Consent::Undecided, 2, false, &asks, T0 + 45 * DAY),
            Strip::Later
        );
        asks.asked_later(T0 + 45 * DAY);
        assert_eq!(
            consent_strip(Consent::Undecided, 3, false, &asks, T0 + 100 * DAY),
            Strip::No
        );
        assert_eq!(
            consent_strip(Consent::Undecided, 3, false, &asks, T0 + 135 * DAY),
            Strip::Later
        );
        asks.asked_later(T0 + 135 * DAY);
        assert_eq!(asks.later, STRIP_LATER_MAX);
        assert_eq!(
            consent_strip(Consent::Undecided, 4, false, &asks, T0 + 3000 * DAY),
            Strip::No,
            "then never"
        );
        // Answered, or decided by policy / package: never.
        let mut fresh = StripAsks::default();
        fresh.note_launch(T0);
        for (n, at) in [(1, T0), (5, T0), (6, T0 + 40 * DAY)] {
            for c in [Consent::On, Consent::Off] {
                assert_eq!(consent_strip(c, n, false, &fresh, at), Strip::No);
            }
            assert_eq!(
                consent_strip(Consent::Undecided, n, true, &fresh, at),
                Strip::No,
                "policy / package preset"
            );
        }
        // A clock set back never brings a later ask early, and a first launch "in the future" is reset.
        let mut back = StripAsks::default();
        back.note_launch(T0 + 400 * DAY);
        back.note_launch(T0);
        assert_eq!(back.first_launch, Some(T0));
        assert_eq!(
            consent_strip(Consent::Undecided, 7, false, &back, T0 + 10 * DAY),
            Strip::No
        );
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
