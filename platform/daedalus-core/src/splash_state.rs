//! The startup splash (Appearance › Show splash screen): the product mark,
//! its languages, the version and a progress line. Shown from the first
//! frame until the app reports it is ready (the project is open and its
//! first index pass has started, or the Welcome screen is up), and never
//! longer than [`MAX_SHOWN`]: the app sends `SplashDone` then if nothing
//! else has. The UI only draws this state.

use std::time::Duration;

/// The longest the splash stays up when nothing reports ready.
pub const MAX_SHOWN: Duration = Duration::from_millis(1500);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SplashState {
    pub visible: bool,
    /// 0..=100; only moves forward.
    pub percent: u8,
    /// What startup is doing ("Opening maze-solver").
    pub status: String,
}

impl SplashState {
    /// Show it if the setting allows (the first frame draws it).
    pub fn start(&mut self, enabled: bool) {
        *self = Self {
            visible: enabled,
            percent: 5,
            status: "Starting".into(),
        };
    }

    /// A startup step. Ignored once the splash is gone; progress never
    /// moves back.
    pub fn progress(&mut self, percent: u8, status: String) {
        if self.visible {
            self.percent = self.percent.max(percent.min(100));
            self.status = status;
        }
    }

    pub fn done(&mut self) {
        self.visible = false;
        self.percent = 100;
    }
}

#[cfg(test)]
mod tests {
    use crate::command::Command;
    use crate::state::AppState;

    #[test]
    fn splash_follows_startup_commands() {
        let mut s = AppState::default();
        assert!(!s.splash.visible, "tests and tools start without one");
        assert!(s.apply(Command::SplashStart).is_empty(), "no effects");
        assert!(s.splash.visible, "on by default");
        s.apply(Command::SplashProgress {
            percent: 60,
            status: "Opening demo".into(),
        });
        assert_eq!(
            (s.splash.percent, s.splash.status.as_str()),
            (60, "Opening demo")
        );
        s.apply(Command::SplashProgress {
            percent: 30,
            status: "Indexing".into(),
        });
        assert_eq!(s.splash.percent, 60, "progress never moves back");
        assert!(s.apply(Command::SplashDone).is_empty());
        assert!(!s.splash.visible);
        s.apply(Command::SplashProgress {
            percent: 90,
            status: "late".into(),
        });
        assert!(
            !s.splash.visible && s.splash.status != "late",
            "gone stays gone"
        );
    }

    #[test]
    fn setting_turns_it_off() {
        let mut s = AppState::default();
        s.config.appearance.show_splash = false;
        s.apply(Command::SplashStart);
        assert!(!s.splash.visible);
    }
}
