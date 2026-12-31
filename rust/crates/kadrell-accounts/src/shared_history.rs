//! The limit history for other devices (`usage-history-shared.jsonl`, format: `docs/usage-files.md`). The local
//! `usage-history.jsonl` names accounts by a slot id that differs on every device, this one uses the shared account key.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::account::Account;
use crate::codex::{codex_konto, codex_sample_id};
use crate::history::UsageSample;
use crate::share::{SharedAccount, account_key, shared_name};
use crate::text::Lang;

pub const HISTORY_FILE: &str = "usage-history-shared.jsonl";
/// Seconds of one step: the whole file holds one line per account and step.
const STEP: i64 = 300;

#[derive(Serialize)]
struct Line<'a> {
    konto: &'a str,
    name: Option<&'a str>,
    gemessen: i64,
    weekly: Option<f64>,
    fable: Option<f64>,
}

/// Id in the local history to shared key and name. Slots without an e-mail have no key and are missing here.
pub struct HistoryKeys(HashMap<String, (String, String)>);

/// Content of the whole file, and what became of the rows it was built from.
#[derive(Debug, PartialEq)]
pub struct HistoryFile {
    pub data: Vec<u8>,
    pub lines: usize,
    /// Rows of a slot that is gone or has no e-mail: nobody knows whose they are.
    pub left_out: usize,
}

impl HistoryKeys {
    pub fn new(slots: &[Account], lang: Lang) -> Self {
        let entry = |a: &Account| {
            let email = a.email.as_deref().filter(|e| !e.trim().is_empty())?;
            let key = account_key(email);
            let name = shared_name(&a.alias, a.plan_name().as_deref(), &key, lang);
            Some((a.id.clone(), (key, name)))
        };
        Self(slots.iter().filter_map(entry).collect())
    }

    /// Adds the names of the Codex accounts read so far.
    pub fn with_codex<'a>(mut self, accounts: impl IntoIterator<Item = &'a SharedAccount>) -> Self {
        for a in accounts {
            let name = a.name.clone().unwrap_or_else(|| a.konto.clone());
            self.0
                .insert(codex_sample_id(&a.konto), (a.konto.clone(), name));
        }
        self
    }

    /// Shared key and name. The local id of a Codex account holds its key, so its rows count even before the first
    /// reading; only the name is missing then.
    fn entry<'a>(&'a self, id: &'a str) -> Option<(&'a str, Option<&'a str>)> {
        match self.0.get(id) {
            Some((konto, name)) => Some((konto, Some(name))),
            None => codex_konto(id).map(|konto| (konto, None)),
        }
    }

    /// One line with its line break, `None` for an unknown slot.
    pub fn line(&self, sample: &UsageSample) -> Option<String> {
        let (konto, name) = self.entry(&sample.account)?;
        let pct = |v: Option<i32>| v.map(|v| f64::from(v.clamp(0, 100)));
        let line = Line {
            konto,
            name,
            gemessen: sample.t as i64,
            weekly: pct(sample.weekly),
            fable: pct(sample.fable),
        };
        serde_json::to_string(&line).ok().map(|l| l + "\n")
    }

    /// The whole history by time, the latest row of an account and step wins.
    pub fn file(&self, samples: &[UsageSample]) -> HistoryFile {
        let mut steps: BTreeMap<(i64, &str), &UsageSample> = BTreeMap::new();
        let mut left_out = 0;
        for sample in samples {
            let Some((konto, _)) = self.entry(&sample.account) else {
                left_out += 1;
                continue;
            };
            let latest = steps
                .entry(((sample.t as i64).div_euclid(STEP), konto))
                .or_insert(sample);
            if sample.t >= latest.t {
                *latest = sample;
            }
        }
        let lines: Vec<String> = steps.values().filter_map(|s| self.line(s)).collect();
        HistoryFile {
            data: lines.concat().into_bytes(),
            lines: lines.len(),
            left_out,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn slot(id: &str, alias: &str, email: Option<&str>) -> Account {
        Account {
            email: email.map(str::to_string),
            tier: Some("default_claude_max_20x".into()),
            ..Account::new(id, alias)
        }
    }

    fn row(t: f64, account: &str, weekly: i32) -> UsageSample {
        UsageSample {
            session: Some(3),
            weekly: Some(weekly),
            ..UsageSample::new(t, account)
        }
    }

    #[test]
    fn codex_rows_keep_their_key_with_and_without_a_reading() {
        let key = "86fd63010bd729e9";
        let samples = [
            row(600.0, &codex_sample_id(key), 6),
            row(900.0, "codex:anna@example.com", 7),
        ];
        let file = HistoryKeys::new(&[], Lang::En).file(&samples);
        assert_eq!((file.lines, file.left_out), (1, 1));
        let expected =
            json!({"konto": key, "name": null, "gemessen": 600, "weekly": 6.0, "fable": null});
        assert_eq!(parsed(&file), [expected]);
        let account = SharedAccount {
            konto: key.into(),
            name: Some("Plus 86fd".into()),
            ..Default::default()
        };
        let keys = HistoryKeys::new(&[], Lang::En).with_codex([&account]);
        assert_eq!(parsed(&keys.file(&samples))[0]["name"], "Plus 86fd");
    }

    fn parsed(file: &HistoryFile) -> Vec<Value> {
        let text = std::str::from_utf8(&file.data).unwrap();
        text.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn file_holds_no_at_sign_and_only_the_agreed_fields() {
        let slots = [slot("a1", "anna@example.com", Some("anna@example.com"))];
        let file = HistoryKeys::new(&slots, Lang::En).file(&[row(1_797_540_458.7, "a1", 104)]);
        let text = String::from_utf8(file.data.clone()).unwrap();
        for secret in ["@", "example", "token", "sk-ant", "a1", "session"] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
        let key = account_key("anna@example.com");
        let expected = json!({"konto": key, "name": format!("Ultra {}", &key[..4]), "gemessen": 1_797_540_458,
            "weekly": 100.0, "fable": null});
        assert_eq!(parsed(&file), [expected]);
    }

    #[test]
    fn latest_row_of_a_step_wins_in_any_order() {
        let slots = [
            slot("a1", "Work", Some("anna@example.com")),
            slot("a2", "Home", Some("ben@example.org")),
        ];
        let rows = [
            row(900., "a1", 5),
            row(599., "a1", 4),
            row(301., "a1", 3),
            row(400., "a2", 9),
        ];
        let file = HistoryKeys::new(&slots, Lang::En).file(&rows);
        assert_eq!((file.lines, file.left_out), (3, 0));
        let mut values: Vec<_> = parsed(&file)
            .iter()
            .map(|l| (l["gemessen"].as_i64().unwrap(), l["weekly"].as_f64()))
            .collect();
        assert_eq!(values.pop(), Some((900, Some(5.))), "sorted by step");
        values.sort_by_key(|v| v.0);
        assert_eq!(values, [(400, Some(9.)), (599, Some(4.))]);
    }

    #[test]
    fn rows_of_an_unknown_slot_or_without_email_are_counted_and_left_out() {
        let slots = [
            slot("a1", "Work", Some("anna@example.com")),
            slot("a2", "New", None),
        ];
        let rows = [
            row(1., "current", 1),
            row(2., "a2", 2),
            row(3., "a1", 3),
            row(4., "gone", 4),
        ];
        let keys = HistoryKeys::new(&slots, Lang::En);
        let file = keys.file(&rows);
        assert_eq!((file.lines, file.left_out), (1, 3));
        assert_eq!(keys.line(&rows[0]), None);
    }
}
