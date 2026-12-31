//! Startkommando einer Codex-Session: `codex` mit Modus, Modell und Effort der Session (sonst der Einstellungen) und den
//! Hooks, die den Status melden. Suche, Umgebung und der Hinweis ohne `codex` kommen von [`super::pi`].

use kadrell_claude::cli::LaunchSpec;
use kadrell_claude::codex::{CodexFlags, launch_args};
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

pub fn launch(start: &AgentStart, settings: &Settings, binary: &str, is_file: &dyn Fn(&str) -> bool) -> LaunchSpec {
    let (program, mut args) = program(binary, is_file);
    let prompt = start.prompt.filter(|p| !(runs_in_cmd(&program) && has_cmd_metachar(p)));
    args.extend(launch_args(start.session.codex_thread(), &flags(start.session, settings), prompt));
    let mut env = tile_env_of(start);
    if let Some(home) = &start.session.codex_home {
        env.insert("CODEX_HOME".into(), home.clone());
    }
    with_binary_path(&mut env, binary);
    if cfg!(windows) {
        // Die Hook-Zeile ruft `kadrell` ohne Pfad auf, siehe `codex::HOOK_COMMAND`.
        with_binary_path(&mut env, &paths::fwd(start.exe));
    }
    LaunchSpec { program, args, cwd: start.session.cwd.clone(), env }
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
        let new = launch(&start(&s, &env, Some("Idee")), &settings, "/n/codex", &|_| false);
        assert_eq!((new.args[0].as_str(), new.args.last().map(String::as_str)), ("--no-daemon", Some("Idee")));
        assert_eq!(new.env["KADRELL_SESSION_KEY"], "codex-1");
        s.session_id = "t-1".into();
        let resumed = launch(&start(&s, &env, None), &settings, "/n/codex", &|_| false);
        assert_eq!(resumed.args[..2], ["resume", "t-1"]);
    }

    #[test]
    #[cfg(windows)]
    fn npm_wrapper_is_bypassed_so_any_prompt_survives() {
        let s = Session::new("codex-1", "/p", 1.0, "codex-1", "");
        let env = BTreeMap::from([("Path".to_string(), "C:/w".to_string())]);
        let run = |is_file: &dyn Fn(&str) -> bool| launch(&start(&s, &env, Some("A & \"B\"")), &Settings::default(), "C:/n/codex.cmd", is_file);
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
