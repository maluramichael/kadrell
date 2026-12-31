//! Startkommando einer Codex-Session: `codex` mit Modus, Modell und Effort der Session (sonst der Einstellungen) und den
//! Hooks, die den Status melden. Suche, Umgebung und der Hinweis ohne `codex` kommen von [`super::pi`].

use kadrell_claude::cli::LaunchSpec;
use kadrell_claude::codex::{CodexFlags, config_dir, launch_args};
use kadrell_claude::paths;
use kadrell_core::{Session, Settings};

use super::pi::{AgentStart, has_cmd_metachar, runs_in_cmd, tile_env_of, with_binary_path};

/// Modell und Effort der Session gehen den Einstellungen vor.
pub fn flags(session: &Session, s: &Settings) -> CodexFlags {
    CodexFlags {
        mode: s.codex_mode(),
        model: session.claude_model.clone().unwrap_or_else(|| s.codex_model()),
        effort: session.claude_effort.clone().unwrap_or_else(|| s.codex_effort()),
    }
}

/// Programm und Argumente davor. npm legt unter Windows nur `codex.cmd` ab, und `cmd.exe` deutet Sonderzeichen im Prompt
/// um: dann startet Kadrell wie der Wrapper selbst `node codex.js`. Andere Wrapper (pnpm, Volta) laufen unverändert.
pub(crate) fn program(binary: &str, is_file: &dyn Fn(&str) -> bool) -> (String, Vec<String>) {
    if runs_in_cmd(binary) {
        let dir = paths::parent(binary);
        let script = paths::join(&dir, "node_modules/@openai/codex/bin/codex.js");
        if is_file(&script) {
            let node = paths::join(&dir, "node.exe");
            return (if is_file(&node) { node } else { "node".into() }, vec![script]);
        }
    }
    (binary.to_string(), Vec::new())
}

pub fn launch(start: &AgentStart, settings: &Settings, binary: &str, is_file: &dyn Fn(&str) -> bool) -> std::io::Result<LaunchSpec> {
    let (program, mut args) = program(binary, is_file);
    let prompt = start.prompt.filter(|p| !(runs_in_cmd(&program) && has_cmd_metachar(p)));
    let mut env = tile_env_of(start);
    if let Some(home) = &start.session.codex_home {
        if cfg!(windows) {
            env.retain(|key, _| !key.eq_ignore_ascii_case("CODEX_HOME"));
        }
        env.insert("CODEX_HOME".into(), home.clone());
    }
    let codex_home = env.iter().find(|(key, _)| *key == "CODEX_HOME" || (cfg!(windows) && key.eq_ignore_ascii_case("CODEX_HOME"))).map(|(_, value)| value);
    let codex_home = std::path::Path::new(&start.session.cwd).join(config_dir(codex_home, start.home));
    args.extend(launch_args(start.session.codex_thread(), &flags(start.session, settings), prompt, &codex_home)?);
    with_binary_path(&mut env, binary);
    if cfg!(windows) {
        // Die Hook-Zeile ruft `kadrell` ohne Pfad auf, siehe `codex::HOOK_COMMAND`.
        with_binary_path(&mut env, &paths::fwd(start.exe));
    }
    Ok(LaunchSpec { program, args, cwd: start.session.cwd.clone(), env })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn start<'a>(s: &'a Session, env: &'a BTreeMap<String, String>, prompt: Option<&'a str>) -> AgentStart<'a> {
        AgentStart { session: s, env, home: "/h", socket: "/s/k.sock", exe: "/x/kadrell", base_url: None, prompt }
    }

    #[test]
    fn session_flags_beat_settings_and_the_thread_resumes() {
        let mut settings = Settings::default();
        settings.set_codex_model("gpt-a");
        settings.set_codex_effort("low");
        let mut s = Session::new("codex-1", "/p", 1.0, "codex-1", "");
        s.claude_effort = Some("max".into());
        assert_eq!(flags(&s, &settings), CodexFlags { mode: String::new(), model: "gpt-a".into(), effort: "max".into() });
        let env = BTreeMap::new();
        let account = std::env::temp_dir().join(format!("kadrell-codex-launch-{}", std::process::id()));
        s.codex_home = Some(account.to_string_lossy().into_owned());
        let new = launch(&start(&s, &env, Some("Idee")), &settings, "/n/codex", &|_| false).unwrap();
        assert_eq!((new.args[0].as_str(), new.args.last().map(String::as_str)), ("--no-daemon", Some("Idee")));
        assert_eq!(new.env["KADRELL_SESSION_KEY"], "codex-1");
        let profile = new.args.windows(2).find(|a| a[0] == "--profile").expect("Codex profile")[1].as_str();
        let profile_path = account.join(format!("{profile}.config.toml"));
        assert_eq!(std::fs::read_to_string(&profile_path).unwrap(), "model_reasoning_effort = \"max\"\n");
        assert!(!new.args.iter().any(|a| a.starts_with("model_reasoning_effort=")));
        std::fs::write(&profile_path, "model_reasoning_effort = \"low\"\nmodel = \"gpt-b\"\n\n[tui]\nscreen_reader_detection_done = true\n").unwrap();
        s.session_id = "t-1".into();
        let resumed = launch(&start(&s, &env, None), &settings, "/n/codex", &|_| false).unwrap();
        assert_eq!(resumed.args[..2], ["resume", "t-1"]);
        assert!(resumed.args.windows(2).any(|a| a == ["--profile", profile]));
        assert_eq!(std::fs::read_to_string(profile_path).unwrap(), "model_reasoning_effort = \"max\"\n\n[tui]\nscreen_reader_detection_done = true\n");
        std::fs::remove_dir_all(account).unwrap();
    }

    #[test]
    #[cfg(windows)]
    fn npm_wrapper_is_bypassed_so_any_prompt_survives() {
        let s = Session::new("codex-1", "/p", 1.0, "codex-1", "");
        let env = BTreeMap::from([("Path".to_string(), "C:/w".to_string())]);
        let run = |is_file: &dyn Fn(&str) -> bool| launch(&start(&s, &env, Some("A & \"B\"")), &Settings::default(), "C:/n/codex.cmd", is_file).unwrap();
        let direct = run(&|_| true);
        assert_eq!(direct.program, "C:/n/node.exe");
        assert_eq!(direct.args[0], "C:/n/node_modules/@openai/codex/bin/codex.js");
        assert_eq!(direct.args.last().map(String::as_str), Some("A & \"B\""));
        assert_eq!(direct.env["Path"], "/x;C:/n;C:/w", "kadrell und codex vorn im PATH");
        let wrapped = run(&|_| false);
        assert_eq!(wrapped.program, "C:/n/codex.cmd");
        assert!(!wrapped.args.iter().any(|a| a.contains('&')), "cmd.exe bekommt den Prompt nicht");
    }
}
