//! Reads the logged-in Codex account with `codex app-server` (one JSON per line over stdio) for `usage.json`.
//!
//! Every reading starts the process, asks two questions and ends it again, on a thread of its own: a hanging Codex holds
//! up neither the interface nor the usage of the Claude accounts. The answers hold the e-mail and account ids, so errors
//! here name only the step and never the text. `~/.codex/auth.json` is not touched.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, channel};
use std::time::{Duration, Instant};

use kadrell_accounts::{CodexLogin, Lang, SharedAccount};
use kadrell_ext::sys::{KillGroup, configure};
use serde_json::{Value, json};

use crate::models::{codex, pi};

/// For the whole reading; it takes 1 to 2 seconds.
const TIMEOUT: Duration = Duration::from_secs(20);
/// How long the process may take to end once its stdin is closed.
const END_TIMEOUT: Duration = Duration::from_secs(2);
pub(crate) const HOME_KEY: &str = "codex.accountHome";

/// `Ok(None)`: no Codex, or nobody logged in with a ChatGPT plan. `Err`: no answer this time.
pub type Reading = Result<Option<SharedAccount>, &'static str>;
pub type Reader = Arc<dyn Fn(f64, Lang) -> Reading + Send + Sync>;

/// Searches `codex` anew for every reading, so an installation counts without a restart.
pub fn reader(env: BTreeMap<String, String>, home: String) -> Reader {
    Arc::new(move |now, lang| {
        let is_file = |p: &str| std::path::Path::new(p).is_file();
        let Some(binary) = pi::locate("codex", &env, &home, &is_file) else { return Ok(None) };
        let (program, args) = codex::program(&binary, &is_file);
        let mut env = env.clone();
        pi::with_binary_path(&mut env, &binary);
        let mut cmd = Command::new(program);
        // The temp folder as working directory: no project settings apply there.
        cmd.args(args).arg("app-server").env_clear().envs(env).current_dir(std::env::temp_dir());
        read(cmd, TIMEOUT, now, lang)
    })
}

fn read(mut cmd: Command, timeout: Duration, now: f64, lang: Lang) -> Reading {
    configure(&mut cmd);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let deadline = Instant::now() + timeout;
    let mut child = cmd.spawn().map_err(|_| "start")?;
    let group = KillGroup::attach(&child, true);
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else { return Err("start") };
    let (tx, answers) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if serde_json::from_str(&line).is_ok_and(|v: Value| tx.send(v).is_err()) {
                break;
            }
        }
    });
    let reading = ask(stdin, &answers, deadline, now, lang);
    end(&mut child, group.as_ref());
    reading
}

/// The conversation. `stdin` closes at the end of it, which is the sign for the app-server to quit.
fn ask(mut stdin: impl Write, answers: &Receiver<Value>, deadline: Instant, now: f64, lang: Lang) -> Reading {
    let hello = json!({ "clientInfo": { "name": "kadrell", "version": env!("CARGO_PKG_VERSION") } });
    let mut send = |message: Value| writeln!(stdin, "{message}").and_then(|()| stdin.flush());
    send(json!({ "id": 0, "method": "initialize", "params": hello })).map_err(|_| "initialize")?;
    answer(answers, 0, deadline).ok_or("initialize")?;
    send(json!({ "method": "initialized" })).map_err(|_| "initialized")?;
    send(json!({ "id": 1, "method": "account/read", "params": {} })).map_err(|_| "account/read")?;
    let account = answer(answers, 1, deadline).ok_or("account/read")?;
    let Some(login) = CodexLogin::from_answer(&account) else { return Ok(None) };
    send(json!({ "id": 2, "method": "account/rateLimits/read" })).map_err(|_| "account/rateLimits/read")?;
    let limits = answer(answers, 2, deadline).ok_or("account/rateLimits/read")?;
    login.account(&limits, now, lang).map(Some).ok_or("rateLimits")
}

/// The `result` for request `id`. Notifications and requests of the server have a `method` and are skipped. `None` on an
/// error, at the end of the output and after `deadline`.
fn answer(answers: &Receiver<Value>, id: i64, deadline: Instant) -> Option<Value> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let mut message = match answers.recv_timeout(left) {
            Ok(message) => message,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return None,
        };
        if message.get("method").is_none() && message.get("id").and_then(Value::as_i64) == Some(id) {
            return message.get_mut("result").map(Value::take);
        }
    }
}

/// Waits a moment for the process to quit by itself, then ends it with its children (npm starts the real one from node).
fn end(child: &mut Child, group: Option<&KillGroup>) {
    let deadline = Instant::now() + END_TIMEOUT;
    while Instant::now() < deadline {
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if let Some(group) = group {
        group.kill();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Reads again every `interval` seconds and keeps the last entry meanwhile, also when a reading fails.
pub struct Poll {
    reader: Reader,
    interval: f64,
    last: Option<f64>,
    running: Option<Receiver<Reading>>,
    account: Option<SharedAccount>,
    fresh: bool,
}

impl Poll {
    pub fn new(reader: Reader, interval: f64) -> Poll {
        Poll { reader, interval, last: None, running: None, account: None, fresh: false }
    }

    pub fn account(&self) -> Option<&SharedAccount> {
        self.account.as_ref()
    }

    /// Never blocks. `true` when the entry has changed.
    pub fn tick(&mut self, now: f64, lang: Lang) -> bool {
        let changed = self.collect();
        let due = self.last.is_none_or(|t| now - t >= self.interval);
        if due && self.running.is_none() {
            self.last = Some(now);
            let (tx, rx) = channel();
            let reader = self.reader.clone();
            std::thread::spawn(move || {
                let _ = tx.send(reader(now, lang));
            });
            self.running = Some(rx);
        }
        changed
    }

    fn collect(&mut self) -> bool {
        let reading = match self.running.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return false,
            Some(Err(TryRecvError::Disconnected)) => Err("thread"),
            Some(Ok(reading)) => reading,
        };
        self.running = None;
        self.fresh = reading.is_ok();
        match reading {
            Ok(account) => std::mem::replace(&mut self.account, account) != self.account,
            Err(step) => {
                eprintln!("kadrell: Codex usage not read ({step})");
                false
            }
        }
    }
}

/// Each account keeps its own Codex home. The active choice affects new sessions, and a switch needs a fresh login read.
pub struct Profiles {
    polls: BTreeMap<String, Poll>,
    active: String,
    pending: Option<String>,
    next: usize,
}

pub enum Switch {
    Unchanged,
    Confirmed(String),
    Unavailable,
}

impl Profiles {
    pub fn new(default: Reader, interval: f64) -> Self {
        Self { polls: BTreeMap::from([(String::new(), Poll::new(default, interval))]), active: String::new(), pending: None, next: 0 }
    }

    pub fn discover(env: BTreeMap<String, String>, home: String, preferred: Option<String>, interval: f64) -> Self {
        let standard = kadrell_claude::codex::config_dir(env.get("CODEX_HOME"), &home);
        let mut profiles = Self::new(reader(env.clone(), home.clone()), interval);
        let directory = std::path::Path::new(&standard).join("accounts");
        for path in std::fs::read_dir(directory).into_iter().flatten().filter_map(Result::ok).map(|entry| entry.path()) {
            let Some(name) = path.to_str().filter(|_| path.is_dir()) else { continue };
            let mut env = env.clone();
            env.insert("CODEX_HOME".into(), name.into());
            profiles.polls.insert(name.into(), Poll::new(reader(env, home.clone()), interval));
        }
        if let Some(path) = preferred.filter(|path| profiles.polls.contains_key(path)) {
            profiles.active = path;
        }
        profiles
    }

    pub fn select(&mut self, home: &str) -> bool {
        let Some(poll) = self.polls.get_mut(home) else { return false };
        poll.fresh = false;
        if poll.running.is_none() {
            poll.last = None;
        }
        self.pending = Some(home.into());
        true
    }

    pub fn tick(&mut self, now: f64, lang: Lang) -> (bool, Switch) {
        if let Some(home) = self.pending.as_ref() {
            let poll = self.polls.get_mut(home).expect("pending profile was registered");
            let changed = poll.tick(now, lang);
            if poll.running.is_some() {
                return (changed, Switch::Unchanged);
            }
            let home = self.pending.take().expect("pending profile was checked");
            if !poll.fresh || poll.account().is_none() {
                return (changed, Switch::Unavailable);
            }
            self.active = home.clone();
            return (true, Switch::Confirmed(home));
        }
        let index = self.next;
        self.next = (self.next + 1) % self.polls.len();
        let poll = self.polls.values_mut().nth(index).expect("there is always a default profile");
        (poll.tick(now, lang), Switch::Unchanged)
    }

    pub fn account(&self) -> Option<&SharedAccount> {
        self.polls.get(&self.active)?.account()
    }

    pub fn snapshot(&self) -> (String, BTreeMap<String, SharedAccount>) {
        let accounts = self.polls.iter().filter_map(|(path, poll)| Some((path.clone(), poll.account()?.clone()))).collect();
        (self.active.clone(), accounts)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Recorded with codex-cli 0.179.0 on 2026-12-29; e-mail, names and ids replaced.
    pub const RECORDED: &str = include_str!("codex_app_server.jsonl");
    const NOW: f64 = 1_798_549_023.;

    fn select_profile(profiles: &mut Profiles, home: &str) -> Switch {
        assert!(profiles.select(home));
        assert_eq!(profiles.snapshot().0, if home.is_empty() { "/work" } else { "" });
        for _ in 0..100 {
            let (_, result) = profiles.tick(NOW, Lang::En);
            if !matches!(result, Switch::Unchanged) {
                return result;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("no result for Codex home {home}");
    }

    #[test]
    fn only_a_confirmed_login_changes_the_active_codex_home() {
        let account = |key: &str, weekly| SharedAccount { konto: key.into(), weekly: Some(weekly), ..Default::default() };
        let mut profiles = Profiles::new(Arc::new(move |_, _| Ok(Some(account("personal", 10.)))), 300.);
        profiles.polls.insert("/work".into(), Poll::new(Arc::new(move |_, _| Ok(Some(account("work", 30.)))), 300.));
        profiles.polls.insert("/bad".into(), Poll::new(Arc::new(|_, _| Err("offline")), 300.));
        assert!(matches!(select_profile(&mut profiles, "/bad"), Switch::Unavailable));
        assert!(matches!(select_profile(&mut profiles, "/work"), Switch::Confirmed(path) if path == "/work"));
        assert_eq!(profiles.account().unwrap().weekly, Some(30.));
        assert!(matches!(select_profile(&mut profiles, ""), Switch::Confirmed(path) if path.is_empty()));
        assert_eq!(profiles.account().unwrap().weekly, Some(10.));
        assert_eq!(profiles.snapshot().1.len(), 2);
    }

    /// Answers of a server that says `lines` and then falls silent.
    pub fn recorded(lines: &str) -> Reading {
        let (tx, rx) = channel();
        for line in lines.lines() {
            tx.send(serde_json::from_str(line).unwrap()).unwrap();
        }
        drop(tx);
        ask(std::io::sink(), &rx, Instant::now() + Duration::from_secs(5), NOW, Lang::En)
    }

    #[test]
    fn recorded_answer_becomes_an_entry() {
        let a = recorded(RECORDED).unwrap().unwrap();
        assert_eq!((a.session, a.weekly), (Some(0.), Some(1.)));
        assert_eq!((a.session_reset, a.weekly_reset), (Some(1_798_567_023), Some(1_799_106_057)));
        assert_eq!(a.plan.as_deref(), Some("Plus"));
    }

    #[test]
    fn asks_in_the_order_of_the_protocol() {
        let (tx, rx) = channel();
        RECORDED.lines().for_each(|l| tx.send(serde_json::from_str(l).unwrap()).unwrap());
        let mut sent = Vec::new();
        ask(&mut sent, &rx, Instant::now() + Duration::from_secs(5), NOW, Lang::En).unwrap();
        let sent: Vec<Value> = String::from_utf8(sent).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let methods: Vec<&str> = sent.iter().filter_map(|m| m["method"].as_str()).collect();
        assert_eq!(methods, ["initialize", "initialized", "account/read", "account/rateLimits/read"]);
        assert_eq!(sent[0]["params"]["clientInfo"]["name"], "kadrell");
        assert!(sent[1].get("id").is_none(), "a notification has no id");
    }

    #[test]
    fn logged_out_is_no_entry_and_an_error_is_no_reading() {
        let hello = r#"{"id":0,"result":{}}"#;
        assert_eq!(recorded(&format!("{hello}\n{}", r#"{"id":1,"result":{"account":null}}"#)), Ok(None));
        let failed = r#"{"id":2,"error":{"code":-32603,"message":"offline"}}"#;
        let account = r#"{"id":1,"result":{"account":{"type":"chatgpt","email":"anna@example.com","planType":"plus"}}}"#;
        assert_eq!(recorded(&format!("{hello}\n{account}\n{failed}")), Err("account/rateLimits/read"));
        assert_eq!(recorded(""), Err("initialize"));
    }

    #[test]
    fn a_silent_process_is_ended_after_the_time_limit() {
        let mut cmd = if cfg!(windows) { Command::new("ping") } else { Command::new("sleep") };
        cmd.args(if cfg!(windows) { ["-n", "60", "127.0.0.1"].as_slice() } else { ["60"].as_slice() });
        let started = Instant::now();
        assert_eq!(read(cmd, Duration::from_millis(200), NOW, Lang::En), Err("initialize"));
        assert!(started.elapsed() < Duration::from_secs(20), "{:?}", started.elapsed());
    }

    #[test]
    fn without_codex_there_is_no_entry() {
        let env = BTreeMap::from([("PATH".to_string(), "/nowhere".to_string())]);
        assert_eq!(reader(env, "/nowhere".into())(NOW, Lang::En), Ok(None));
    }

    /// Ticks until the running reading is in.
    fn settle(poll: &mut Poll, now: f64) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            let changed = poll.tick(now, Lang::En);
            if poll.running.is_none() {
                return changed;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the reading never arrived");
    }

    #[test]
    fn a_failed_reading_keeps_the_entry_and_a_logout_removes_it() {
        let reader: Reader = Arc::new(|now, _| match now as i64 {
            0 => recorded(RECORDED),
            300 => Err("offline"),
            _ => Ok(None),
        });
        let mut poll = Poll::new(reader, 300.);
        assert!(!poll.tick(0., Lang::En), "the first tick only starts the reading");
        assert!(settle(&mut poll, 0.));
        assert!(poll.account().is_some());
        poll.tick(299., Lang::En);
        assert!(poll.running.is_none(), "not due yet");
        poll.tick(300., Lang::En);
        assert!(!settle(&mut poll, 300.));
        assert!(poll.account().is_some());
        poll.tick(600., Lang::En);
        assert!(settle(&mut poll, 600.));
        assert!(poll.account().is_none());
    }
}
