//! Codex CLI (`codex`, OpenAI) als weiterer Agent neben Claude Code und Pi. Geprüft gegen codex-cli 0.177.4.
//!
//! Anders als bei Claude und Pi lässt sich die Id der Konversation nicht vorgeben: Codex vergibt sie selbst und nennt
//! sie den Hooks (`session_id`). Bis zur ersten Meldung steht in `Session.session_id` deshalb noch der Schlüssel der
//! Kachel, danach startet sie mit `codex resume <id>`.
//!
//! Die Hooks gelten per `-c` nur für den gestarteten Prozess. Codex fragt
//! einmal, ob es ihnen vertrauen soll, und merkt sich die Antwort am Wortlaut der Hook-Zeile: [`HOOK_COMMAND`] muss
//! deshalb überall gleich lauten (kein Pfad, keine Version).

use crate::hook::{self, HookReport};
use crate::paths;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::Path;

/// Startmodus in den Einstellungen, `""` = Standard aus der Codex-Konfiguration.
pub const MODES: [&str; 5] = ["", "read-only", "workspace-write", "approve-for-me", "bypass"];

/// Effort-Stufen, wenn Codex für das Modell keine eigenen nennt.
pub const EFFORTS: [&str; 6] = ["low", "medium", "high", "xhigh", "max", "ultra"];

/// Codex führt Hooks in der Shell der Session aus. Unter Windows ist das PowerShell oder cmd, die Variablen verschieden
/// schreiben: dort steht der Ordner von `kadrell.exe` vorn im PATH der Kachel.
pub const HOOK_COMMAND: &str = if cfg!(windows) { "kadrell hook codex" } else { r#""$KADRELL" hook codex"# };

/// Ereignis und Zeitgrenze in Sekunden (`Interrupt` deckelt Codex bei 3). `PostToolUse` holt die Kachel nach einer
/// erteilten Freigabe von „wartet“ zurück auf „arbeitet“, ein eigenes Ereignis dafür kennt Codex nicht.
const EVENTS: [(&str, u32); 6] = [("SessionStart", 5), ("UserPromptSubmit", 5), ("PermissionRequest", 5), ("PostToolUse", 5), ("Stop", 5), ("Interrupt", 3)];

/// Modus, Modell und Effort einer Codex-Session, leer = Standard von Codex.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodexFlags {
    pub mode: String,
    pub model: String,
    pub effort: String,
}

/// Argumente für `codex`. `thread` ist die Id einer bekannten Konversation; der Prompt gilt nur für eine neue.
///
/// `--no-daemon`: mit dem gemeinsamen Hintergrundserver liefen die Hooks in dessen Prozess, ohne die Umgebung der Kachel.
pub fn launch_args(thread: Option<&str>, flags: &CodexFlags, prompt: Option<&str>, codex_home: &Path) -> io::Result<Vec<String>> {
    let mut args: Vec<String> = thread.map(|t| vec!["resume".into(), t.into()]).unwrap_or_default();
    args.push("--no-daemon".into());
    args.extend(mode_args(&flags.mode).iter().map(|a| a.to_string()));
    if !flags.model.is_empty() {
        args.extend(["--model".into(), flags.model.clone()]);
    }
    if !flags.effort.is_empty() {
        args.extend(["--profile".into(), effort_profile(codex_home, &flags.effort)?]);
    }
    for (event, timeout) in EVENTS {
        // TOML-Literale in einfachen Anführungszeichen: unter Windows nichts, was eine Kommandozeile umdeuten könnte.
        args.extend(["-c".into(), format!("hooks.{event}=[{{hooks=[{{type='command',command='{HOOK_COMMAND}',timeout={timeout}}}]}}]")]);
    }
    if let Some(p) = prompt.filter(|p| !p.is_empty() && thread.is_none()) {
        args.extend(["--".into(), p.into()]);
    }
    Ok(args)
}

/// Codex loads the profile over its base config and persists TUI settings in it. Keep those settings, but
/// restore Kadrell's effort and discard a model override saved by another tile using the same profile.
fn effort_profile(home: &Path, effort: &str) -> io::Result<String> {
    let mut hash = DefaultHasher::new();
    effort.hash(&mut hash);
    let name = format!("kadrell-effort-{:016x}", hash.finish());
    let path = home.join(format!("{name}.config.toml"));
    let mut profile = match fs::read_to_string(&path) {
        Ok(existing) => existing.parse::<toml_edit::DocumentMut>().map_err(io::Error::other)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => toml_edit::DocumentMut::new(),
        Err(e) => return Err(e),
    };
    let saved_model = profile.remove("model");
    if saved_model.is_none() && profile.get("model_reasoning_effort").and_then(toml_edit::Item::as_str) == Some(effort) {
        return Ok(name);
    }
    profile["model_reasoning_effort"] = toml_edit::value(effort);
    fs::create_dir_all(home)?;
    let tmp = home.join(format!("{name}-{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&tmp, profile.to_string()).and_then(|()| fs::rename(&tmp, &path)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    Ok(name)
}

fn mode_args(mode: &str) -> &'static [&'static str] {
    match mode {
        "read-only" => &["--sandbox", "read-only"],
        "workspace-write" => &["--sandbox", "workspace-write", "--ask-for-approval", "on-request"],
        "approve-for-me" => &["--approve-for-me"],
        "bypass" => &["--dangerously-bypass-approvals-and-sandbox"],
        _ => &[],
    }
}

/// Hook-JSON von Codex als Argumente für `kadrell status`. Die Form ist die von Claude Code, der Titel kommt aus Codex.
pub fn status_argv(json: &[u8], env: &HashMap<String, String>, home: &str) -> Option<Vec<String>> {
    let mut report = hook::report_from_json(json, env, home).or_else(|| own_event(json))?;
    let dir = config_dir(env.get("CODEX_HOME"), home);
    report.title = report.session_id.as_deref().filter(|_| report.state == "idle").and_then(|id| title(&dir, id));
    Some(report.to_argv())
}

/// Ereignisse, die es bei Claude Code nicht gibt oder die Kadrell dort nicht anmeldet.
fn own_event(json: &[u8]) -> Option<HookReport> {
    let obj: Value = serde_json::from_slice(json).ok()?;
    if obj.get("agent_id").is_some() {
        return None;
    }
    let state = match obj.get("hook_event_name")?.as_str()? {
        "PostToolUse" => "working",
        "Interrupt" => "idle",
        _ => return None,
    };
    Some(HookReport { state: state.into(), session_id: obj.get("session_id").and_then(Value::as_str).map(String::from), ..HookReport::default() })
}

/// Datenordner von Codex: `CODEX_HOME`, sonst `~/.codex`.
pub fn config_dir(codex_home: Option<&String>, home: &str) -> String {
    codex_home.filter(|d| !d.is_empty()).cloned().unwrap_or_else(|| paths::join(home, ".codex"))
}

/// Titel, den Codex der Konversation gegeben hat: der letzte Eintrag mit dieser Id in `session_index.jsonl`.
fn title(config_dir: &str, thread: &str) -> Option<String> {
    let text = std::fs::read_to_string(paths::join(config_dir, "session_index.jsonl")).ok()?;
    let entry = text.lines().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|e| e["id"] == thread)?;
    entry["thread_name"].as_str().filter(|t| !t.is_empty()).map(String::from)
}

/// Ein Modell aus der Liste, die Codex von OpenAI bekommt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodexModel {
    pub id: String,
    pub name: String,
    pub efforts: Vec<String>,
}

/// Wählbare Modelle aus `models_cache.json`, die Codex selbst aktuell hält. Leer, solange Codex nie gelaufen ist.
pub fn models(config_dir: &str) -> Vec<CodexModel> {
    let Ok(text) = std::fs::read_to_string(paths::join(config_dir, "models_cache.json")) else { return Vec::new() };
    let json: Value = serde_json::from_str(&text).unwrap_or_default();
    json["models"].as_array().into_iter().flatten().filter(|m| m["visibility"] == "list").filter_map(model_of).collect()
}

fn model_of(m: &Value) -> Option<CodexModel> {
    let id = m["slug"].as_str().filter(|s| !s.is_empty())?.to_string();
    let name = m["display_name"].as_str().unwrap_or(&id).to_string();
    let efforts = m["supported_reasoning_levels"].as_array().into_iter().flatten().filter_map(|l| l["effort"].as_str().map(String::from)).collect();
    Some(CodexModel { id, name, efforts })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::testdir::TempDir;

    fn argv(json: &str, home: &str) -> Option<Vec<String>> {
        status_argv(json.as_bytes(), &HashMap::new(), home)
    }

    #[test]
    fn new_session_carries_flags_hooks_and_prompt() {
        let flags = CodexFlags { mode: "workspace-write".into(), model: "gpt-x".into(), effort: "high".into() };
        let home = TempDir::new("codex-args");
        let args = launch_args(None, &flags, Some("--hilf mir"), &home.0).unwrap();
        assert_eq!(args[..8], ["--no-daemon", "--sandbox", "workspace-write", "--ask-for-approval", "on-request", "--model", "gpt-x", "--profile"]);
        assert_eq!(fs::read_to_string(home.0.join(format!("{}.config.toml", args[8]))).unwrap(), "model_reasoning_effort = \"high\"\n");
        assert_eq!(args[args.len() - 2..], ["--", "--hilf mir"], "der Prompt wird nie als Option gelesen");
        for (event, _) in EVENTS {
            assert!(args.iter().any(|a| a.starts_with(&format!("hooks.{event}=")) && a.contains("hook codex")), "{event}");
        }
    }

    #[test]
    fn resume_comes_first_and_drops_the_prompt() {
        let home = TempDir::new("codex-resume");
        let args = launch_args(Some("t-1"), &CodexFlags::default(), Some("Idee"), &home.0).unwrap();
        assert_eq!(args[..3], ["resume", "t-1", "--no-daemon"]);
        assert!(!args.iter().any(|a| a == "Idee" || a == "--" || a == "--model" || a.contains("reasoning_effort")));
        assert_eq!(fs::read_dir(&home.0).unwrap().count(), 0);
    }

    #[test]
    fn every_mode_but_the_default_has_arguments() {
        assert!(mode_args("").is_empty() && mode_args("unbekannt").is_empty());
        assert!(MODES[1..].iter().all(|m| !mode_args(m).is_empty()));
    }

    #[test]
    fn events_map_to_status() {
        let run = |json| argv(json, "/nonexistent");
        assert_eq!(run(r#"{"hook_event_name":"SessionStart","session_id":"t1","source":"startup"}"#).unwrap(), ["status", "idle", "--session-id", "t1"]);
        assert_eq!(run(r#"{"hook_event_name":"UserPromptSubmit","session_id":"t1","prompt":"Fix"}"#).unwrap(), ["status", "working", "--first-prompt", "Fix", "--session-id", "t1"]);
        assert_eq!(run(r#"{"hook_event_name":"PermissionRequest","session_id":"t1","tool_name":"Bash"}"#).unwrap(), ["status", "waiting", "--waiting-for", "Bash", "--session-id", "t1"]);
        assert_eq!(run(r#"{"hook_event_name":"PostToolUse","session_id":"t1"}"#).unwrap(), ["status", "working", "--session-id", "t1"]);
        assert_eq!(run(r#"{"hook_event_name":"Interrupt","session_id":"t1"}"#).unwrap(), ["status", "idle", "--session-id", "t1"]);
        assert_eq!(run(r#"{"hook_event_name":"PostToolUse","session_id":"t1","agent_id":"sub"}"#), None);
        assert_eq!(run(r#"{"hook_event_name":"PreToolUse","session_id":"t1"}"#), None);
        assert_eq!(run("kein json"), None);
    }

    #[test]
    fn title_is_the_last_index_entry() {
        let home = TempDir::new("codex");
        home.write(".codex/session_index.jsonl", "{\"id\":\"t1\",\"thread_name\":\"Alt\"}\nkaputt\n{\"id\":\"t2\",\"thread_name\":\"Fremd\"}\n{\"id\":\"t1\",\"thread_name\":\"Neu\"}\n");
        assert_eq!(argv(r#"{"hook_event_name":"Stop","session_id":"t1"}"#, &home.path()).unwrap(), ["status", "idle", "--title", "Neu", "--session-id", "t1"]);
        assert_eq!(argv(r#"{"hook_event_name":"Stop","session_id":"t3"}"#, &home.path()).unwrap(), ["status", "idle", "--session-id", "t3"]);
    }

    #[test]
    fn models_come_from_the_codex_cache() {
        let dir = TempDir::new("codexmodels");
        assert!(models(&dir.path()).is_empty());
        dir.write("models_cache.json", r#"{"models":[{"slug":"a","display_name":"A","visibility":"list","supported_reasoning_levels":[{"effort":"low"},{"effort":"ultra"}]},{"slug":"b","visibility":"hide"}]}"#);
        assert_eq!(models(&dir.path()), [CodexModel { id: "a".into(), name: "A".into(), efforts: vec!["low".into(), "ultra".into()] }]);
    }
}
