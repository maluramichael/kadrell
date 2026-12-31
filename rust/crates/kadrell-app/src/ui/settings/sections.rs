//! Die Abschnitte des Einstellungsdialogs, je Tab (`tabs::Tab`) in Lesereihenfolge, aus `Settings` gebaut. Titel sind die deutschen Texte aus `Localizable.xcstrings` (Englisch kommt mit Fluent).

use std::rc::Rc;

use kadrell_claude::codex;
use kadrell_core::Settings;
use kadrell_core::hotkeys::{self, HotkeyAction};
use kadrell_core::settings::{
    Ask, AUTO_DETACH_RANGE, AUTOSWITCH_RANGE, CLAUDE_EFFORTS, CLAUDE_MODELS, CLAUDE_MODES, FONT_SIZES,
    LINE_SPACING_PERCENT, Language, NotificationLevel, PIXEL_RANGE, RawEnum, SCROLLBACK_RANGE, SidebarStyle,
    SoundLevel, StatusBarDisplay, UI_SCALE_PERCENT,
};
use serde_json::Value;

use super::backend::{Backend, CodexAccountInfo, ProviderStatus};
use super::model::{Block, Btn, Control, Icon, Msg, Provider, Row, Setter, Tone};
use super::shortcut::{self, Platform};
use super::tabs::Tab;
use crate::lang::{de, tx};
use kadrell_i18n::trd;
use crate::theme::Theme;

/// Anbieter, dessen Status eine Änderung dieser Zeile neu prüfen lässt (Schalter, Adresse, Pfade).
pub fn provider_of(row: &str) -> Option<Provider> {
    match row {
        "ollamaEnabled" | "ollamaUrl" => Some(Provider::Ollama),
        "llamaEnabled" | "llamaBinary" | "llamaModelsDir" | "llamaUrl" => Some(Provider::LlamaCpp),
        _ => None,
    }
}

/// Zeilen-Ids der Eingabefelder „Modell laden“ und „Auf ollama.com suchen“.
pub const PULL_ROW: &str = "ollamaPull";
pub const SEARCH_ROW: &str = "ollamaSearch";

use kadrell_models::DEFAULT_OLLAMA_URL;

/// Alles, was die Abschnitte zum Bauen brauchen.
pub struct Context<'a> {
    pub settings: &'a Settings,
    pub backend: &'a dyn Backend,
    /// Id des Schemas, das gerade gilt (kann vom gespeicherten abweichen, solange nichts gewählt wurde).
    pub theme_id: &'a str,
    pub platform: Platform,
}

fn t(s: &str) -> String {
    s.to_string()
}

/// Text mit „Finder“, unter Windows mit „Explorer“.
fn file_manager_text(source: &str) -> String {
    let text = tx(source);
    if cfg!(target_os = "macos") { text } else { text.replace("Finder", crate::lang::file_manager()) }
}

fn setter<T: 'static>(f: impl Fn(&mut Settings, T) + 'static) -> Setter<T> {
    Rc::new(f)
}

fn block(title: &str, note: &str, rows: Vec<Row>) -> Block {
    Block { heading: Some((tx(title), tx(note))), subtitle: None, rows, keep_all: vec![tx(title), tx(note)] }
}

// MARK: Steuerelemente

fn select(id: &str, title: &str, options: Vec<(String, String)>, value: String, set: Setter<String>) -> Row {
    Row::new(id, title, Control::Select { options, value, set })
}

/// Dropdown „an/aus“ wie in der Mac-App.
fn on_off(id: &str, title: &str, value: bool, set: impl Fn(&mut Settings, bool) + 'static) -> Row {
    let options = vec![(t("on"), tx(de!("an"))), (t("off"), tx(de!("aus")))];
    select(id, title, options, t(if value { "on" } else { "off" }), setter(move |s, v: String| set(s, v == "on")))
}

/// Dropdown über die Fälle einer Aufzählung des Kerns.
fn choice<T: RawEnum + 'static>(
    id: &str,
    title: &str,
    all: &'static [T],
    label: fn(T) -> &'static str,
    current: T,
    set: fn(&mut Settings, T),
) -> Row {
    let options = all.iter().map(|c| (t(c.raw()), tx(label(*c)))).collect();
    select(id, title, options, t(current.raw()), setter(move |s, v: String| T::from_raw(&v).into_iter().for_each(|c| set(s, c))))
}

/// Texte als Dropdown, `""` heißt Claude-Standard.
fn texts(id: &str, title: &str, values: &[&str], current: String, set: fn(&mut Settings, &str)) -> Row {
    let options = values.iter().map(|v| (t(v), if v.is_empty() { tx(de!("Standard")) } else { t(v) })).collect();
    select(id, title, options, current, setter(move |s, v: String| set(s, &v)))
}

#[allow(clippy::too_many_arguments)]
fn slider(id: &str, title: &str, value: f64, range: (f64, f64), step: f64, unit: &str, live: bool, set: impl Fn(&mut Settings, f64) + 'static) -> Row {
    let control = Control::Slider { value, min: range.0, max: range.1, step, unit: tx(unit), live, set: setter(set) };
    Row::new(id, title, control)
}

fn text_field(id: &str, title: &str, placeholder: &str, value: String, set: Option<Setter<String>>, buttons: Vec<Btn>) -> Row {
    Row::new(id, title, Control::Text { placeholder: tx(placeholder), value, set, buttons })
}

fn string_field(id: &str, title: &str, placeholder: &str, key: &'static str, default: &str, s: &Settings) -> Row {
    let set = setter(move |s: &mut Settings, v: String| s.set(key, Value::String(v)));
    text_field(id, title, placeholder, s.string_or(key, default), Some(set), vec![])
}

// MARK: Abschnitte

fn sessions(c: &Context) -> Block {
    let s = c.settings;
    let home = super::super::folders::home_dir();
    let folder = super::super::folders::short_path(&s.start_folder(std::path::Path::new(&home)), &home);
    let pick = Btn::icon(Icon::Folder, Msg::Browse { row: t("startFolder"), files: false }).tip(file_manager_text(de!("Im Finder wählen")));
    let browse = vec![pick];
    let start_folder = setter(|s: &mut Settings, v: String| {
        let v = v.trim();
        if !v.is_empty() {
            s.set_start_folder(v);
        }
    });
    let editor = setter(|s: &mut Settings, v: String| s.set_editor_command(v.trim()));
    let rows = vec![
        text_field("startFolder", de!("Projektordner für ⌘N (nach Git-Repos durchsucht)"), "", folder, Some(start_folder), browse),
        text_field("editorCommand", de!("Externer Editor (Kommando wie im Terminal)"), de!("z. B. code"), s.editor_command(), Some(editor), vec![]),
        slider("autoDetach", de!("Fertige Sessions automatisch trennen (0 = nie)"), s.auto_detach_minutes() as f64, AUTO_DETACH_RANGE, 5., de!("min"), true, |s, v| {
            s.set_auto_detach_minutes(v as i64)
        }),
        select(
            "closeTileOnExit",
            de!("Wenn Claude endet (zweimal ⌃C, /exit)"),
            vec![(t("keep"), tx(de!("Kachel bleibt, Klick setzt fort"))), (t("close"), tx(de!("Kachel schließen")))],
            t(if s.close_tile_on_exit() { "close" } else { "keep" }),
            setter(|s, v: String| s.set_close_tile_on_exit(v == "close")),
        ),
    ];
    block(de!("Sessions"), "", rows)
}

fn claude(c: &Context) -> Block {
    let s = c.settings;
    let rows = vec![
        on_off("claudeFullscreen", de!("Im Fullscreen starten (kein doppelter Text beim Scrollen)"), s.claude_fullscreen(), Settings::set_claude_fullscreen),
        on_off("claudeAllowBypass", de!("Bypass-Modus erlauben (--allow-dangerously-skip-permissions)"), s.claude_allow_bypass(), Settings::set_claude_allow_bypass),
        texts("claudeMode", de!("Startmodus"), &CLAUDE_MODES, s.claude_mode(), Settings::set_claude_mode),
        texts("claudeModel", de!("Modell"), &CLAUDE_MODELS, s.claude_model(), Settings::set_claude_model),
        texts("claudeEffort", de!("Effort"), &CLAUDE_EFFORTS, s.claude_effort(), Settings::set_claude_effort),
        on_off(
            "controlOtherSessions",
            de!("Sessions dürfen andere Sessions steuern (kadrell send, capture, kill)"),
            s.control_other_sessions(),
            Settings::set_control_other_sessions,
        ),
    ];
    block(de!("Claude"), de!("gilt für neu gestartete Claude-Prozesse"), rows)
}

/// Modell und Effort kommen aus der Liste, die Codex selbst pflegt. Ein gespeicherter Wert, der dort fehlt, bleibt wählbar.
fn codex(c: &Context) -> Block {
    let s = c.settings;
    let models = c.backend.codex_models();
    let (model, effort) = (s.codex_model(), s.codex_effort());
    let efforts = models.iter().find(|m| m.id == model).map(|m| m.efforts.clone()).filter(|e| !e.is_empty());
    let efforts = efforts.unwrap_or_else(|| codex::EFFORTS.map(String::from).to_vec());
    let rows = vec![
        on_off("codexEnabled", de!("Unter „Starten mit“ anbieten, wenn installiert"), s.codex_enabled(), Settings::set_codex_enabled),
        texts("codexMode", de!("Startmodus"), &codex::MODES, s.codex_mode(), Settings::set_codex_mode),
        optional("codexModel", de!("Modell"), models.into_iter().map(|m| (m.id, m.name)).collect(), model, Settings::set_codex_model),
        optional("codexEffort", de!("Effort"), efforts.into_iter().map(|e| (e.clone(), e)).collect(), effort, Settings::set_codex_effort),
    ];
    block(de!("Codex"), de!("gilt für neu gestartete Codex-Prozesse"), rows)
}

/// Dropdown mit „Standard“ vorn; ein gespeicherter Wert, den es nicht mehr gibt, steht markiert am Ende.
fn optional(id: &str, title: &str, mut options: Vec<(String, String)>, current: String, set: fn(&mut Settings, &str)) -> Row {
    options.insert(0, (String::new(), tx(de!("Standard"))));
    if !options.iter().any(|(v, _)| *v == current) {
        options.push((current.clone(), trd!("%@ (nicht vorhanden)", current.as_str())));
    }
    select(id, title, options, current, setter(move |s, v: String| set(s, &v)))
}

fn account_rows(c: &Context) -> Vec<Row> {
    let active = c.backend.active_account();
    let accounts = c.backend.accounts();
    let mut rows: Vec<Row> = accounts.iter().map(|a| account_row(a, active.as_deref())).collect();
    let current = c.backend.current_email();
    if current.is_none() || !accounts.iter().any(|a| Some(&a.email) == current.as_ref()) {
        let text = current.unwrap_or_default();
        let add = Control::Info { text, tone: Tone::Muted, buttons: vec![Btn::text(de!("Hinzufügen"), Msg::AddAccount)] };
        rows.push(Row::new("addAccount", de!("Angemeldeten Account hinzufügen"), add));
    }
    rows
}

fn account_row(a: &super::backend::AccountInfo, active: Option<&str>) -> Row {
    let title = format!("{}{}", a.email, a.plan.as_ref().map(|p| format!(" · {p}")).unwrap_or_default());
    let mut buttons = Vec::new();
    let is_active = Some(a.id.as_str()) == active;
    if !is_active {
        buttons.push(Btn::text(de!("Wechseln"), Msg::SwitchAccount(a.id.clone())));
    }
    buttons.push(Btn::text(de!("Entfernen"), Msg::RemoveAccount(a.id.clone())));
    let text = if is_active { tx(de!("aktiv")) } else { String::new() };
    Row::new(&format!("account.{}", a.id), &title, Control::Info { text, tone: Tone::Accent, buttons })
}

fn claude_usage(c: &Context) -> Block {
    let s = c.settings;
    let rows = vec![
        on_off("autoswitchEnabled", de!("Automatisch wechseln bei Limit"), s.autoswitch_enabled(), Settings::set_autoswitch_enabled),
        slider("autoswitchThreshold", de!("Umschalten ab Auslastung"), s.autoswitch_threshold() as f64, AUTOSWITCH_RANGE, 1., "%", true, |s, v| {
            s.set_autoswitch_threshold(v as i64)
        }),
        on_off("autoswitchNotice", de!("Wechsel-Meldung anzeigen"), s.autoswitch_notice(), Settings::set_autoswitch_notice),
        on_off("autoswitchPaceWarning", de!("Warnen bei zu schnellem 7-Tage-Verbrauch"), s.autoswitch_pace_warning(), Settings::set_autoswitch_pace_warning),
        on_off("autoswitchOnPace", de!("Nach Wochentempo verteilen"), s.autoswitch_on_pace(), Settings::set_autoswitch_on_pace),
        on_off("barShowSession", de!("5-Stunden-Limit in der Leiste (bei Ultra nie)"), s.bar_show_session(), Settings::set_bar_show_session),
        on_off("barShowWeekly", de!("7-Tage-Limit in der Leiste"), s.bar_show_weekly(), Settings::set_bar_show_weekly),
        on_off("barShowFable", de!("Fable-Kontingent in der Leiste"), s.bar_show_fable(), Settings::set_bar_show_fable),
    ];
    block(de!("Claude-Nutzung"), "", rows)
}

fn codex_accounts(accounts: Vec<CodexAccountInfo>) -> Block {
    let rows = if accounts.is_empty() {
        vec![Row::new("codexAccount.empty", de!("Kein Codex-Konto gefunden"), Control::Info {
            text: "codex login".into(), tone: Tone::Muted, buttons: vec![],
        })]
    } else {
        accounts.into_iter().map(|a| {
            let profile = std::path::Path::new(&a.home).file_name().and_then(|name| name.to_str());
            let profile = profile.map(str::to_string).unwrap_or_else(|| tx(de!("Standard")));
            let title = format!("{profile} · {}", a.name);
            let (text, buttons) = if a.active {
                (tx(de!("aktiv")), vec![])
            } else {
                (String::new(), vec![Btn::text(de!("Wechseln"), Msg::SwitchCodexAccount(a.home.clone()))])
            };
            Row::new(&format!("codexAccount.{}", a.home), &title, Control::Info { text, tone: Tone::Accent, buttons })
        }).collect()
    };
    block(de!("Codex-Konten"), de!("gilt für neu gestartete Codex-Prozesse"), rows)
}

fn language_label(l: Language) -> &'static str {
    match l {
        Language::System => de!("🌐  Sprache des Systems"),
        Language::De => "🇩🇪  Deutsch",
        Language::En => "🇬🇧  English",
    }
}

fn status_bar_label(d: StatusBarDisplay) -> &'static str {
    match d {
        StatusBarDisplay::Full => de!("Symbol und Text"),
        StatusBarDisplay::Icon => de!("nur Symbol"),
        StatusBarDisplay::Hidden => de!("aus"),
    }
}

/// Auswahl der Terminal-Schrift: die mitgelieferte und alle installierten Monospace-Familien (`appearance::fonts`).
/// Eine gespeicherte, die nicht dabei ist, steht vorn (wie in der Mac-App).
fn fonts(current: &str) -> Vec<(String, String)> {
    crate::appearance::fonts::choices(current).into_iter().map(|(v, d)| (t(&v), t(&d))).collect()
}

fn theme_row(c: &Context) -> Row {
    let options = Theme::all().iter().map(|th| (t(th.id), t(th.name))).collect();
    select("colorTheme", de!("Farbschema"), options, t(c.theme_id), setter(|s, v: String| s.set_color_theme(&v)))
}

fn appearance(c: &Context) -> Block {
    let s = c.settings;
    let font_name = s.terminal_font_name();
    let font = select("terminalFontName", de!("Terminal-Schrift"), fonts(&font_name), font_name.clone(), setter(|s, v: String| s.set_terminal_font_name(&v)));
    let mut rows = vec![
        choice("language", de!("Sprache"), Language::ALL, language_label, s.language(), Settings::set_language),
        theme_row(c),
        choice("statusBar", de!("Menüleiste"), StatusBarDisplay::ALL, status_bar_label, s.status_bar(), Settings::set_status_bar),
        slider("uiScale", de!("UI-Größe"), s.ui_scale() * 100., UI_SCALE_PERCENT, 5., "%", false, |s, v| s.set_ui_scale(v / 100.)),
        font,
    ];
    rows.extend(terminal_rows(c));
    block(de!("Darstellung"), "", rows)
}

fn terminal_rows(c: &Context) -> Vec<Row> {
    let s = c.settings;
    let size_title = tx(de!("Terminal-Schriftgröße  ⌘+ ⌘- ⌘0  ⌘ Mausrad"));
    let mut rows = vec![
        slider("terminalFontSize", &size_title, s.terminal_font_size(), FONT_SIZES, 1., "pt", true, Settings::set_terminal_font_size),
        slider("terminalLineSpacing", de!("Zeilenabstand"), s.terminal_line_spacing() * 100., LINE_SPACING_PERCENT, 5., "%", true, |s, v| {
            s.set_terminal_line_spacing(v / 100.)
        }),
        slider("terminalPadding", de!("Innenabstand der Kacheln"), s.terminal_padding(), PIXEL_RANGE, 1., "px", true, Settings::set_terminal_padding),
        slider("terminalScrollback", de!("Verlauf zum Zurückscrollen"), s.terminal_scrollback() as f64, SCROLLBACK_RANGE, 1_000., de!("Zeilen"), true, |s, v| {
            s.set_terminal_scrollback(v as i64)
        }),
        slider("tileGap", de!("Abstand zwischen Kacheln"), s.tile_gap(), PIXEL_RANGE, 1., "px", true, Settings::set_tile_gap),
    ];
    if c.platform == Platform::Mac {
        rows.push(on_off("terminalMetal", de!("Terminal auf der GPU zeichnen (Metal)"), s.terminal_metal(), Settings::set_terminal_metal));
    }
    rows
}

fn customize(c: &Context) -> Block {
    let s = c.settings;
    let buttons = vec![
        Btn::icon(Icon::Image, Msg::Browse { row: t("backgroundImage"), files: true }).tip(tx(de!("Bild wählen"))),
        Btn::icon(Icon::Cross, Msg::Clear(t("backgroundImage"))).tip(tx(de!("Kein Bild"))),
    ];
    let home = super::super::folders::home_dir();
    let shown = super::super::folders::short_path(&s.background_image(), &home);
    let store = setter(move |s: &mut Settings, v: String| s.set_background_image(&super::super::folders::normalize(&v, &home)));
    let image = text_field("backgroundImage", de!("Hintergrundbild"), de!("kein Bild · Datei hineinziehen"), shown, Some(store), buttons);
    let opacity = slider("tileOpacity", de!("Deckkraft von Baum und Kacheln"), s.tile_opacity() * 100., (0., 100.), 1., "%", true, |s, v| s.set_tile_opacity(v / 100.));
    block(de!("Anpassen"), de!("Bild hinter Baum und Kacheln"), vec![image, opacity])
}

fn sidebar_label(s: SidebarStyle) -> &'static str {
    if s == SidebarStyle::Classic { de!("Klassisch") } else { de!("Kompakt") }
}

fn sound_label(l: SoundLevel) -> &'static str {
    match l {
        SoundLevel::Off => de!("aus"),
        SoundLevel::Important => de!("nur wartet und fertig"),
        SoundLevel::All => de!("alle"),
    }
}

fn notification_label(l: NotificationLevel) -> &'static str {
    match l {
        NotificationLevel::Off => de!("aus"),
        NotificationLevel::Waiting => de!("nur wartet"),
        NotificationLevel::All => de!("wartet und fertig"),
    }
}

fn tree(c: &Context) -> Block {
    let s = c.settings;
    let rows = vec![
        choice("sidebarStyle", de!("Design des Baums"), SidebarStyle::ALL, sidebar_label, s.sidebar_style(), Settings::set_sidebar_style),
        on_off("sidebarShowAge", de!("Laufzeit im Baum"), s.sidebar_show_age(), Settings::set_sidebar_show_age),
        on_off("stackShowPath", de!("Pfad in Stack-Zeilen"), s.stack_show_path(), Settings::set_stack_show_path),
        on_off("showLastMessage", de!("Letzte Antwort von Claude im Baum"), s.show_last_message(), Settings::set_show_last_message),
        choice("sounds", de!("Sounds"), SoundLevel::ALL, sound_label, s.sounds(), Settings::set_sounds),
        choice("notifications", de!("Systembenachrichtigungen"), NotificationLevel::ALL, notification_label, s.notifications(), Settings::set_notifications),
    ];
    block(de!("Baum und Kacheln"), "", rows)
}

fn updates(c: &Context) -> Block {
    let row = on_off("checkForUpdates", de!("Nach Updates suchen"), c.settings.check_for_updates(), Settings::set_check_for_updates);
    block(de!("Updates"), "", vec![row])
}

/// Auswahl „Auto-Modus zeigt“: zwei Schalter als ein Dropdown.
fn auto_show_row(s: &Settings) -> Row {
    let options = [("waiting", de!("wartende")), ("running", de!("arbeitende")), ("both", de!("wartende und arbeitende")), ("none", de!("keine"))];
    let value = match (s.auto_waiting(), s.auto_running()) {
        (true, false) => "waiting",
        (false, true) => "running",
        (true, true) => "both",
        (false, false) => "none",
    };
    let set = setter(|s: &mut Settings, v: String| {
        s.set_auto_waiting(v == "waiting" || v == "both");
        s.set_auto_running(v == "running" || v == "both");
    });
    select("autoShow", de!("Zeigt"), options.iter().map(|(a, b)| (t(a), tx(b))).collect(), t(value), set)
}

fn auto_mode(c: &Context) -> Block {
    let s = c.settings;
    let scope = select(
        "autoAllSessions",
        de!("Gilt für"),
        vec![(t("all"), tx(de!("alle Sessions"))), (t("selection"), tx(de!("nur die Auswahl im Baum")))],
        t(if s.auto_all_sessions() { "all" } else { "selection" }),
        setter(|s, v: String| s.set_auto_all_sessions(v == "all")),
    );
    block(de!("Auto-Modus"), de!("AUTO in der Leiste"), vec![scope, auto_show_row(s)])
}

fn asks(c: &Context) -> Block {
    let rows = Ask::ALL
        .iter()
        .map(|&a| {
            let id = format!("ask.{}", a.raw());
            on_off(&id, a.title_key(), c.settings.ask_enabled(a), move |s, v| s.set_ask_enabled(a, v))
        })
        .collect();
    block(de!("Rückfragen"), de!("aus = ohne Nachfrage ausführen"), rows)
}

fn status_row(provider: Provider, c: &Context) -> Row {
    let status = c.backend.status(provider);
    let tip = status_tip(provider, &status);
    let busy = matches!(status, ProviderStatus::Checking);
    let (text, tone) = match status {
        ProviderStatus::Off => (tx(de!("aus")), Tone::Muted),
        ProviderStatus::Checking => (tx(de!("prüft …")), Tone::Muted),
        ProviderStatus::Ready(v) => (v, Tone::Accent),
        ProviderStatus::Failed(e) => (e, Tone::Error),
    };
    let buttons = vec![Btn::text(de!("Neu laden"), Msg::Reload(provider))];
    let row = Row::new(&format!("status.{provider:?}"), de!("Status"), Control::Info { text, tone, buttons });
    let row = tip.into_iter().fold(row, Row::with_tip);
    if busy { row.busy() } else { row }
}

/// Hilfetext der Statuszeile (`LocalStatusRow`): bereit zeigt die Version, ein Fehler dazu, was zu tun ist.
fn status_tip(provider: Provider, status: &ProviderStatus) -> Option<String> {
    let hint = match provider {
        Provider::Ollama => de!("Ollama starten (App oder ollama serve), Kadrell bringt keinen eigenen Dienst mit"),
        Provider::LlamaCpp => de!("llama.cpp installieren (brew install llama.cpp) oder den Pfad setzen"),
    };
    match status {
        ProviderStatus::Ready(v) => Some(v.clone()),
        ProviderStatus::Failed(e) => Some(format!("{e}\n{}", tx(hint))),
        ProviderStatus::Off | ProviderStatus::Checking => None,
    }
}

/// Installierte Modelle eines Anbieters. „Keine Modelle installiert“ nur, wenn der Anbieter bereit ist und nichts meldet
/// (bei einem Fehler steht der schon in der Statuszeile), danach ein Fehler beim Löschen.
fn model_rows(provider: Provider, c: &Context, armed: Option<&str>) -> Vec<Row> {
    let models = c.backend.models(provider);
    let mut rows: Vec<Row> = models.iter().map(|m| model_row(m, armed)).collect();
    if models.is_empty() && matches!(c.backend.status(provider), ProviderStatus::Ready(_)) {
        rows.push(Row::new(&format!("models.{provider:?}"), "", Control::Note(tx(de!("Keine Modelle installiert")))).unsearchable());
    }
    if let Some(e) = c.backend.action_error() {
        rows.push(Row::new(&format!("actionError.{provider:?}"), "", Control::Note(e)).unsearchable());
    }
    rows
}

/// Laufende und gescheiterte Downloads: Fortschritt mit „Abbrechen“, ein Fehler mit „OK“.
fn pull_rows(c: &Context) -> Vec<Row> {
    c.backend
        .pulls()
        .into_iter()
        .map(|p| {
            let (label, tone) = if p.failed { (de!("OK"), Tone::Error) } else { (de!("Abbrechen"), Tone::Muted) };
            let buttons = vec![Btn::text(label, Msg::CancelPull(p.id.clone()))];
            let control = Control::Pull { text: p.text, tone, fraction: (!p.failed).then_some(p.fraction).flatten(), buttons };
            Row::new(&format!("pull.{}", p.id), &p.name, control).unsearchable()
        })
        .collect()
}

/// Suchtreffer von ollama.com (höchstens 8). Ein Größen-Tag setzt nur `name:tag` ins Feld „Modell laden“, geladen wird
/// erst mit „Laden“, nach einem Blick auf die Größe.
fn search_rows(c: &Context) -> Vec<Row> {
    let state = c.backend.search_state();
    let mut rows: Vec<Row> = state
        .hits
        .iter()
        .take(8)
        .map(|h| {
            let mut buttons: Vec<Btn> = h.tags.iter().take(6).map(|tag| tag_button(tag, &format!("{}:{tag}", h.name))).collect();
            if buttons.is_empty() {
                buttons.push(Btn::text(de!("wählen"), Msg::PickPull(h.name.clone())));
            }
            Row::new(&format!("hit.{}", h.name), &h.name, Control::Model { detail: h.summary.clone(), buttons }).unsearchable()
        })
        .collect();
    if rows.is_empty()
        && let Some(note) = state.error
    {
        rows.push(Row::new("searchNote", "", Control::Note(note)).unsearchable());
    }
    rows
}

/// Taste mit dem Tag („4b“) als Beschriftung; sie ist ein Name aus der Bibliothek, kein übersetzbarer Text.
fn tag_button(tag: &str, full: &str) -> Btn {
    Btn { label: tag.to_string(), icon: None, msg: Msg::PickPull(full.to_string()), destructive: false, tip: None }
}

fn model_row(m: &super::backend::ModelInfo, armed: Option<&str>) -> Row {
    let is_armed = armed == Some(m.id.as_str());
    let mut buttons = Vec::new();
    if m.can_remove {
        let mut b = Btn::text(if is_armed { de!("Wirklich löschen") } else { de!("Löschen") }, Msg::DeleteModel(m.id.clone()));
        b.destructive = is_armed;
        buttons.push(b);
    }
    Row::new(&format!("model.{}", m.id), &m.name, Control::Model { detail: m.detail.clone(), buttons }).unsearchable()
}

fn ollama(c: &Context, armed: Option<&str>) -> Block {
    let s = c.settings;
    let enabled = s.bool_or("local.ollama.enabled", true);
    let mut rows = vec![on_off("ollamaEnabled", de!("Ollama nutzen"), enabled, |s, v| s.set("local.ollama.enabled", Value::Bool(v)))];
    if enabled {
        rows.push(string_field("ollamaUrl", de!("Adresse des Ollama-Dienstes"), DEFAULT_OLLAMA_URL, "local.ollama.url", DEFAULT_OLLAMA_URL, s));
        rows.push(status_row(Provider::Ollama, c));
        rows.extend(model_rows(Provider::Ollama, c, armed));
        let pull = vec![Btn::text(de!("Laden"), Msg::Pull(t(PULL_ROW)))];
        rows.push(text_field(PULL_ROW, de!("Modell laden (Name aus der Bibliothek)"), "qwen3:0.6b", String::new(), None, pull));
        rows.extend(pull_rows(c));
        let search = de!("Auf ollama.com suchen (Webseite, keine offizielle Schnittstelle)");
        rows.push(text_field(SEARCH_ROW, search, de!("z. B. qwen3"), String::new(), None, vec![]));
        rows.extend(search_rows(c));
    }
    block(de!("Lokale Modelle: Ollama"), de!("gezeigt wird nur, was installiert ist"), rows)
}

fn llama_cpp(c: &Context, armed: Option<&str>) -> Block {
    let s = c.settings;
    let enabled = s.bool_or("local.llama.enabled", false);
    let mut rows = vec![on_off("llamaEnabled", de!("llama.cpp nutzen"), enabled, |s, v| s.set("local.llama.enabled", Value::Bool(v)))];
    if enabled {
        let detected = c.backend.llama_detected().map_or_else(|| tx(de!("nicht gefunden")), |p| super::super::folders::short_path(&p, &super::super::folders::home_dir()));
        rows.push(string_field("llamaBinary", de!("Pfad zu llama-server (leer = automatisch)"), &detected, "local.llama.binary", "", s));
        rows.push(string_field("llamaModelsDir", de!("Modellordner mit GGUF-Dateien (optional)"), de!("nur der Cache von llama.cpp"), "local.llama.modelsDir", "", s));
        rows.push(string_field("llamaUrl", de!("Adresse eines laufenden llama-server (optional)"), de!("leer = Kadrell startet ihn"), "local.llama.url", "", s));
        rows.push(status_row(Provider::LlamaCpp, c));
        rows.extend(model_rows(Provider::LlamaCpp, c, armed));
        let hint = de!("Neue Modelle: einmal im Terminal mit llama-server -hf <Repo> laden (landet im Cache) oder GGUF-Dateien in den Modellordner legen");
        rows.push(Row::new("llamaHint", "", Control::Note(tx(hint))).unsearchable());
    }
    block(de!("Lokale Modelle: llama.cpp"), de!("ohne Adresse startet Kadrell llama-server selbst, er endet mit Kadrell"), rows)
}

/// Funktion mit lokalem Modell: Schlüssel, Titel, Text für „kein Modell“.
struct Feature {
    key: &'static str,
    title: &'static str,
    no_model: &'static str,
}

const FEATURES: [Feature; 3] = [
    Feature { key: "quickStart", title: de!("Schnellstart: Idee rein, Session raus"), no_model: de!("kein Modell (nur Namenssuche)") },
    Feature { key: "piSession", title: de!("Pi-Sessions"), no_model: de!("kein Modell (nur Claude)") },
    Feature { key: "sessionTitle", title: de!("Sessiontitel"), no_model: de!("kein Modell (Titel von Claude Code)") },
];

fn feature_rows(f: &Feature, c: &Context) -> Vec<Row> {
    let s = c.settings;
    let (on_key, model_key) = (format!("local.feature.{}.enabled", f.key), format!("local.feature.{}.model", f.key));
    let enabled_key = on_key.clone();
    let mut rows = vec![on_off(&format!("feature.{}.enabled", f.key), f.title, s.bool_or(&on_key, false), move |s, v| s.set(&enabled_key, Value::Bool(v)))];
    let mut options = vec![(t(""), tx(f.no_model))];
    if f.key == "piSession" {
        let label = tx(de!("Standard von Pi"));
        options.push((t(kadrell_claude::pi::PI_DEFAULT_SETTING), c.backend.pi_default().map_or(label.clone(), |d| format!("{label} ({d})"))));
    }
    options.extend(c.backend.available_models());
    let current = s.string_or(&model_key, "");
    if !current.is_empty() && !options.iter().any(|(v, _)| *v == current) {
        options.push((current.clone(), trd!("%@ (nicht vorhanden)", current.as_str())));
    }
    // Ein gewähltes Modell schaltet die Funktion gleich mit an, „kein Modell“ lässt den Schalter, wie er ist.
    let set = setter(move |s: &mut Settings, v: String| {
        s.set(&model_key, Value::String(v.clone()));
        if !v.is_empty() {
            s.set(&on_key, Value::Bool(true));
        }
    });
    rows.push(select(&format!("feature.{}.model", f.key), de!("Modell"), options, current, set));
    if f.key == "quickStart" {
        let strip = s.bool_or("local.quickStart.stripReference", true);
        let title = de!("Projektverweis aus dem ersten Prompt entfernen, wenn sicher");
        rows.push(on_off("quickStartStrip", title, strip, |s, v| s.set("local.quickStart.stripReference", Value::Bool(v))));
    }
    rows.extend(suggestion_row(f, c));
    rows
}

/// „Empfohlenes Modell“ einer Funktion, solange es nicht installiert ist und nicht gerade geladen wird.
fn suggestion_row(f: &Feature, c: &Context) -> Option<Row> {
    let wanted = kadrell_models::Feature::ALL.iter().find(|x| x.raw() == f.key)?.suggested_model()?;
    let id = wanted.string();
    if c.backend.available_models().iter().any(|(v, _)| *v == id) || c.backend.pulls().iter().any(|p| p.id == id) {
        return None;
    }
    let label = trd!("%@ laden und einschalten", wanted.name.as_str());
    let msg = Msg::UseSuggested { feature: f.key.to_string(), model: wanted.name };
    let button = Btn { label, icon: None, msg, destructive: false, tip: None };
    Some(Row::new(&format!("feature.{}.suggestion", f.key), de!("Empfohlenes Modell"), Control::Info { text: String::new(), tone: Tone::Normal, buttons: vec![button] }))
}

fn features(c: &Context) -> Block {
    let rows = FEATURES.iter().flat_map(|f| feature_rows(f, c)).collect();
    block(de!("Modelle für Funktionen"), de!("je Funktion an/aus und Modell aus den vorhandenen"), rows)
}

// MARK: Kürzel

/// Navigation; „Kacheln verwalten“ nimmt den Rest, damit keine Aktion verschwindet.
pub fn navigation_actions() -> Vec<HotkeyAction> {
    use HotkeyAction::*;
    let mut out = vec![FocusLeft, FocusRight, FocusUp, FocusDown, NextSession, PrevSession, LastSession, PreviewNext, PreviewPrev, NextWaiting];
    out.extend(HotkeyAction::ALL.iter().copied().filter(|a| a.tile_index().is_some()));
    out.extend([FocusSidebar, FocusWorkspace, FocusRightSidebar]);
    out
}

pub fn tile_actions() -> Vec<HotkeyAction> {
    let nav = navigation_actions();
    HotkeyAction::ALL.iter().copied().filter(|a| !nav.contains(a)).collect()
}

/// Titel einer Kürzel-Aktion in der eingestellten Sprache; „Kachel 1 bis 9“ stehen unter `Kachel %lld`.
pub fn hotkey_title(action: HotkeyAction) -> String {
    match action.tile_index() {
        Some(i) => trd!("Kachel %lld", i + 1),
        None => tx(&action.title_key()),
    }
}

fn hotkey_row(action: HotkeyAction, map: &hotkeys::HotkeyMap, platform: Platform) -> Row {
    let mut row = Row::new(action.raw(), &hotkey_title(action), Control::Hotkey(action));
    // Gefunden wird auch über den Hilfetext der Aktion (`SettingsSections.swift` `shown`).
    row.search.push(crate::misc::help::help_text(action));
    if let Some(k) = map.get(&action).filter(|k| !k.key.is_empty()) {
        row.search.push(shortcut::format(k, platform));
    }
    row
}

fn hotkey_block(first: bool, actions: Vec<HotkeyAction>, c: &Context) -> Block {
    let map = hotkeys::current(c.settings);
    let subtitle = if first { de!("Navigation") } else { de!("Kacheln verwalten") };
    let heading = first.then(|| (tx(de!("Tastenkürzel")), tx(de!("Kürzel anklicken, Tasten drücken · ⌫ entfernt"))));
    Block {
        heading,
        subtitle: Some(tx(subtitle)),
        rows: actions.into_iter().map(|a| hotkey_row(a, &map, c.platform)).collect(),
        keep_all: vec![tx(subtitle), tx(de!("Tastenkürzel"))],
    }
}

/// Abschnitte eines Tabs in Lesereihenfolge, die Spalten verteilen sich daraus von selbst.
/// `armed` ist das Modell, dessen „Löschen“ schon einmal gedrückt wurde.
pub fn build_tab(tab: Tab, c: &Context, armed: Option<&str>) -> Vec<Block> {
    match tab {
        Tab::General => vec![sessions(c), auto_mode(c), asks(c), updates(c)],
        Tab::Agents => vec![claude(c), codex(c)],
        Tab::Accounts => vec![
            block(de!("Claude-Konten"), "", account_rows(c)),
            codex_accounts(c.backend.codex_accounts()),
            claude_usage(c),
        ],
        Tab::Appearance => vec![appearance(c), customize(c), tree(c)],
        Tab::Models => vec![ollama(c, armed), llama_cpp(c, armed), features(c)],
        Tab::Shortcuts => vec![hotkey_block(true, navigation_actions(), c), hotkey_block(false, tile_actions(), c)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::settings::backend::MockBackend;

    fn build(c: &Context) -> Vec<Block> {
        Tab::ALL.into_iter().flat_map(|t| build_tab(t, c, None)).collect()
    }

    fn built() -> Vec<Block> {
        let settings = Settings::default();
        let backend = MockBackend::new();
        build(&Context { settings: &settings, backend: &backend, theme_id: "mocha", platform: Platform::Windows })
    }

    fn row<'a>(blocks: &'a [Block], id: &str) -> &'a Row {
        blocks.iter().flat_map(|b| &b.rows).find(|r| r.id == id).unwrap()
    }

    #[test]
    fn hotkey_parts_cover_all_47_actions_without_overlap() {
        assert_eq!(HotkeyAction::ALL.len(), 47);
        let (nav, tiles) = (navigation_actions(), tile_actions());
        assert_eq!(nav.len(), 22);
        assert_eq!(tiles.len(), 25);
        assert!(nav.iter().all(|a| !tiles.contains(a)));
        let mut all: Vec<_> = nav.into_iter().chain(tiles).collect();
        all.sort();
        let mut expected = HotkeyAction::ALL.to_vec();
        expected.sort();
        assert_eq!(all, expected);
    }

    /// Kein Abschnitt fehlt und keiner steht in zwei Tabs.
    #[test]
    fn each_block_is_in_its_tab() {
        let settings = Settings::default();
        let backend = MockBackend::new();
        let c = Context { settings: &settings, backend: &backend, theme_id: "mocha", platform: Platform::Windows };
        let heads = |t: Tab| -> Vec<String> { build_tab(t, &c, None).iter().map(|b| b.heading.as_ref().map(|h| h.0.clone()).unwrap_or_default()).collect() };
        assert_eq!(heads(Tab::General), ["Sessions", "Auto-Modus", "Rückfragen", "Updates"]);
        assert_eq!(heads(Tab::Agents), ["Claude", "Codex"]);
        assert_eq!(heads(Tab::Accounts), ["Claude-Konten", "Codex-Konten", "Claude-Nutzung"]);
        assert_eq!(heads(Tab::Appearance), ["Darstellung", "Anpassen", "Baum und Kacheln"]);
        assert_eq!(heads(Tab::Models), ["Lokale Modelle: Ollama", "Lokale Modelle: llama.cpp", "Modelle für Funktionen"]);
        assert_eq!(heads(Tab::Shortcuts), ["Tastenkürzel", ""]);
        assert_eq!(built().len(), 17);
    }

    #[test]
    fn only_inactive_codex_accounts_have_a_switch_button() {
        let block = codex_accounts(vec![
            CodexAccountInfo { home: String::new(), name: "Plus 1234".into(), active: true },
            CodexAccountInfo { home: "/codex/accounts/work".into(), name: "Team 5678".into(), active: false },
        ]);
        let controls = &block.rows;
        assert!(matches!(&controls[0].control, Control::Info { text, buttons, .. } if !text.is_empty() && buttons.is_empty()));
        assert!(matches!(&controls[1].control, Control::Info { buttons, .. }
            if buttons.len() == 1 && buttons[0].msg == Msg::SwitchCodexAccount("/codex/accounts/work".into())));
    }

    #[test]
    fn hotkey_rows_are_found_by_their_help_text() {
        let blocks = built();
        let row = row(&blocks, "nextWaiting");
        assert!(row.search.iter().any(|t| t.contains("wartet")), "{:?}", row.search);
    }

    #[test]
    fn status_tip_shows_the_version_or_the_error_with_a_hint() {
        let ready = ProviderStatus::Ready("0.9.1".into());
        assert_eq!(status_tip(Provider::Ollama, &ready).as_deref(), Some("0.9.1"));
        let failed = ProviderStatus::Failed("Connection refused".into());
        let tip = status_tip(Provider::LlamaCpp, &failed).unwrap();
        assert!(tip.starts_with("Connection refused\n") && tip.contains("brew install llama.cpp"), "{tip}");
        let tip = status_tip(Provider::Ollama, &failed).unwrap();
        assert!(tip.contains("ollama serve"), "{tip}");
        assert_eq!(status_tip(Provider::Ollama, &ProviderStatus::Off), None);
        assert_eq!(status_tip(Provider::Ollama, &ProviderStatus::Checking), None);
    }

    #[test]
    fn checking_status_shows_a_spinner() {
        let settings = Settings::default();
        let backend = MockBackend::new();
        let c = Context { settings: &settings, backend: &backend, theme_id: "mocha", platform: Platform::Windows };
        let row = status_row(Provider::Ollama, &c);
        assert_eq!(row.busy, matches!(backend.status(Provider::Ollama), ProviderStatus::Checking));
    }

    #[test]
    fn path_buttons_carry_a_tooltip() {
        let blocks = built();
        let tips = |id: &str| -> Vec<Option<String>> {
            let row = blocks.iter().flat_map(|b| &b.rows).find(|r| r.id == id).unwrap();
            let Control::Text { buttons, .. } = &row.control else { panic!("kein Textfeld") };
            buttons.iter().map(|b| b.tip.clone()).collect()
        };
        assert_eq!(tips("startFolder"), vec![Some(file_manager_text(de!("Im Finder wählen")))]);
        assert_eq!(tips("backgroundImage"), vec![Some("Bild wählen".to_string()), Some("Kein Bild".to_string())]);
    }

    #[test]
    fn local_rows_know_their_provider() {
        assert_eq!(provider_of("ollamaUrl"), Some(Provider::Ollama));
        assert_eq!(provider_of("llamaEnabled"), Some(Provider::LlamaCpp));
        assert_eq!(provider_of("startFolder"), None);
    }

    /// `SettingsModelTests.testChangesApplyImmediately`: der Setter wirkt ohne Speichern auf die Einstellungen.
    #[test]
    fn changes_apply_immediately_and_can_be_reverted() {
        let blocks = built();
        let row = row(&blocks, "stackShowPath");
        let Control::Select { set, value, .. } = &row.control else { panic!("kein Dropdown") };
        let mut s = Settings::default();
        let original = s.stack_show_path();
        assert_eq!(value, if original { "on" } else { "off" });
        set(&mut s, (if original { "off" } else { "on" }).to_string());
        assert_eq!(s.stack_show_path(), !original);
        set(&mut s, value.clone());
        assert_eq!(s.stack_show_path(), original);
    }

    /// `SettingsModelTests.testStoredTintedFallsBackToClassic`
    #[test]
    fn stored_tinted_falls_back_to_classic() {
        let s = Settings::from_bytes(br#"{"sidebar.style":"tinted"}"#);
        let backend = MockBackend::new();
        let blocks = build(&Context { settings: &s, backend: &backend, theme_id: "mocha", platform: Platform::Windows });
        let row = row(&blocks, "sidebarStyle");
        let Control::Select { options, value, .. } = &row.control else { panic!("kein Dropdown") };
        assert_eq!(value, "classic");
        assert_eq!(options.len(), 2);
    }

    #[test]
    fn language_options_carry_flags() {
        assert_eq!(language_label(Language::De), "🇩🇪  Deutsch");
        assert_eq!(language_label(Language::En), "🇬🇧  English");
        assert!(language_label(Language::System).starts_with('🌐'));
    }

    #[test]
    fn row_ids_are_unique() {
        let blocks = built();
        let mut ids: Vec<&str> = blocks.iter().flat_map(|b| b.rows.iter().map(|r| r.id.as_str())).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    #[test]
    fn color_scheme_offers_all_twelve() {
        let blocks = built();
        let row = row(&blocks, "colorTheme");
        let Control::Select { options, value, .. } = &row.control else { panic!("kein Dropdown") };
        assert_eq!(options.len(), 12);
        assert_eq!(value, "mocha");
    }

    #[test]
    fn a_setter_writes_straight_into_the_settings() {
        let blocks = built();
        let row = row(&blocks, "claudeModel");
        let Control::Select { set, .. } = &row.control else { panic!("kein Dropdown") };
        let mut s = Settings::default();
        set(&mut s, "opus".to_string());
        assert_eq!(s.claude_model(), "opus");
    }

    #[test]
    fn codex_rows_follow_the_models_codex_knows() {
        let options = |s: &Settings, id: &str| {
            let backend = MockBackend::new();
            let rows = codex(&Context { settings: s, backend: &backend, theme_id: "mocha", platform: Platform::Windows }).rows;
            let Control::Select { options, value, set } = rows.into_iter().find(|r| r.id == id).unwrap().control else { panic!("kein Dropdown") };
            (options.into_iter().map(|o| o.0).collect::<Vec<_>>(), value, set)
        };
        let mut s = Settings::default();
        assert_eq!(options(&s, "codexModel").0, ["", "gpt-a", "gpt-b"]);
        assert_eq!(options(&s, "codexEffort").0.len(), 7, "ohne Modell alle Stufen und Standard");
        (options(&s, "codexModel").2)(&mut s, "gpt-a".into());
        (options(&s, "codexEffort").2)(&mut s, "ultra".into());
        assert_eq!((s.codex_model(), s.codex_effort()), ("gpt-a".to_string(), "ultra".to_string()));
        assert_eq!(options(&s, "codexEffort").0, ["", "low", "high", "ultra"], "nur Stufen des Modells, der gespeicherte Wert bleibt sichtbar");
    }

    #[test]
    fn choosing_a_feature_model_switches_the_feature_on() {
        let blocks = built();
        let row = row(&blocks, "feature.sessionTitle.model");
        let Control::Select { set, .. } = &row.control else { panic!("kein Dropdown") };
        let mut s = Settings::default();
        set(&mut s, "ollama|qwen3:8b".to_string());
        assert!(s.bool_or("local.feature.sessionTitle.enabled", false));
        set(&mut s, String::new());
        assert!(s.bool_or("local.feature.sessionTitle.enabled", false));
    }

    #[test]
    fn auto_show_maps_two_switches_to_one_choice() {
        let mut s = Settings::default();
        s.set_auto_waiting(true);
        s.set_auto_running(true);
        let row = auto_show_row(&s);
        let Control::Select { value, set, .. } = &row.control else { panic!("kein Dropdown") };
        assert_eq!(value, "both");
        set(&mut s, "running".to_string());
        assert!(!s.auto_waiting() && s.auto_running());
    }
}
