//! The logged-in Codex account as an entry of `usage.json`: what the answers of `codex app-server` mean. Starting the
//! process is up to the app. The answers hold the e-mail and account ids, so they are never logged.

use serde_json::Value;

use chrono::TimeZone;

use crate::account::{CachedUsage, capitalized, usage_detail};
use crate::history::UsageSample;
use crate::share::{SharedAccount, shared_name, short_hash};
use crate::stats_series::{LimitKind, LimitSource};
use crate::text::Lang;

/// Value of `provider` in the usage files.
pub const CODEX: &str = "codex";
const SESSION_MINS: i64 = 300;
const WEEKLY_MINS: i64 = 10_080;

/// Login from the answer to `account/read`.
#[derive(Clone, PartialEq)]
pub struct CodexLogin {
    email: String,
    plan: Option<String>,
}

impl CodexLogin {
    /// `None` without a login and for the ones without a quota of their own (API key, Bedrock).
    pub fn from_answer(answer: &Value) -> Option<Self> {
        let account = answer.get("account")?;
        let text = |key: &str| account.get(key).and_then(Value::as_str);
        if text("type") != Some("chatgpt") {
            return None;
        }
        Some(Self {
            email: text("email").filter(|e| !e.trim().is_empty())?.to_string(),
            plan: text("planType")
                .filter(|p| *p != "unknown")
                .map(capitalized),
        })
    }

    /// The entry with the answer to `account/rateLimits/read`, `None` if that holds no limits.
    pub fn account(&self, answer: &Value, now: f64, lang: Lang) -> Option<SharedAccount> {
        let limits = answer.get("rateLimits").filter(|l| l.is_object())?;
        let (session, session_resets) = window(limits, SESSION_MINS);
        let (weekly, weekly_resets) = window(limits, WEEKLY_MINS);
        let usage = CachedUsage {
            session,
            weekly,
            session_resets,
            weekly_resets,
            at: now,
            ..CachedUsage::default()
        };
        let key = codex_key(&self.email);
        let name = shared_name("", self.plan.as_deref(), &key, lang);
        Some(SharedAccount {
            provider: Some(CODEX.into()),
            ..SharedAccount::new(key, name, self.plan.clone(), &usage)
        })
    }
}

/// Used percent and reset of the window with this length. The position says nothing: a plan can have only one window.
fn window(limits: &Value, minutes: i64) -> (Option<i32>, Option<f64>) {
    let found = ["primary", "secondary"]
        .iter()
        .filter_map(|name| limits.get(name))
        .find(|w| w.get("windowDurationMins").and_then(Value::as_i64) == Some(minutes));
    let Some(w) = found else { return (None, None) };
    let used = w.get("usedPercent").and_then(Value::as_f64);
    let resets = w.get("resetsAt").and_then(Value::as_f64);
    (used.map(|v| v.round() as i32), resets.filter(|t| *t > 0.))
}

/// Account id of a Codex account in the local history. The prefix keeps it apart from the slot ids of Claude accounts.
pub fn codex_sample_id(konto: &str) -> String {
    format!("{CODEX}:{konto}")
}

/// The shared key in a local history id, `None` for a Claude slot.
pub(crate) fn codex_konto(sample_id: &str) -> Option<&str> {
    let konto = sample_id.strip_prefix(CODEX)?.strip_prefix(':')?;
    (konto.len() == 16 && konto.bytes().all(|b| b.is_ascii_hexdigit())).then_some(konto)
}

/// The measurement of a Codex account as a row of the local history.
pub fn codex_sample(account: &SharedAccount) -> UsageSample {
    UsageSample::from_cached(&codex_sample_id(&account.konto), &account.cached())
}

/// The chart of a Codex account in the stats, with the windows its plan has. `None` without any.
pub fn codex_limit_source<Tz: TimeZone>(
    account: &SharedAccount,
    now: f64,
    tz: &Tz,
    lang: Lang,
) -> Option<LimitSource> {
    let current = codex_sample(account);
    let kinds: Vec<LimitKind> = LimitKind::ALL
        .into_iter()
        .filter(|kind| kind.value(&current).is_some())
        .collect();
    let usage = account.cached();
    (!kinds.is_empty()).then(|| LimitSource {
        id: current.account.clone(),
        title: account.menu_name(),
        detail: usage_detail(Some(&usage), usage.session.is_some(), now, tz, lang),
        kinds,
        current: Some(current),
        weekly_resets: usage.weekly_resets,
    })
}

/// Prefixed, so a Claude account with the same e-mail has another key.
pub fn codex_key(email: &str) -> String {
    short_hash(&format!("{CODEX}:{}", email.trim().to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::account_key;
    use serde_json::json;

    const NOW: f64 = 1_798_549_023.4;

    fn login(account: Value) -> Option<CodexLogin> {
        CodexLogin::from_answer(&json!({ "account": account, "requiresOpenaiAuth": true }))
    }

    fn anna() -> CodexLogin {
        login(json!({"type": "chatgpt", "email": "Anna@example.com", "planType": "plus"})).unwrap()
    }

    #[test]
    fn a_claude_and_a_codex_account_with_the_same_email_have_different_keys() {
        // sha256("codex:anna@example.com"), checked with `shasum -a 256`.
        assert_eq!(codex_key(" Anna@Example.com "), "86fd63010bd729e9");
        assert_ne!(
            codex_key("anna@example.com"),
            account_key("anna@example.com")
        );
    }

    #[test]
    fn windows_are_told_apart_by_length_and_not_by_position() {
        let answer = json!({"rateLimits": {
            "primary": {"usedPercent": 12, "windowDurationMins": 10080, "resetsAt": 1_799_106_057},
            "secondary": {"usedPercent": 130, "windowDurationMins": 300, "resetsAt": null},
        }});
        let a = anna().account(&answer, NOW, Lang::En).unwrap();
        assert_eq!(
            (a.session, a.weekly, a.fable),
            (Some(100.), Some(12.), None)
        );
        assert_eq!(
            (a.session_reset, a.weekly_reset),
            (None, Some(1_799_106_057))
        );
        assert_eq!(a.gemessen, 1_798_549_023);
        assert_eq!(a.provider.as_deref(), Some("codex"));
        assert_eq!(a.plan.as_deref(), Some("Plus"));
        assert_eq!(a.name, Some(format!("Plus {}", &a.konto[..4])));

        let only_week = json!({"rateLimits": {
            "primary": {"usedPercent": 5, "windowDurationMins": 10080}, "secondary": null,
        }});
        let a = anna().account(&only_week, NOW, Lang::En).unwrap();
        assert_eq!((a.session, a.weekly), (None, Some(5.)));
        assert!(
            anna()
                .account(&json!({"rateLimits": null}), NOW, Lang::En)
                .is_none()
        );
    }

    #[test]
    fn no_entry_without_a_chatgpt_login() {
        assert!(login(Value::Null).is_none());
        assert!(login(json!({"type": "apiKey"})).is_none());
        assert!(login(json!({"type": "amazonBedrock", "email": "anna@example.com"})).is_none());
        assert!(login(json!({"type": "chatgpt", "email": null, "planType": "plus"})).is_none());
    }
}
