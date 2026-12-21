//! One-time takeover of the settings of the native Mac app (up to 1.90), which kept them in `UserDefaults`. Sessions,
//! groups and the other files already lie in the same profile folder in the same format, and the keychain entries keep
//! their service names, so only the settings have to move into `settings.json`.
//!
//! The old settings are only read, never changed: going back to the old app still works.

use crate::settings::Settings;
use plist::{Dictionary, Value as Plist};
use serde_json::{Map, Number, Value, json};
use std::path::Path;

/// Domain of the settings of the native app; named profiles append `.profile.<name>`.
const DOMAIN: &str = "de.malura.kadrell";
/// Seconds between 1970 and 2001, the epoch of `Date` in a Swift `JSONEncoder`.
const REFERENCE_DATE: f64 = 978_307_200.0;
/// JSON the native app stored as data.
const ACCOUNTS_KEY: &str = "accounts.index";
const MAIN_FRAME_KEY: &str = "NSWindow Frame KadrellMain";

/// Settings of the native app for a profile (`None`: the default one), `None` if it never ran there.
pub fn load(home: &Path, profile: Option<&str>) -> Option<Settings> {
    let suffix = profile.map(|name| format!(".profile.{name}")).unwrap_or_default();
    parse(&std::fs::read(home.join(format!("Library/Preferences/{DOMAIN}{suffix}.plist"))).ok()?)
}

/// Binary or XML, the system writes the binary format.
fn parse(file: &[u8]) -> Option<Settings> {
    let dict = Plist::from_reader(std::io::Cursor::new(file)).ok()?.into_dictionary()?;
    (!dict.is_empty()).then(|| convert(&dict))
}

fn convert(dict: &Dictionary) -> Settings {
    let mut settings = Settings::default();
    for (key, value) in dict {
        let converted = match key.as_str() {
            ACCOUNTS_KEY => value.as_data().and_then(accounts),
            MAIN_FRAME_KEY => value.as_string().and_then(frame),
            // Window state of AppKit, the app does not know it.
            k if k.starts_with("NS") => None,
            _ => plain(value),
        };
        if let Some(v) = converted {
            settings.set(key, v);
        }
    }
    settings
}

/// Text, numbers, switches, lists and maps. Data and dates have no counterpart in `settings.json`.
fn plain(value: &Plist) -> Option<Value> {
    Some(match value {
        Plist::Boolean(b) => Value::Bool(*b),
        Plist::Integer(i) => json!(i.as_signed()?),
        Plist::Real(f) => Value::Number(Number::from_f64(*f)?),
        Plist::String(s) => Value::String(s.clone()),
        Plist::Array(items) => Value::Array(items.iter().map(plain).collect::<Option<_>>()?),
        Plist::Dictionary(map) => Value::Object(map.iter().map(|(k, v)| Some((k.clone(), plain(v)?))).collect::<Option<_>>()?),
        _ => return None,
    })
}

/// The account list as JSON text. The last known usage has other field names and counts its times from 2001.
fn accounts(data: &[u8]) -> Option<Value> {
    let mut list: Vec<Map<String, Value>> = serde_json::from_slice(data).ok()?;
    for account in &mut list {
        if let Some(Value::Object(usage)) = account.get_mut("usage") {
            for (old, new) in [("sessionResets", "session_resets"), ("weeklyResets", "weekly_resets"), ("at", "at")] {
                if let Some(t) = usage.remove(old).and_then(|v| v.as_f64()) {
                    usage.insert(new.into(), json!(t + REFERENCE_DATE));
                }
            }
        }
    }
    serde_json::to_string(&list).ok().map(Value::String)
}

/// `x y width height` of the window and of its screen, counted from the bottom left. The app counts from the top left.
fn frame(text: &str) -> Option<Value> {
    let n: Vec<f64> = text.split_whitespace().map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [x, y, w, h, _, screen_y, _, screen_h] = n[..] else { return None };
    Some(json!([x, screen_y + screen_h - y - h, w, h]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::testutil::TempDir;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>claude.model</key><string>opus</string>
<key>ask.quit</key><false/>
<key>sidebar.width</key><real>310.5</real>
<key>stats.messages</key><integer>4711</integer>
<key>workspace.selected</key><array><string>k1</string><string>k2</string></array>
<key>layout.grid.cols.2</key><array><real>0.4</real><real>0.6</real></array>
<key>hotkeys</key><dict><key>help</key><string>alt+f1</string></dict>
<key>NSWindow Frame KadrellMain</key><string>10 101 1500 900 0 0 2056 1290 </string>
<key>NSWindow Frame KadrellMain.2</key><string>10 101 1500 900 0 0 2056 1290 </string>
<key>NSNavPanelExpandedSizeForOpenMode</key><string>{800, 448}</string>
<key>accounts.index</key><data>DATA</data>
</dict></plist>"#;

    /// `[{"id":"a","alias":"","usage":{"weekly":99,"weeklyResets":1000,"at":500.5}},{"id":"b","alias":"B"}]`
    const ACCOUNTS: &str = "W3siaWQiOiJhIiwiYWxpYXMiOiIiLCJ1c2FnZSI6eyJ3ZWVrbHkiOjk5LCJ3ZWVrbHlSZXNldHMiOjEwMDAsImF0Ijo1MDAuNX19LHsiaWQiOiJiIiwiYWxpYXMiOiJCIn1d";

    fn xml() -> String {
        XML.replace("DATA", ACCOUNTS)
    }

    #[test]
    fn values_keep_their_types() {
        let s = parse(xml().as_bytes()).unwrap();
        assert_eq!(s.claude_model(), "opus");
        assert_eq!(s.get("ask.quit"), Some(&Value::Bool(false)));
        assert_eq!(s.f64_or("sidebar.width", 0.0), 310.5);
        assert_eq!(s.i64_or("stats.messages", 0), 4711);
        assert_eq!(s.strings_or("workspace.selected"), ["k1", "k2"]);
        assert_eq!(s.get("layout.grid.cols.2"), Some(&json!([0.4, 0.6])));
        assert_eq!(s.string_map("hotkeys")["help"], "alt+f1");
    }

    #[test]
    fn only_the_main_window_frame_moves_and_counts_from_the_top() {
        let s = parse(xml().as_bytes()).unwrap();
        assert_eq!(s.get(MAIN_FRAME_KEY), Some(&json!([10.0, 289.0, 1500.0, 900.0])));
        assert!(!s.keys().any(|k| k.starts_with("NS") && k != MAIN_FRAME_KEY));
    }

    #[test]
    fn account_times_count_from_1970() {
        let s = parse(xml().as_bytes()).unwrap();
        let list: Value = serde_json::from_str(&s.accounts_index().unwrap()).unwrap();
        assert_eq!(list[0]["usage"], json!({"weekly": 99, "weekly_resets": 978_308_200.0, "at": 978_307_700.5}));
        assert_eq!(list[1], json!({"id": "b", "alias": "B"}));
    }

    #[test]
    fn reads_the_domain_of_the_profile_below_home() {
        let d = TempDir::new();
        let prefs = d.path().join("Library/Preferences");
        std::fs::create_dir_all(&prefs).unwrap();
        assert_eq!(load(d.path(), None), None, "the native app never ran here");
        std::fs::write(prefs.join("de.malura.kadrell.profile.work.plist"), xml()).unwrap();
        assert_eq!(load(d.path(), None), None);
        assert_eq!(load(d.path(), Some("work")).unwrap().claude_model(), "opus");
    }

    #[test]
    fn garbage_and_empty_domains_import_nothing() {
        assert_eq!(parse(b"nope"), None);
        assert_eq!(parse(br#"<plist version="1.0"><dict/></plist>"#), None);
    }
}
