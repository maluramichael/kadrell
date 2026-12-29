//! `KADRELL_BACKGROUND=1`: the app runs without ever coming to the front, for tests and scripts that start a real
//! instance while someone works on the machine. No Dock icon, no focus, no visible window; sessions, control channel and
//! quitting work as usual. Every place that shows or raises a window goes through this module.

use std::sync::OnceLock;

use gpui::{ActivationPolicy, App, Application, Window, WindowOptions};

pub const ENV: &str = "KADRELL_BACKGROUND";

fn is_on(value: Option<&str>) -> bool {
    value == Some("1")
}

pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| is_on(std::env::var(ENV).ok().as_deref()))
}

/// The policy has to be set before the event loop runs: macOS brings a regular app to the front while it launches.
pub fn application() -> Application {
    let platform = gpui_platform::current_platform(false);
    if enabled() {
        platform.set_activation_policy(ActivationPolicy::Accessory);
    }
    Application::with_platform(platform)
}

pub fn window_options(options: WindowOptions) -> WindowOptions {
    hidden_if(enabled(), options)
}

fn hidden_if(background: bool, options: WindowOptions) -> WindowOptions {
    WindowOptions { focus: options.focus && !background, show: options.show && !background, ..options }
}

pub fn activate_app(cx: &App) {
    if !enabled() {
        cx.activate(true);
    }
}

pub fn raise(window: &Window) {
    if !enabled() {
        window.activate_window();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_value_one_switches_it_on() {
        assert!(is_on(Some("1")));
        assert!(!is_on(Some("0")) && !is_on(Some("")) && !is_on(None));
    }

    #[test]
    fn windows_stay_hidden_only_in_the_background() {
        let hidden = hidden_if(true, WindowOptions::default());
        assert!(!hidden.focus && !hidden.show);
        let normal = hidden_if(false, WindowOptions::default());
        assert!(normal.focus && normal.show);
    }
}
