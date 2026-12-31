//! Usage exchange with other devices (format: `docs/usage-files.md`). Kadrell writes `usage.json` for this device and
//! reads `usage-alle.json`, the merged view of all devices that a runner puts next to it. Neither file holds a token or
//! an e-mail address, and Kadrell talks to no server for this.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use chrono::TimeZone;

use crate::account::{Account, CachedUsage, MenuItem, capitalized, usage_detail};
use crate::text::Lang;

pub const OWN_FILE: &str = "usage.json";
pub const ALL_FILE: &str = "usage-alle.json";
/// Limits of the receiving side; a longer text or list would get the whole file rejected.
const NAME_MAX: usize = 40;
const PLAN_MAX: usize = 32;
const ACCOUNTS_MAX: usize = 20;

/// One account in either file. Percentages and times (Unix seconds) may be missing. Without `provider` it is a Claude
/// account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SharedAccount {
    pub konto: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    pub name: Option<String>,
    pub plan: Option<String>,
    pub session: Option<f64>,
    pub weekly: Option<f64>,
    pub fable: Option<f64>,
    pub session_reset: Option<i64>,
    pub weekly_reset: Option<i64>,
    pub gemessen: i64,
}

#[derive(Serialize)]
struct OwnFile<'a> {
    aktiv: Option<&'a str>,
    konten: &'a [SharedAccount],
}

impl SharedAccount {
    pub fn cached(&self) -> CachedUsage {
        let pct = |v: Option<f64>| v.map(|v| v.round() as i32);
        CachedUsage {
            session: pct(self.session),
            weekly: pct(self.weekly),
            fable: pct(self.fable),
            session_resets: self.session_reset.map(|t| t as f64),
            weekly_resets: self.weekly_reset.map(|t| t as f64),
            at: self.gemessen as f64,
        }
    }

    /// Whose account it is, `None` for Claude.
    fn foreign_provider(&self) -> Option<&str> {
        self.provider.as_deref().filter(|p| *p != "claude")
    }

    /// Line in the account menu; an account of another provider is marked, so nobody takes it for a Claude account.
    pub(crate) fn menu_name(&self) -> String {
        let name = self.name.as_ref().unwrap_or(&self.konto);
        match self.foreign_provider() {
            Some(provider) => format!("{} · {name}", capitalized(provider)),
            None => name.clone(),
        }
    }

    pub(crate) fn new(key: String, name: String, plan: Option<String>, u: &CachedUsage) -> Self {
        let pct = |v: Option<i32>| v.map(|v| f64::from(v.clamp(0, 100)));
        Self {
            konto: key,
            provider: None,
            name: Some(name),
            plan: plan.map(|p| cut(&p, PLAN_MAX)).filter(|p| !p.contains('@')),
            session: pct(u.session),
            weekly: pct(u.weekly),
            fable: pct(u.fable),
            session_reset: u.session_resets.map(|t| t as i64),
            weekly_reset: u.weekly_resets.map(|t| t as i64),
            gemessen: u.at as i64,
        }
    }
}

/// The same account has the same key on every device: the first 16 hex characters of `sha256(e-mail in lower case)`.
pub fn account_key(email: &str) -> String {
    short_hash(&email.trim().to_lowercase())
}

pub(crate) fn short_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn cut(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// The alias, unless it is empty or holds an `@` (the default alias is the e-mail): then plan and 4 characters of the key.
pub(crate) fn shared_name(alias: &str, plan: Option<&str>, key: &str, lang: Lang) -> String {
    let alias = alias.trim();
    if !alias.is_empty() && !alias.contains('@') {
        return cut(alias, NAME_MAX);
    }
    let plan = plan
        .filter(|p| !p.contains('@'))
        .map_or_else(|| lang.account().to_string(), str::to_string);
    cut(&format!("{plan} {}", &key[..4]), NAME_MAX)
}

/// The login of the `claude` CLI without a slot: e-mail from `.claude.json` and the latest measurement.
pub struct LiveLogin<'a> {
    pub email: &'a str,
    pub usage: CachedUsage,
}

/// Content of `usage.json`: every slot with e-mail and measurement. `live` is set when no slot is active, it is then the
/// active account. `codex` is the logged-in Codex account; it is never `aktiv`, which names the Claude account.
pub fn own_file(
    slots: &[Account],
    active_id: Option<&str>,
    live: Option<LiveLogin>,
    codex: Option<&SharedAccount>,
    lang: Lang,
) -> Vec<u8> {
    let mut active = None;
    let mut accounts: Vec<SharedAccount> = Vec::new();
    if let Some(live) = live {
        let key = account_key(live.email);
        let slot = slots
            .iter()
            .find(|a| a.email.as_deref().is_some_and(|e| account_key(e) == key));
        let plan = slot.and_then(Account::plan_name);
        let name = shared_name(slot.map_or("", |a| &a.alias), plan.as_deref(), &key, lang);
        accounts.push(SharedAccount::new(key.clone(), name, plan, &live.usage));
        active = Some(key);
    }
    for a in slots {
        let Some(email) = a.email.as_deref().filter(|e| !e.is_empty()) else {
            continue;
        };
        let key = account_key(email);
        if active_id == Some(a.id.as_str()) {
            active = Some(key.clone());
        }
        let Some(usage) = &a.usage else { continue };
        if accounts.iter().any(|s| s.konto == key) {
            continue;
        }
        let plan = a.plan_name();
        let name = shared_name(&a.alias, plan.as_deref(), &key, lang);
        accounts.push(SharedAccount::new(key, name, plan, usage));
    }
    // The active account first, so it survives the cut. The Codex account has its own place.
    accounts.sort_by_key(|s| Some(&s.konto) != active.as_ref());
    accounts.truncate(ACCOUNTS_MAX - usize::from(codex.is_some()));
    accounts.extend(codex.cloned());
    let file = OwnFile {
        aktiv: active.as_deref(),
        konten: &accounts,
    };
    serde_json::to_vec(&file).unwrap_or_default()
}

/// Puts the other devices into the account menu: a slot shows their measurement when it is newer than its own, accounts
/// without a slot come back as (name, detail). `skip` holds the keys of this
/// device's accounts that have no slot.
pub fn merge_menu<Tz: TimeZone>(
    menu: &mut [MenuItem],
    slots: &[Account],
    all: &[SharedAccount],
    skip: &[String],
    now: f64,
    tz: &Tz,
    lang: Lang,
) -> Vec<(String, String)> {
    let mut others = Vec::new();
    for shared in all {
        let slot = slots.iter().find(|a| {
            shared.foreign_provider().is_none()
                && a.email
                    .as_deref()
                    .is_some_and(|e| account_key(e) == shared.konto)
        });
        let cached = shared.cached();
        match slot {
            Some(a) => {
                let newer = a.usage.as_ref().is_none_or(|u| cached.at > u.at + 1.0);
                if let Some(item) = menu.iter_mut().find(|m| m.id == a.id).filter(|_| newer) {
                    item.detail = usage_detail(Some(&cached), a.has_session_limit(), now, tz, lang);
                }
            }
            None if skip.contains(&shared.konto) => {}
            None => others.push((
                shared.menu_name(),
                usage_detail(Some(&cached), true, now, tz, lang),
            )),
        }
    }
    others
}

/// Accounts of `usage-alle.json`; a missing or broken file or entry counts as nothing.
pub fn parse_all(data: &[u8]) -> Vec<SharedAccount> {
    let Ok(Value::Object(mut root)) = serde_json::from_slice::<Value>(data) else {
        return Vec::new();
    };
    match root.remove("konten") {
        Some(Value::Array(list)) => list
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect(),
        _ => Vec::new(),
    }
}

/// E-mail of the logged-in account from `.claude.json` (`oauthAccount.emailAddress`).
pub fn claude_json_email(data: &[u8]) -> Option<String> {
    let root: Value = serde_json::from_slice(data).ok()?;
    let email = root.pointer("/oauthAccount/emailAddress")?.as_str()?;
    (!email.is_empty()).then(|| email.to_string())
}

/// `.claude.json` lies next to the data folder, or inside it when `CLAUDE_CONFIG_DIR` moves that folder.
pub fn claude_json_path(home: &str, config_dir: &str) -> PathBuf {
    let default = Path::new(home).join(".claude");
    if Path::new(config_dir) == default {
        Path::new(home).join(".claude.json")
    } else {
        Path::new(config_dir).join(".claude.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(id: &str, alias: &str, email: &str) -> Account {
        Account {
            email: Some(email.into()),
            tier: Some("default_claude_max_20x".into()),
            usage: Some(CachedUsage {
                weekly: Some(104),
                at: 1_800_000_000.5,
                ..CachedUsage::default()
            }),
            ..Account::new(id, alias)
        }
    }

    #[test]
    fn own_file_holds_no_token_and_no_at_sign() {
        let slots = [
            slot("a1", "anna@example.com", "anna@example.com"),
            slot("a2", "Work", "ben@example.org"),
        ];
        let live = LiveLogin {
            email: "carl@example.net",
            usage: CachedUsage::default(),
        };
        let text = String::from_utf8(own_file(&slots, None, Some(live), None, Lang::En)).unwrap();
        for secret in ["@", "example", "token", "Bearer", "a1", "sk-ant"] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
        let anna = account_key("anna@example.com");
        let parsed = parse_all(text.as_bytes());
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].konto, account_key("carl@example.net"));
        assert_eq!(parsed[1].name, Some(format!("Ultra {}", &anna[..4])));
        assert_eq!(parsed[2].name.as_deref(), Some("Work"));
        assert_eq!(
            (parsed[1].weekly, parsed[1].gemessen),
            (Some(100.), 1_800_000_000)
        );
    }

    #[test]
    fn same_key_for_the_same_email_in_another_spelling() {
        let key = account_key("anna@example.com");
        assert_eq!(account_key(" Anna@Example.COM "), key);
        // sha256("anna@example.com"), checked with `sha256sum`.
        assert_eq!(key, "f7d54c22dda5b178");
        assert_ne!(account_key("ben@example.org"), key);
    }

    #[test]
    fn active_slot_is_named_and_slots_without_measurement_are_left_out() {
        let mut fresh = slot("a2", "New", "ben@example.org");
        fresh.usage = None;
        let slots = [slot("a1", "", "anna@example.com"), fresh];
        let text = own_file(&slots, Some("a2"), None, None, Lang::En);
        let root: Value = serde_json::from_slice(&text).unwrap();
        assert_eq!(root["aktiv"], account_key("ben@example.org"));
        assert_eq!(parse_all(&text).len(), 1);
        assert!(parse_all(b"broken").is_empty());
        assert!(parse_all(br#"{"konten":[{"name":"no key"}]}"#).is_empty());
    }

    #[test]
    fn menu_shows_the_newer_measurement_and_accounts_of_other_devices() {
        let slots = [slot("a1", "", "anna@example.com")];
        let mut menu = [MenuItem {
            id: "a1".into(),
            title: "Anna".into(),
            active: true,
            detail: "old".into(),
        }];
        let shared = |email: &str, at: i64| SharedAccount {
            konto: account_key(email),
            name: Some("Ultra 1234".into()),
            weekly: Some(20.),
            gemessen: at,
            ..SharedAccount::default()
        };
        let now = 1_800_000_600.;
        let older = [shared("anna@example.com", 1_799_999_000)];
        merge_menu(&mut menu, &slots, &older, &[], now, &chrono::Utc, Lang::En);
        assert_eq!(menu[0].detail, "old");

        let all = [
            shared("anna@example.com", 1_800_000_300),
            shared("ben@example.org", 1_800_000_000),
            shared("carl@example.net", 1_800_000_000),
        ];
        let carl = account_key("carl@example.net");
        let others = merge_menu(
            &mut menu,
            &slots,
            &all,
            &[carl],
            now,
            &chrono::Utc,
            Lang::En,
        );
        assert!(menu[0].detail.starts_with("7d 20%"), "{}", menu[0].detail);
        assert_eq!(others.len(), 1);
        assert_eq!(others[0].0, "Ultra 1234");
        assert!(others[0].1.starts_with("7d 20%"), "{}", others[0].1);
    }

    fn codex() -> SharedAccount {
        SharedAccount {
            konto: crate::codex_key("anna@example.com"),
            provider: Some("codex".into()),
            name: Some("Plus 1a2b".into()),
            weekly: Some(1.),
            gemessen: 1_800_000_000,
            ..SharedAccount::default()
        }
    }

    #[test]
    fn codex_entry_survives_the_cut_and_leaves_the_rest_as_it_is() {
        let slots: Vec<Account> = (0..25)
            .map(|i| slot(&format!("s{i}"), "Work", &format!("u{i}@example.com")))
            .collect();
        let root = |slots: &[Account], codex: Option<&SharedAccount>| -> Value {
            serde_json::from_slice(&own_file(slots, Some("s7"), None, codex, Lang::En)).unwrap()
        };
        let (without, with) = (root(&slots, None), root(&slots, Some(&codex())));
        assert!(!without.to_string().contains("provider"), "{without}");
        assert_eq!(with["aktiv"], without["aktiv"]);
        let (old, new) = (without["konten"].as_array(), with["konten"].as_array());
        let (old, new) = (old.unwrap(), new.unwrap());
        assert_eq!((old.len(), new.len()), (ACCOUNTS_MAX, ACCOUNTS_MAX));
        assert_eq!(new[..19], old[..19]);
        assert_eq!(new[19]["provider"], "codex");
        assert_eq!(new[19]["fable"], Value::Null);
        // Nobody logged in to Claude: the Codex account does not become the active one.
        assert_eq!(root(&[], Some(&codex()))["aktiv"], Value::Null);
    }

    #[test]
    fn menu_marks_codex_accounts_and_never_gives_them_to_a_claude_slot() {
        let slots = [slot("a1", "", "anna@example.com")];
        let mut menu = [MenuItem {
            id: "a1".into(),
            title: "Anna".into(),
            active: true,
            detail: "old".into(),
        }];
        // Even with the key of the slot it stays a Codex account.
        let same_key = SharedAccount {
            konto: account_key("anna@example.com"),
            gemessen: 1_800_000_300,
            ..codex()
        };
        let claude = SharedAccount {
            konto: "0123456789abcdef".into(),
            provider: Some("claude".into()),
            name: Some("Ultra 0123".into()),
            ..SharedAccount::default()
        };
        let all = [same_key, claude, codex()];
        let own = [crate::codex_key("anna@example.com")];
        let now = 1_800_000_600.;
        let others = merge_menu(&mut menu, &slots, &all, &own, now, &chrono::Utc, Lang::En);
        let names: Vec<&str> = others.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["Codex · Plus 1a2b", "Ultra 0123"]);
        assert_eq!(menu[0].detail, "old");
    }

    #[test]
    fn email_and_path_of_claude_json() {
        let data = br#"{"oauthAccount":{"emailAddress":"anna@example.com"}}"#;
        assert_eq!(claude_json_email(data).as_deref(), Some("anna@example.com"));
        assert_eq!(claude_json_email(b"{}"), None);
        let home = Path::new("/h");
        assert_eq!(
            claude_json_path("/h", &home.join(".claude").to_string_lossy()),
            home.join(".claude.json")
        );
        assert_eq!(
            claude_json_path("/h", "/x"),
            Path::new("/x").join(".claude.json")
        );
    }
}
