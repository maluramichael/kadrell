//! Konten und Nutzung im App-Prozess: `AccountService`, `UsageService`, Verlauf und Tempo-Warnung hinter einem Griff.
//!
//! Alles hier blockiert (Netz, Schlüsselbund) und läuft deshalb auf dem Hintergrund-Executor: die Oberfläche ruft
//! nur [`Hub::step`] dort auf und liest sonst den [`View`], einen kleinen Schnappschuss mit eigener Sperre. So hält
//! ein Abruf nie das Zeichnen auf. Aufträge der Oberfläche (Wechseln, Entfernen, Hinzufügen) gehen als [`Cmd`] in
//! eine Warteschlange und laufen im nächsten Schritt.
//!
//! Zeiten sind Sekunden seit 1970. Geheimnisse landen nie im Log: es steht nirgends ein Token in einem Text.

use std::collections::{BTreeMap, HashMap};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use chrono::Local;
use kadrell_accounts::{
    ALL_FILE, Account, AccountEvent, AccountService, AccountSettings, AccountsState, CachedUsage, HISTORY_FILE, HistoryKeys, HttpClient, LimitSource,
    LiveLogin, MenuItem, OWN_FILE, Outcome, PaceWarning, PaceWatch, SecretStore, SharedAccount, Usage, UsageHistory, UsageSample,
    UsageService, account_key, claude_json_email, claude_json_path, codex_limit_source, codex_sample, fetch_profile, live_token, merge_menu, own_file, parse_all,
};

use super::codex;
use super::fake::Fake;

/// Abstand der Nutzungsabfrage in Sekunden (Swift: 300).
pub(super) const POLL_INTERVAL: f64 = 300.;
/// Inaktive Konten werden höchstens so oft (Sekunden) neu geprüft, fällig wird ein Konto nach `INACTIVE_MAX_AGE`.
const INACTIVE_EVERY: f64 = 60.;
const INACTIVE_MAX_AGE: f64 = 1200.;

/// Aufträge der Oberfläche.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Switch(String),
    SwitchCodex(String),
    Remove(String),
    /// Das gerade angemeldete Konto aufnehmen.
    AddCurrent,
    /// E-Mail des angemeldeten Kontos neu lesen (beim Öffnen der Einstellungen).
    RefreshEmail,
}

/// Was die Oberfläche dem Nutzer melden soll.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// Nach einem automatischen Wechsel: Titel des jetzt aktiven Kontos.
    AutoSwitched(String),
    /// Das 7-Tage-Limit läuft bei diesem Tempo zu früh voll.
    Pace(PaceWarning),
    /// „Hinzufügen“ fand kein angemeldetes Konto.
    NoAccount,
    CodexUnavailable,
}

/// Einstellungen, die jeden Schritt neu gelesen werden (ein Wechsel wirkt ohne Neustart).
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub account: AccountSettings,
    pub pace_warning: bool,
    pub notice: bool,
    pub lang: kadrell_accounts::Lang,
}

/// Zeile der Kontenliste in den Einstellungen.
#[derive(Clone, Debug, PartialEq)]
pub struct AccountRow {
    pub id: String,
    pub title: String,
    pub plan: Option<String>,
    pub email: Option<String>,
}

/// Schnappschuss für die Oberfläche.
#[derive(Clone, Debug, Default)]
pub struct View {
    pub usage: Usage,
    pub measured_at: Option<f64>,
    pub codex: Option<kadrell_accounts::SharedAccount>,
    pub codex_home: String,
    pub codex_accounts: std::collections::BTreeMap<String, kadrell_accounts::SharedAccount>,
    /// Hat der aktive Account ein 5-Stunden-Limit? Ohne (Ultra) entfällt der 5h-Wert.
    pub show_session: bool,
    pub menu: Vec<MenuItem>,
    /// Konten anderer Geräte ohne eigenen Slot: Name und Stand (aus `usage-alle.json`).
    pub others: Vec<(String, String)>,
    pub accounts: Vec<AccountRow>,
    pub active_id: Option<String>,
    pub current_email: Option<String>,
    pub sources: Vec<LimitSource>,
}

impl View {
    /// Gibt es etwas für das Konto-Menü? Sonst hat die Leiste keine Konto-Taste.
    pub fn has_accounts(&self) -> bool {
        !self.menu.is_empty() || !self.others.is_empty() || !self.codex_accounts.is_empty()
    }

    /// Titel des aktiven Kontos für die Konto-Taste, leer solange es keine Konten gibt.
    pub fn active_title(&self) -> Option<String> {
        self.menu.iter().find(|m| m.active).map(|m| m.title.clone())
    }
}

/// Neu zu speichernder Stand der Konten (`accounts.index`, `accounts.active`).
#[derive(Clone, Debug, PartialEq)]
pub struct Persist {
    pub index: String,
    pub active: Option<String>,
}

/// Ergebnis eines Schritts.
#[derive(Debug, Default)]
pub struct Step {
    pub notices: Vec<Notice>,
    pub persist: Option<Persist>,
    /// Der Kontowechsel bei Limit hat gewechselt (Klang `.toggle`, auch ohne Meldung).
    pub auto_switched: bool,
    pub codex_home: Option<String>,
}

/// Austausch der Nutzung mit anderen Geräten (`docs/usage-files.md`).
#[derive(Clone, Debug)]
pub struct Share {
    /// Datenordner von Claude Code.
    dir: PathBuf,
    claude_json: PathBuf,
    /// Aus einem Wegwerfprofil wird nie geschrieben.
    write: bool,
}

impl Share {
    pub fn new(home: &str, config_dir: &str, temporary: bool) -> Share {
        Share { dir: config_dir.into(), claude_json: claude_json_path(home, config_dir), write: !temporary }
    }

    /// Replaces the shared history with everything the local one holds.
    fn write_history(&self, keys: &HistoryKeys, samples: &[UsageSample]) {
        let file = keys.file(samples);
        eprintln!("kadrell: {HISTORY_FILE}: {} rows read, {} lines written, {} rows without a known account left out", samples.len(), file.lines, file.left_out);
        if let Err(e) = kadrell_core::json_file::write_atomic(&self.dir.join(HISTORY_FILE), &file.data) {
            eprintln!("kadrell: {HISTORY_FILE}: {e}");
        }
    }

    /// Appends one measurement. If that fails, the next start brings it from the local history.
    fn append_history(&self, line: &str) {
        let file = OpenOptions::new().create(true).append(true).open(self.dir.join(HISTORY_FILE));
        if let Err(e) = file.and_then(|mut f| f.write_all(line.as_bytes())) {
            eprintln!("kadrell: {HISTORY_FILE}: {e}");
        }
    }
}

#[derive(Default)]
struct Timing {
    started: bool,
    last_inactive: f64,
}

pub struct Hub {
    service: Mutex<AccountService>,
    usage: Mutex<UsageService>,
    history: Mutex<UsageHistory>,
    pace: Mutex<PaceWatch>,
    view: Mutex<View>,
    commands: Mutex<Vec<Cmd>>,
    timing: Mutex<Timing>,
    http: Arc<dyn HttpClient>,
    secrets: Arc<dyn SecretStore>,
    fake: Option<Fake>,
    share: Option<Share>,
    /// Nur wenn `usage.json` geschrieben wird, sonst braucht das Codex-Konto niemand.
    codex: Option<Mutex<codex::Profiles>>,
    /// Shared key of a Codex account to the time of its last measurement in the history.
    codex_recorded: Mutex<HashMap<String, i64>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Hub {
    /// Mit dem Speicher des Systems und echtem Netz. `state` kommt aus den Einstellungen des Profils.
    pub fn system(state: AccountsState, history_path: PathBuf, share: Share, codex: codex::Profiles, cfg: &Config, now: f64) -> Hub {
        let http: Arc<dyn HttpClient> = Arc::new(kadrell_accounts::UreqClient);
        let secrets: Arc<dyn SecretStore> = Arc::from(kadrell_accounts::default_secret_store());
        let mut hub = Hub::with(state, history_path, cfg, now, http, secrets, None);
        hub.share_with(share, codex);
        hub.publish(now, cfg.lang);
        hub
    }

    fn share_with(&mut self, share: Share, codex: codex::Profiles) {
        self.codex = Some(Mutex::new(codex));
        self.share = Some(share);
    }

    /// Erfundene Konten und Werte, kein Netz, kein Speicher des Systems (`KADRELL_DEV_USAGE=fake`).
    pub fn fake(now: f64) -> Hub {
        let fake = Fake::new(now);
        let http: Arc<dyn HttpClient> = Arc::new(kadrell_accounts::testing::FakeHttp::offline());
        let secrets: Arc<dyn SecretStore> = Arc::new(kadrell_accounts::MemorySecretStore::new());
        let cfg = Config { account: AccountSettings { temporary_profile: true, ..AccountSettings::default() }, pace_warning: false, notice: false, lang: super::lang() };
        let hub = Hub::with(fake.accounts.clone(), std::env::temp_dir().join("kadrell-fake-usage.jsonl"), &cfg, now, http, secrets, Some(fake));
        hub.publish(now, cfg.lang);
        hub
    }

    pub(crate) fn with(
        state: AccountsState,
        history_path: PathBuf,
        cfg: &Config,
        now: f64,
        http: Arc<dyn HttpClient>,
        secrets: Arc<dyn SecretStore>,
        fake: Option<Fake>,
    ) -> Hub {
        let mut service = AccountService::new(state, secrets.clone(), http.clone(), cfg.account.clone());
        let mut usage = UsageService::new(POLL_INTERVAL);
        let seed = fake.as_ref().map(|f| (f.usage.clone(), now)).or_else(|| active_cache(&service, now));
        if let Some((u, at)) = seed {
            usage.seed(u, at);
        }
        usage.start(now);
        service.set_settings(cfg.account.clone());
        let hub = Hub {
            service: Mutex::new(service),
            usage: Mutex::new(usage),
            history: Mutex::new(UsageHistory::new(history_path)),
            pace: Mutex::new(PaceWatch::default()),
            view: Mutex::new(View::default()),
            commands: Mutex::new(Vec::new()),
            timing: Mutex::new(Timing::default()),
            http,
            secrets,
            fake,
            share: None,
            codex: None,
            codex_recorded: Mutex::default(),
        };
        hub.publish(now, cfg.lang);
        hub
    }

    pub fn is_fake(&self) -> bool {
        self.fake.is_some()
    }

    /// Schnappschuss für die Oberfläche (billig, blockiert nie auf dem Netz).
    pub fn view(&self) -> View {
        lock(&self.view).clone()
    }

    pub fn codex_view(&self) -> (String, BTreeMap<String, SharedAccount>) {
        let view = lock(&self.view);
        (view.codex_home.clone(), view.codex_accounts.clone())
    }

    pub fn request(&self, cmd: Cmd) {
        lock(&self.commands).push(cmd);
    }

    /// Messungen für die Statistik: alle gespeicherten, bei erfundenen Daten die erfundenen.
    pub fn samples(&self) -> Vec<UsageSample> {
        match &self.fake {
            Some(f) => f.samples.clone(),
            None => lock(&self.history).samples().to_vec(),
        }
    }

    pub fn fake_events(&self) -> Option<Vec<kadrell_accounts::PromptEvent>> {
        self.fake.as_ref().map(|f| f.events.clone())
    }

    /// Ein Durchlauf auf dem Hintergrund-Executor: Aufträge, Nutzungsabfrage, Wechsel, inaktive Konten, Schnappschuss.
    pub fn step(&self, now: f64, cfg: &Config) -> Step {
        let mut step = Step::default();
        if self.fake.is_some() {
            return step;
        }
        lock(&self.service).set_settings(cfg.account.clone());
        self.first_time(now, cfg.lang);
        self.run_commands(now, cfg, &mut step);
        let changed_by_command = self.collect_events(now, cfg, &mut step);
        self.poll_usage(now, cfg, &mut step);
        self.poll_inactive(now);
        let accounts = self.collect_events(now, cfg, &mut step) || changed_by_command;
        let codex = self.poll_codex(now, cfg.lang, &mut step);
        if accounts || codex {
            self.write_share(cfg.lang);
        }
        self.publish(now, cfg.lang);
        step
    }

    fn poll_codex(&self, now: f64, lang: kadrell_accounts::Lang, step: &mut Step) -> bool {
        let Some(codex) = &self.codex else { return false };
        let (changed, switched) = lock(codex).tick(now, lang);
        match switched {
            codex::Switch::Confirmed(home) => step.codex_home = Some(home),
            codex::Switch::Unavailable => step.notices.push(Notice::CodexUnavailable),
            codex::Switch::Unchanged => {}
        }
        self.record_codex(lang);
        changed
    }

    /// Every new measurement of a Codex account goes into the history. After a failed reading the last one is still
    /// there with its old time and does not count again.
    fn record_codex(&self, lang: kadrell_accounts::Lang) {
        for account in self.codex_accounts().1.values() {
            // The same login can sit in two homes, so an older time must not replace a newer one.
            let new = lock(&self.codex_recorded).get(&account.konto).is_none_or(|t| account.gemessen > *t);
            if new {
                lock(&self.codex_recorded).insert(account.konto.clone(), account.gemessen);
                self.record_sample(codex_sample(account), lang);
            }
        }
    }

    /// Home of the active Codex account and all accounts read so far, by home.
    fn codex_accounts(&self) -> (String, BTreeMap<String, SharedAccount>) {
        match &self.fake {
            Some(fake) => (String::new(), BTreeMap::from([(String::new(), fake.codex.clone())])),
            None => self.codex.as_ref().map(|c| lock(c).snapshot()).unwrap_or_default(),
        }
    }

    /// Einmal beim Start: Stufen der Konten und E-Mail des angemeldeten Kontos nachladen, Verlauf für andere Geräte bauen.
    fn first_time(&self, now: f64, lang: kadrell_accounts::Lang) {
        {
            let mut timing = lock(&self.timing);
            if std::mem::replace(&mut timing.started, true) {
                return;
            }
        }
        lock(&self.service).load_tiers(now);
        if let Some(share) = self.writable_share() {
            let samples = lock(&self.history).read();
            share.write_history(&self.history_keys(lang), &samples);
        }
        self.refresh_email();
    }

    fn refresh_email(&self) {
        let email = live_token(&*self.secrets).and_then(|t| fetch_profile(&*self.http, &t)).and_then(|p| p.email);
        lock(&self.view).current_email = email;
    }

    fn run_commands(&self, now: f64, cfg: &Config, step: &mut Step) {
        let cmds: Vec<Cmd> = std::mem::take(&mut *lock(&self.commands));
        for cmd in cmds {
            match cmd {
                Cmd::Switch(id) => {
                    lock(&self.service).switch_to(&id, now);
                }
                Cmd::SwitchCodex(home) => {
                    if !self.codex.as_ref().is_some_and(|codex| lock(codex).select(&home)) {
                        step.notices.push(Notice::CodexUnavailable);
                    }
                }
                Cmd::Remove(id) => lock(&self.service).remove(&id),
                Cmd::AddCurrent => {
                    if !lock(&self.service).add_current(cfg.lang) {
                        step.notices.push(Notice::NoAccount);
                    }
                    self.refresh_email();
                }
                Cmd::RefreshEmail => self.refresh_email(),
            }
        }
    }

    fn poll_usage(&self, now: f64, cfg: &Config, step: &mut Step) {
        let account = lock(&self.service).active_id().map(str::to_string);
        let out = lock(&self.usage).tick(now, account.as_deref(), &*self.http, &*self.secrets);
        if let Some(out) = out {
            self.handle_outcome(&out, now, cfg, step);
        }
    }

    /// Nach jeder Messung: dem Konto merken (Menü, Verlauf); haben sich die Werte geändert, Auto-Wechsel und Warnung.
    fn handle_outcome(&self, out: &Outcome, now: f64, cfg: &Config, step: &mut Step) {
        let Some(measured) = &out.measured else { return };
        lock(&self.service).record_usage(measured, now);
        if !out.changed {
            return;
        }
        lock(&self.service).consider_auto_switch(measured, now);
        if let Some(warning) = lock(&self.pace).check(measured, cfg.pace_warning, now) {
            step.notices.push(Notice::Pace(warning));
        }
    }

    fn poll_inactive(&self, now: f64) {
        {
            let mut timing = lock(&self.timing);
            if now - timing.last_inactive < INACTIVE_EVERY {
                return;
            }
            timing.last_inactive = now;
        }
        lock(&self.service).refresh_inactive(INACTIVE_MAX_AGE, now);
    }

    /// Rückmeldungen des Kontendienstes: Verlauf, Speichern, Wechsel. `true`, wenn es welche gab.
    fn collect_events(&self, now: f64, cfg: &Config, step: &mut Step) -> bool {
        let events = lock(&self.service).take_events();
        let any = !events.is_empty();
        let mut changed = false;
        let mut switched = false;
        for event in events {
            match event {
                AccountEvent::Changed => changed = true,
                AccountEvent::ActiveChanged => switched = true,
                AccountEvent::AutoSwitched(account) => {
                    step.auto_switched = true;
                    if cfg.notice {
                        step.notices.push(Notice::AutoSwitched(account.title(cfg.lang)));
                    }
                }
                AccountEvent::UsageStored(id, cached) => self.record_history(&id, &cached, cfg.lang),
            }
        }
        if switched {
            self.after_switch(now, cfg, step);
        }
        if changed || switched {
            step.persist = Some(self.persisted());
        }
        any
    }

    fn writable_share(&self) -> Option<&Share> {
        self.share.as_ref().filter(|s| s.write)
    }

    fn history_keys(&self, lang: kadrell_accounts::Lang) -> HistoryKeys {
        HistoryKeys::new(lock(&self.service).accounts(), lang).with_codex(self.codex_accounts().1.values())
    }

    /// Adds a measurement to the local history and to the one for other devices.
    fn record_history(&self, id: &str, cached: &CachedUsage, lang: kadrell_accounts::Lang) {
        self.record_sample(UsageSample::from_cached(id, cached), lang);
    }

    fn record_sample(&self, sample: UsageSample, lang: kadrell_accounts::Lang) {
        if let Some(share) = self.writable_share().filter(|_| !sample.is_empty())
            && let Some(line) = self.history_keys(lang).line(&sample)
        {
            share.append_history(&line);
        }
        lock(&self.history).append(sample);
    }

    /// Schreibt `usage.json` für andere Geräte: nach jeder Messung und jeder Änderung an den Konten.
    fn write_share(&self, lang: kadrell_accounts::Lang) {
        let Some(share) = self.writable_share() else { return };
        let (slots, active) = {
            let service = lock(&self.service);
            (service.accounts().to_vec(), service.active_id().map(str::to_string))
        };
        // Ohne aktiven Slot zählt das angemeldete Konto: E-Mail aus `.claude.json`, Werte der letzten Abfrage.
        let login = active.is_none().then(|| std::fs::read(&share.claude_json).ok().and_then(|d| claude_json_email(&d))).flatten();
        let live = login.as_deref().and_then(|email| {
            let usage = lock(&self.usage);
            Some(LiveLogin { email, usage: CachedUsage::from_usage(usage.usage(), usage.measured_at()?) })
        });
        let codex = self.codex.as_ref().and_then(|c| lock(c).account().cloned());
        let data = own_file(&slots, active.as_deref(), live, codex.as_ref(), lang);
        // Scheitert das Schreiben, sehen andere Geräte den alten Stand, die nächste Messung versucht es wieder.
        let _ = kadrell_core::json_file::write_atomic(&share.dir.join(OWN_FILE), &data);
    }

    /// Der aktive Account hat gewechselt: die Leiste zeigt sofort dessen letzten Stand, danach wird live nachgefragt.
    fn after_switch(&self, now: f64, cfg: &Config, step: &mut Step) {
        let cached = lock(&self.service).active().and_then(|a| a.usage.clone());
        lock(&self.usage).replace(cached.as_ref().map(|c| c.as_usage(now)).unwrap_or_default(), cached.map(|c| c.at));
        let account = lock(&self.service).active_id().map(str::to_string);
        let out = lock(&self.usage).refresh_now(now, account.as_deref(), &*self.http, &*self.secrets);
        self.handle_outcome(&out, now, cfg, step);
        // Die Messung kann weitere Rückmeldungen erzeugt haben (Merken, Speichern).
        for event in lock(&self.service).take_events() {
            if let AccountEvent::UsageStored(id, cached) = event {
                self.record_history(&id, &cached, cfg.lang);
            }
        }
    }

    fn persisted(&self) -> Persist {
        let service = lock(&self.service);
        let state = service.state();
        Persist { index: serde_json::to_string(&state.accounts).unwrap_or_else(|_| "[]".into()), active: state.active_id.clone() }
    }

    /// Schnappschuss neu bauen.
    fn publish(&self, now: f64, lang: kadrell_accounts::Lang) {
        let shared = match (&self.fake, &self.share) {
            (Some(fake), _) => fake.shared.clone(),
            (None, Some(share)) => std::fs::read(share.dir.join(ALL_FILE)).map(|d| parse_all(&d)).unwrap_or_default(),
            (None, None) => Vec::new(),
        };
        let own_login = lock(&self.view).current_email.as_deref().map(account_key);
        let (codex_home, codex_accounts) = self.codex_accounts();
        let codex = codex_accounts.get(&codex_home).cloned();
        let (menu, others, accounts, active_id, show_session, sources) = {
            let service = lock(&self.service);
            let tz = Local;
            let mut menu = service.menu_items(now, &tz, lang);
            let own_codex = codex_accounts.values().map(|a| a.konto.clone());
            let skip: Vec<String> = own_login.filter(|_| service.active().is_none()).into_iter().chain(own_codex).collect();
            let others = merge_menu(&mut menu, service.accounts(), &shared, &skip, now, &tz, lang);
            (
                menu,
                others,
                service.accounts().iter().map(|a| row(a, lang)).collect::<Vec<_>>(),
                service.active_id().map(str::to_string),
                service.active().is_none_or(Account::has_session_limit),
                limit_sources(&service, &codex_accounts, now, lang),
            )
        };
        let (usage, measured_at) = {
            let u = lock(&self.usage);
            (u.usage().clone(), u.measured_at())
        };
        let mut view = lock(&self.view);
        let current_email = view.current_email.take();
        *view = View { usage, measured_at, codex, codex_home, codex_accounts, show_session, menu, others, accounts, active_id, current_email, sources };
    }
}

/// Charts of the stats: the Claude accounts, then every local Codex account once.
fn limit_sources(service: &AccountService, codex: &BTreeMap<String, SharedAccount>, now: f64, lang: kadrell_accounts::Lang) -> Vec<LimitSource> {
    let mut newest: BTreeMap<&str, &SharedAccount> = BTreeMap::new();
    for account in codex.values() {
        let entry = newest.entry(&account.konto).or_insert(account);
        if account.gemessen > entry.gemessen {
            *entry = account;
        }
    }
    let mut sources = service.limit_sources(now, &Local, lang);
    sources.extend(newest.into_values().filter_map(|a| codex_limit_source(a, now, &Local, lang)));
    sources
}

fn row(a: &Account, lang: kadrell_accounts::Lang) -> AccountRow {
    AccountRow { id: a.id.clone(), title: a.title(lang), plan: a.plan_name(), email: a.email.clone() }
}

/// Letzter bekannter Stand des aktiven Kontos, zum Vorbelegen der Leiste.
fn active_cache(service: &AccountService, now: f64) -> Option<(Usage, f64)> {
    let cached = service.active()?.usage.as_ref()?;
    Some((cached.as_usage(now), cached.at))
}

/// `accounts.index` (JSON-Liste) und `accounts.active` der Einstellungen als Zustand des Dienstes.
pub fn state_from(index: Option<&str>, active: Option<String>) -> AccountsState {
    let accounts: Vec<Account> = index.and_then(|j| serde_json::from_str(j).ok()).unwrap_or_default();
    let active_id = active.filter(|id| accounts.iter().any(|a| &a.id == id));
    AccountsState { accounts, active_id }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kadrell_accounts::testing::FakeHttp;
    use kadrell_accounts::{LIVE_SERVICE, MemorySecretStore, STORE_SERVICE};

    const NOW: f64 = 1_800_000_000.;

    fn cfg() -> Config {
        Config {
            account: AccountSettings { temporary_profile: true, ..AccountSettings::default() },
            pace_warning: true,
            notice: true,
            lang: kadrell_accounts::Lang::De,
        }
    }

    fn live(token: &str) -> String {
        format!(r#"{{"claudeAiOauth":{{"accessToken":"{token}","refreshToken":"r","expiresAt":9999999999999,"subscriptionType":"max"}}}}"#)
    }

    fn hub(http: FakeHttp, secrets: MemorySecretStore, state: AccountsState) -> Hub {
        let path = std::env::temp_dir().join(format!("kadrell-hub-test-{}.jsonl", std::process::id()));
        Hub::with(state, path, &cfg(), NOW, Arc::new(http), Arc::new(secrets), None)
    }

    fn account(id: &str, email: &str) -> Account {
        Account { email: Some(email.into()), ..Account::new(id, "") }
    }

    #[test]
    fn state_round_trips_through_settings_text() {
        let accounts = vec![account("a1", "anna@example.com"), account("a2", "ben@example.org")];
        let json = serde_json::to_string(&accounts).unwrap();
        let state = state_from(Some(&json), Some("a2".into()));
        assert_eq!(state.accounts.len(), 2);
        assert_eq!(state.active_id.as_deref(), Some("a2"));
        assert_eq!(state_from(Some(&json), Some("gone".into())).active_id, None, "unbekannte aktive Id fällt weg");
        assert!(state_from(Some("kaputt"), None).accounts.is_empty());
    }

    #[test]
    fn fake_hub_never_touches_the_network_or_the_keychain() {
        let hub = Hub::fake(NOW);
        let view = hub.view();
        assert!(hub.is_fake());
        assert_eq!(view.accounts.len(), 2);
        assert!(view.accounts.iter().all(|a| a.email.as_deref().is_some_and(|e| e.contains("example"))));
        assert!(view.usage.weekly.is_some());
        assert!(hub.step(NOW + 1000., &cfg()).persist.is_none());
        hub.request(Cmd::Switch("x".into()));
        assert!(hub.step(NOW + 1000., &cfg()).notices.is_empty());
    }

    #[test]
    fn step_without_a_login_does_not_crash_and_shows_dashes() {
        let hub = hub(FakeHttp::offline(), MemorySecretStore::new(), AccountsState::default());
        let step = hub.step(NOW, &cfg());
        assert!(step.notices.is_empty());
        assert!(hub.view().usage.is_empty());
        assert!(hub.view().show_session);
    }

    #[test]
    fn add_current_without_login_reports_no_account() {
        let hub = hub(FakeHttp::offline(), MemorySecretStore::new(), AccountsState::default());
        hub.request(Cmd::AddCurrent);
        assert_eq!(hub.step(NOW, &cfg()).notices, vec![Notice::NoAccount]);
    }

    #[test]
    fn add_current_stores_a_slot_and_persists() {
        let secrets = MemorySecretStore::new().with(LIVE_SERVICE, "u", &live("tok-1"));
        let profile = r#"{"account":{"email":"anna@example.com"},"organization":{"rate_limit_tier":"default_claude_max_5x"}}"#;
        let hub = hub(FakeHttp::json(200, profile), secrets, AccountsState::default());
        hub.request(Cmd::AddCurrent);
        let step = hub.step(NOW, &cfg());
        let persist = step.persist.expect("gespeichert");
        assert!(persist.index.contains("anna@example.com"));
        assert!(persist.active.is_some());
        assert_eq!(hub.view().accounts.len(), 1);
        assert_eq!(hub.view().accounts[0].plan.as_deref(), Some("Max"));
    }

    #[test]
    fn remove_drops_the_slot_and_persists() {
        let secrets = MemorySecretStore::new().with(STORE_SERVICE, "a1", &live("tok-1"));
        let state = AccountsState { accounts: vec![account("a1", "anna@example.com")], active_id: None };
        let hub = hub(FakeHttp::offline(), secrets, state);
        hub.request(Cmd::Remove("a1".into()));
        let step = hub.step(NOW, &cfg());
        assert_eq!(step.persist.expect("gespeichert").index, "[]");
        assert!(hub.view().accounts.is_empty());
    }

    #[test]
    fn manual_switch_polls_the_new_account_once_and_restarts_the_poll_interval() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let captured = calls.clone();
        let http = FakeHttp::new(move |req| {
            if !req.url.ends_with("/usage") {
                return Err(kadrell_accounts::HttpError("offline".into()));
            }
            let token = req.header("Authorization").unwrap().to_string();
            let used = if token == "Bearer tok-b" { 42 } else { 12 };
            lock(&captured).push(token);
            Ok(kadrell_accounts::HttpResponse {
                status: 200, headers: vec![], body: format!(r#"{{"seven_day":{{"utilization":{used}}}}}"#).into_bytes(),
            })
        });
        let secrets = MemorySecretStore::new()
            .with(LIVE_SERVICE, "u", &live("tok-a"))
            .with(STORE_SERVICE, "b", r#"{"accessToken":"tok-b","refreshToken":"r","expiresAt":9999999999999}"#);
        let state = AccountsState { accounts: vec![account("a", "a@example.com"), account("b", "b@example.com")], active_id: Some("a".into()) };
        let hub = hub(http, secrets, state);
        lock(&hub.timing).last_inactive = NOW + 400.;
        hub.step(NOW, &cfg());
        hub.request(Cmd::Switch("b".into()));
        hub.step(NOW + 100., &cfg());
        assert_eq!(hub.view().active_id.as_deref(), Some("b"));
        assert_eq!(hub.view().usage.weekly, Some(42));
        assert_eq!(hub.view().measured_at, Some(NOW + 100.));
        hub.step(NOW + 300., &cfg());
        assert_eq!(*lock(&calls), ["Bearer tok-a", "Bearer tok-b"]);
        hub.step(NOW + 400., &cfg());
        assert_eq!(*lock(&calls), ["Bearer tok-a", "Bearer tok-b", "Bearer tok-b"]);
        assert_eq!(hub.view().measured_at, Some(NOW + 400.));
    }

    #[test]
    fn a_measurement_writes_usage_json_and_other_devices_reach_the_view() {
        let dir = std::env::temp_dir().join(format!("kadrell-share-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let claude_json = dir.join(".claude.json");
        std::fs::write(dir.join(ALL_FILE), r#"{"konten":[{"konto":"0123456789abcdef","name":"Ultra 0123","weekly":7,"gemessen":1799999000}]}"#).unwrap();
        let body = r#"{"seven_day":{"utilization":25,"resets_at":"2030-01-05T10:00:00Z"}}"#;
        let run = |write: bool| {
            let secrets = MemorySecretStore::new().with(LIVE_SERVICE, "u", &live("tok-1"));
            let state = AccountsState { accounts: vec![account("a1", "anna@example.com")], active_id: Some("a1".into()) };
            let mut hub = hub(FakeHttp::json(200, body), secrets, state);
            hub.share_with(Share { dir: dir.clone(), claude_json: claude_json.clone(), write }, codex::Profiles::new(Arc::new(|_, _| Ok(None)), POLL_INTERVAL));
            hub.step(NOW, &cfg());
            hub
        };
        run(false);
        assert!(!dir.join(OWN_FILE).exists(), "a temporary profile never writes");
        let hub = run(true);
        let text = std::fs::read_to_string(dir.join(OWN_FILE)).unwrap();
        assert!(!text.contains('@') && !text.contains("tok-1"), "{text}");
        assert!(text.contains(&account_key("anna@example.com")) && text.contains("\"weekly\":25.0"), "{text}");
        assert_eq!(hub.view().others[0].0, "Ultra 0123");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Steps until `usage.json` holds the Codex entry, at most 30 seconds.
    fn wait_for_codex(hub: &Hub, file: &std::path::Path, now: f64) -> String {
        for _ in 0..300 {
            hub.step(now, &cfg());
            let text = std::fs::read_to_string(file).unwrap_or_default();
            if text.contains("codex") {
                return text;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("no Codex entry in {}", file.display());
    }

    /// A hub that writes to a fresh folder `name`.
    fn sharing_hub(name: &str, http: FakeHttp, codex: codex::Reader) -> (Hub, PathBuf) {
        let dir = std::env::temp_dir().join(format!("kadrell-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let secrets = MemorySecretStore::new().with(LIVE_SERVICE, "u", &live("tok-1"));
        let mut hub = hub(http, secrets, AccountsState::default());
        hub.share_with(Share { claude_json: dir.join(".claude.json"), dir: dir.clone(), write: true }, super::codex::Profiles::new(codex, POLL_INTERVAL));
        (hub, dir)
    }

    #[test]
    fn recorded_codex_answer_reaches_usage_json_without_email_and_ids() {
        let codex: codex::Reader = Arc::new(|_, _| codex::tests::recorded(codex::tests::RECORDED));
        let (hub, dir) = sharing_hub("codex-share-test", FakeHttp::offline(), codex);
        let text = wait_for_codex(&hub, &dir.join(OWN_FILE), NOW);
        for secret in ["@", "anna", "example", "user-", "0000-4000", "tok-1"] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
        let key = kadrell_accounts::codex_key("anna@example.com");
        let entry = format!(
            r#"{{"aktiv":null,"konten":[{{"konto":"{key}","provider":"codex","name":"Plus {}","plan":"Plus","session":0.0,"weekly":1.0,"fable":null,"session_reset":1798567023,"weekly_reset":1799106057,"gemessen":1798549023}}]}}"#,
            &key[..4]
        );
        assert_eq!(text, entry);
        // The merged file brings this device's own account back: it is not one of another device.
        std::fs::write(dir.join(ALL_FILE), &text).unwrap();
        hub.step(NOW, &cfg());
        assert!(hub.view().others.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_codex_measurement_is_recorded_once_and_gets_its_own_chart() {
        // Weekly window only, like a Prolite plan. The second reading fails, the third brings a new value.
        let reader: codex::Reader = Arc::new(|now, _| {
            let used = match (now - NOW) as i64 {
                0 => 6.,
                300 => return Err("offline"),
                _ => 11.,
            };
            Ok(Some(SharedAccount {
                konto: "86fd63010bd729e9".into(),
                provider: Some("codex".into()),
                name: Some("Prolite 86fd".into()),
                weekly: Some(used),
                weekly_reset: Some((NOW + 500_000.) as i64),
                gemessen: now as i64,
                ..Default::default()
            }))
        });
        let (mut hub, dir) = sharing_hub("codex-history-test", FakeHttp::offline(), reader);
        let local = dir.join("usage-history.jsonl");
        let _ = std::fs::remove_file(&local);
        hub.history = Mutex::new(UsageHistory::new(local.clone()));
        for at in [NOW, NOW + 300., NOW + 600.] {
            for _ in 0..20 {
                hub.step(at, &cfg());
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        let rows: Vec<_> = hub.samples().iter().map(|s| (s.account.clone(), s.t, s.session, s.weekly, s.fable)).collect();
        let id = "codex:86fd63010bd729e9".to_string();
        assert_eq!(rows, [(id.clone(), NOW, None, Some(6), None), (id.clone(), NOW + 600., None, Some(11), None)]);
        let shared = std::fs::read_to_string(dir.join(HISTORY_FILE)).unwrap();
        let line = |t: f64, used: &str| format!("{{\"konto\":\"86fd63010bd729e9\",\"name\":\"Prolite 86fd\",\"gemessen\":{t},\"weekly\":{used},\"fable\":null}}\n");
        assert_eq!(shared, line(NOW, "6.0") + &line(NOW + 600., "11.0"));
        let source = hub.view().sources.pop().unwrap();
        assert_eq!((source.id, source.title.as_str()), (id, "Codex · Prolite 86fd"));
        assert_eq!(source.kinds, [kadrell_accounts::LimitKind::Weekly]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_codex_login_in_two_homes_is_one_chart() {
        let at = |gemessen| SharedAccount { konto: "86fd63010bd729e9".into(), weekly: Some(5.), gemessen, ..Default::default() };
        let homes = BTreeMap::from([(String::new(), at(200)), ("/work".to_string(), at(100))]);
        let hub = hub(FakeHttp::offline(), MemorySecretStore::new(), AccountsState::default());
        let sources = limit_sources(&lock(&hub.service), &homes, NOW, cfg().lang);
        assert_eq!(sources.len(), 2, "the Claude account and one Codex account");
        assert_eq!(sources[1].current.as_ref().map(|s| s.t), Some(200.));
    }

    /// The real `codex` of this machine: `cargo test -p kadrell-app real_codex -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs an installed Codex with a ChatGPT login"]
    fn real_codex_account_reaches_usage_json() {
        let env = std::env::vars().collect();
        let codex = codex::reader(env, crate::ui::folders::home_dir());
        let (hub, dir) = sharing_hub("codex-real-test", FakeHttp::offline(), codex);
        println!("{}", wait_for_codex(&hub, &dir.join(OWN_FILE), crate::state::now_secs()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_shared_history_is_built_at_start_and_grows_with_each_measurement() {
        let dir = std::env::temp_dir().join(format!("kadrell-shared-history-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let local = dir.join("usage-history.jsonl");
        let old = "{\"t\":1799990100.5,\"account\":\"a1\",\"weekly\":20}\n{\"t\":1799990200.5,\"account\":\"a1\",\"weekly\":21}\n{\"t\":1799990200.5,\"account\":\"current\",\"weekly\":9}\n";
        std::fs::write(&local, old).unwrap();
        let body = r#"{"seven_day":{"utilization":25,"resets_at":"2030-01-05T10:00:00Z"}}"#;
        let run = |write: bool| {
            let secrets = MemorySecretStore::new().with(LIVE_SERVICE, "u", &live("tok-1"));
            let state = AccountsState { accounts: vec![account("a1", "anna@example.com")], active_id: Some("a1".into()) };
            let mut hub = Hub::with(state, local.clone(), &cfg(), NOW, Arc::new(FakeHttp::json(200, body)), Arc::new(secrets), None);
            hub.share = Some(Share { dir: dir.clone(), claude_json: dir.join(".claude.json"), write });
            hub
        };
        run(false).first_time(NOW, cfg().lang);
        assert!(!dir.join(HISTORY_FILE).exists(), "a temporary profile never writes");
        let hub = run(true);
        hub.first_time(NOW, cfg().lang);
        assert_eq!(std::fs::read_to_string(&local).unwrap(), old, "the local history is only read");
        hub.step(NOW, &cfg());
        let text = std::fs::read_to_string(dir.join(HISTORY_FILE)).unwrap();
        assert!(!text.contains('@') && !text.contains("tok-1"), "{text}");
        let lines: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let values: Vec<_> = lines.iter().map(|l| (l["gemessen"].as_i64(), l["weekly"].as_f64())).collect();
        assert_eq!(values, [(Some(1_799_990_200), Some(21.)), (Some(NOW as i64), Some(25.))]);
        assert!(std::fs::read_to_string(&local).unwrap().starts_with(old), "and only grows by its own measurement");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn usage_poll_fills_the_view_and_records_history() {
        let secrets = MemorySecretStore::new().with(LIVE_SERVICE, "u", &live("tok-1"));
        let body = r#"{"five_hour":{"utilization":40,"resets_at":"2030-01-01T10:00:00Z"},"seven_day":{"utilization":25,"resets_at":"2030-01-05T10:00:00Z"}}"#;
        let state = AccountsState { accounts: vec![account("a1", "anna@example.com")], active_id: Some("a1".into()) };
        let hub = hub(FakeHttp::json(200, body), secrets, state);
        hub.step(NOW, &cfg());
        let view = hub.view();
        assert_eq!(view.usage.weekly, Some(25));
        assert_eq!(view.usage.session, Some(40));
        assert_eq!(view.measured_at, Some(NOW));
        assert_eq!(view.active_title().as_deref(), Some("anna@example.com"));
    }
}
