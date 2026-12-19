//! Knowing that the computer slept (issue #327, Fable M12 and code review 3).
//!
//! A laptop usually sleeps with live sessions. On wake the links are dead, and a few seconds later (a keepalive, the
//! next key) the panes report them lost, on whatever network the laptop is on now. Those losses must not start
//! automatic tries. The wall clock keeps running in sleep; [`awake`] does not. When the two have drifted apart since
//! the last reading, the computer slept in between, and every loss for [`WAKE_WINDOW`] after that is "slept".

use std::time::{Duration, Instant, SystemTime};

/// Losses this soon after a wake are put down to the sleep, not to the network (longer than a keepalive interval
/// times its count, so the loss that the wake causes is always inside).
pub const WAKE_WINDOW: Duration = Duration::from_secs(3 * 60);

/// The window after a wake for a pane whose dead link is noticed after `keepalive` × (`missed` + 1) at most (Fable
/// recheck R1): never shorter than [`WAKE_WINDOW`], and 30 s beyond the keepalive's worst case.
pub fn wake_window(keepalive: Duration, missed: u32) -> Duration {
    WAKE_WINDOW.max(
        keepalive
            .saturating_mul(missed.saturating_add(1))
            .saturating_add(Duration::from_secs(30)),
    )
}

/// Drift between the wall clock and [`awake`] beyond this means a sleep (a clock step this large counts too, which
/// only stops automatic mode: the safe side).
const DRIFT: Duration = Duration::from_secs(30);

/// Time the computer has been awake, from an arbitrary start: it stops while the computer sleeps. macOS: Rust's
/// `Instant` (CLOCK_UPTIME_RAW); Linux: `Instant` (CLOCK_MONOTONIC, which excludes suspend); Windows:
/// QueryUnbiasedInterruptTime (documented to exclude sleep and hibernation; `Instant` there may include it).
pub fn awake() -> Duration {
    #[cfg(windows)]
    {
        let mut t: u64 = 0;
        // SAFETY: a plain out-parameter of the right type; the call has no other preconditions.
        #[allow(unsafe_code)]
        let ok = unsafe {
            windows_sys::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime(&mut t)
        };
        if ok != 0 {
            // 100 ns units.
            return Duration::from_nanos(t.saturating_mul(100));
        }
    }
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed()
}

/// The app's one sleep detector, fed a reading of both clocks at every loss, every timer and the user's activity.
#[derive(Debug, Default)]
pub struct SleepWatch {
    last: Option<(SystemTime, Duration)>,
    woke_at: Option<Instant>,
}

impl SleepWatch {
    /// A watch with its first reading taken now, so the first loss after a sleep is seen as one even with nothing
    /// observed in between (Fable recheck R1).
    pub fn started(now: Instant, wall: SystemTime, awake: Duration) -> Self {
        let mut s = SleepWatch::default();
        s.observe(now, wall, awake);
        s
    }

    /// Takes a reading. True when the computer slept since the previous one (the wake is then put at `now`).
    pub fn observe(&mut self, now: Instant, wall: SystemTime, awake: Duration) -> bool {
        let slept = self.last.is_some_and(|(w0, a0)| {
            wall.duration_since(w0)
                .is_ok_and(|by_wall| by_wall.saturating_sub(awake.saturating_sub(a0)) > DRIFT)
        });
        self.last = Some((wall, awake));
        if slept {
            self.woke_at = Some(now);
        }
        slept
    }

    /// Whether the last wake was less than [`WAKE_WINDOW`] ago.
    pub fn woke_recently(&self, now: Instant) -> bool {
        self.woke_within(now, WAKE_WINDOW)
    }

    /// Whether the last wake was less than `window` ago ([`wake_window`] for the pane's keepalive).
    pub fn woke_within(&self, now: Instant, window: Duration) -> bool {
        self.woke_at
            .is_some_and(|t| now.saturating_duration_since(t) < window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sleep_is_the_wall_clock_running_ahead_of_the_awake_clock() {
        let (t0, w0) = (Instant::now(), SystemTime::now());
        let mut s = SleepWatch::default();
        assert!(
            !s.observe(t0, w0, Duration::from_secs(100)),
            "first reading"
        );
        // Awake: both clocks move together.
        assert!(!s.observe(t0, w0 + Duration::from_secs(60), Duration::from_secs(160)));
        assert!(!s.woke_recently(t0));
        // An hour of sleep: the wall clock moved an hour, the awake clock 5 s.
        assert!(s.observe(t0, w0 + Duration::from_secs(3665), Duration::from_secs(165)));
        assert!(s.woke_recently(t0));
        assert!(s.woke_recently(t0 + Duration::from_secs(170)));
        assert!(!s.woke_recently(t0 + WAKE_WINDOW));
        // The next reading after the wake is normal again.
        assert!(!s.observe(t0, w0 + Duration::from_secs(3670), Duration::from_secs(170)));
    }

    /// Fable recheck R1a: with a 60 s keepalive the loss comes 180 to 240 s after the wake; it is still the sleep's.
    #[test]
    fn a_loss_within_the_keepalive_after_a_wake_is_the_sleeps() {
        let (t0, w0) = (Instant::now(), SystemTime::now());
        let mut s = SleepWatch::started(t0, w0, Duration::from_secs(100));
        assert!(s.observe(t0, w0 + Duration::from_secs(7200), Duration::from_secs(110)));
        let w = wake_window(Duration::from_secs(60), 3);
        assert_eq!(w, Duration::from_secs(270));
        assert!(
            !s.woke_recently(t0 + Duration::from_secs(200)),
            "the fixed window is too short"
        );
        assert!(s.woke_within(t0 + Duration::from_secs(200), w));
        assert!(!s.woke_within(t0 + w, w));
        // The default keepalive (30 s × 3) is inside the fixed window.
        assert_eq!(wake_window(Duration::from_secs(30), 3), WAKE_WINDOW);
    }

    /// Fable recheck R1b: the app started, sessions opened, lid closed: the first loss after the wake is the first
    /// event, and it is a sleep.
    #[test]
    fn the_first_event_after_a_sleep_is_seen_as_one() {
        let (t0, w0) = (Instant::now(), SystemTime::now());
        let mut s = SleepWatch::started(t0, w0, Duration::from_secs(5));
        assert!(s.observe(t0, w0 + Duration::from_secs(3600), Duration::from_secs(9)));
        assert!(!SleepWatch::default().observe(t0, w0, Duration::from_secs(9)));
    }

    #[test]
    fn the_wall_clock_going_back_is_not_a_sleep() {
        let (t0, w0) = (Instant::now(), SystemTime::now());
        let mut s = SleepWatch::default();
        s.observe(t0, w0, Duration::from_secs(100));
        assert!(!s.observe(t0, w0 - Duration::from_secs(3600), Duration::from_secs(110)));
    }

    #[test]
    fn the_awake_clock_moves_forward() {
        let a = awake();
        std::thread::sleep(Duration::from_millis(5));
        assert!(awake() > a);
    }
}
