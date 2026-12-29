//! Echter Prozess: SIGTERM und SIGINT beenden die App wie Quit. Sie startet mit `--profile tmp`, eigenem `HOME` und
//! eigenem `TMPDIR` (nie das Profil des Nutzers), bekommt eine Session mit einem Fake-`claude` und muss danach
//! sauber enden: Exit-Code 0, Wegwerfprofil samt Socket weg, Kindprozess beendet. Beendet wird nur der eigene Prozess.
#![cfg(target_os = "macos")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const APP_ID: &str = "de.malura.kadrell";

/// Eigener Arbeitsordner je Test; beim Verwerfen werden die gestarteten Prozesse (nur diese pids) und der Ordner entfernt.
struct Sandbox {
    root: PathBuf,
    app: Option<Child>,
}

impl Sandbox {
    /// `ask_quit` an: Standard der App, SIGTERM/SIGINT fragen bei laufendem Claude erst nach. Aus: Settings `ask.quit`: false.
    fn new(tag: &str, ask_quit: bool) -> Sandbox {
        // Kurzer Pfad: ein Unix-Socket darf auf dem Mac höchstens 104 Bytes lang sein, `$TMPDIR` allein frisst die Hälfte.
        let root = PathBuf::from("/tmp").join(format!("kadrell-sig-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let settings_dir = home.join("Library/Application Support").join(APP_ID);
        std::fs::create_dir_all(&settings_dir).unwrap();
        std::fs::create_dir_all(root.join("tmp")).unwrap();
        std::fs::create_dir_all(root.join("work")).unwrap();
        let fake = root.join("fake-claude");
        // Only the call for the session stays alive and writes its pid. The app also runs `--version` and `agents --json` in
        // the background; the real claude exits there at once. If the fake slept there too, it would leave an orphan behind
        // and, depending on the order, `claude.pid` would name that process instead of the session's.
        let script = format!("#!/bin/sh\n[ \"$1\" = \"--session-id\" ] || {{ echo fake; exit 0; }}\necho $$ > '{}'\nexec sleep 600\n", root.join("claude.pid").display());
        std::fs::write(&fake, script).unwrap();
        run(&["/bin/chmod", "755", fake.to_str().unwrap()]);
        let settings = format!("{{\"claudeBinary\":{:?},\"ask.quit\":{ask_quit}}}", fake.to_str().unwrap());
        std::fs::write(settings_dir.join("settings.json"), settings).unwrap();
        Sandbox { root, app: None }
    }

    fn start_app(&mut self) -> u32 {
        // `exec` keeps the pid; 256 is what macOS gives an app started from the Dock, a terminal may allow more.
        let child = Command::new("/bin/sh")
            .args(["-c", "ulimit -Sn 256; exec \"$0\" --profile tmp", env!("CARGO_BIN_EXE_kadrell")])
            .env("HOME", self.root.join("home"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("KADRELL_BACKGROUND", "1") // never takes the focus from the person at the Mac
            .env_remove("KADRELL_SOCKET")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("kadrell startet");
        let pid = child.id();
        self.app = Some(child);
        pid
    }

    fn profile_dir(&self, pid: u32) -> PathBuf {
        self.root.join("tmp").join(format!("kadrell-rust-tmp-{pid}"))
    }

    fn socket(&self, pid: u32) -> PathBuf {
        self.profile_dir(pid).join("kadrell.sock")
    }

    /// `kadrell <args>` gegen den Steuerkanal dieser Instanz.
    fn cli(&self, pid: u32, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_kadrell"))
            .args(args)
            .env("HOME", self.root.join("home"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("KADRELL_SOCKET", self.socket(pid))
            .output()
            .expect("kadrell-Befehl startet")
    }

    /// Replaces the fake `claude` after the app has checked it.
    fn write_fake(&self, script: &str) {
        std::fs::write(self.root.join("fake-claude"), script).unwrap();
    }

    fn fake_claude_pid(&self) -> Option<u32> {
        std::fs::read_to_string(self.root.join("claude.pid")).ok()?.trim().parse().ok()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if let Some(pid) = self.fake_claude_pid().filter(|p| alive(*p)) {
            run(&["/bin/kill", "-KILL", &pid.to_string()]);
        }
        if let Some(app) = self.app.as_mut() {
            let _ = app.kill();
            let _ = app.wait();
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn run(argv: &[&str]) {
    let status = Command::new(argv[0]).args(&argv[1..]).status().expect("Befehl startet");
    assert!(status.success(), "{argv:?} schlug fehl");
}

/// `kill -0`: lebt der Prozess (auch als Zombie, den aber niemand hier zurücklässt)?
fn alive(pid: u32) -> bool {
    Command::new("/bin/kill").args(["-0", &pid.to_string()]).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

fn wait_until(what: &str, limit: Duration, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < limit, "Zeit abgelaufen: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn exists(p: &Path) -> bool {
    p.exists()
}

/// Zwei Debug-Instanzen gleichzeitig starten unter Last unzuverlässig (Kindprozess blieb stehen): die Tests laufen nacheinander.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn quits_cleanly_on(signal: &str, child_must_die: bool) {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut sb = Sandbox::new(signal, false);
    let pid = sb.start_app();
    wait_until("Steuerkanal der App", Duration::from_secs(30), || exists(&sb.socket(pid)));
    let work = sb.root.join("work");
    let out = sb.cli(pid, &["new", "-d", "-c", work.to_str().unwrap()]);
    assert!(out.status.success(), "new: {}", String::from_utf8_lossy(&out.stderr));
    wait_until("Fake-claude läuft", Duration::from_secs(20), || sb.fake_claude_pid().is_some_and(alive));
    let claude = sb.fake_claude_pid().unwrap();

    run(&["/bin/kill", signal, &pid.to_string()]);

    let app = sb.app.as_mut().unwrap();
    let mut status = None;
    wait_until("App beendet sich", Duration::from_secs(15), || {
        status = app.try_wait().unwrap();
        status.is_some()
    });
    assert_eq!(status.unwrap().code(), Some(0), "sauber beendet, nicht durch das Signal getötet");
    assert!(!exists(&sb.profile_dir(pid)), "Wegwerfprofil bleibt liegen");
    if child_must_die {
        wait_until("Kindprozess endet", Duration::from_secs(10), || !alive(claude));
    }
}

/// Mit abgeschalteter Rückfrage (`ask.quit: false`) läuft SIGTERM sofort durch den vollen Abbau. Mit Rückfrage (Standard)
/// fragt die App bei laufendem Claude erst nach, wie Swift (`AppDelegate.swift`, Signalbehandlung): siehe unten.
#[test]
fn sigterm_quits_like_quit() {
    quits_cleanly_on("-TERM", false);
}

#[test]
fn sigint_quits_like_quit() {
    quits_cleanly_on("-INT", false);
}

/// SIGTERM läuft (mit abgeschalteter Rückfrage) durch denselben Abbau wie „Beenden“: SIGHUP an die Prozessgruppe des
/// Kindes, 5 s warten, dann SIGKILL. Früher flackerte der Test, weil der Fake-claude auch beim `--version`-Probeaufruf
/// blieb (siehe `Sandbox::new`).
#[test]
fn sigterm_ends_the_child_too() {
    quits_cleanly_on("-TERM", true);
}

/// Started with the macOS default of 256 open files, the tiles run with more. A `claude` that cannot be executed makes
/// `kadrell new` fail with the reason, and the tile shows it.
#[test]
fn raises_the_file_limit_and_reports_a_failed_start() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut sb = Sandbox::new("limit", false);
    let seen = sb.root.join("limit");
    sb.write_fake(&format!("#!/bin/sh\n[ \"$1\" = \"--session-id\" ] || {{ echo fake; exit 0; }}\nulimit -Sn > '{0}.part'; mv '{0}.part' '{0}'\nexec sleep 1\n", seen.display()));
    let pid = sb.start_app();
    wait_until("Steuerkanal der App", Duration::from_secs(30), || exists(&sb.socket(pid)));
    let work = sb.root.join("work");
    let new = ["new", "-d", "-c", work.to_str().unwrap()];
    let out = sb.cli(pid, &new);
    assert!(out.status.success(), "new: {}", String::from_utf8_lossy(&out.stderr));
    wait_until("Kachel meldet ihr Limit", Duration::from_secs(20), || exists(&seen));
    let limit: u64 = std::fs::read_to_string(&seen).unwrap().trim().parse().unwrap();
    assert!(limit > 256, "limit in the tile: {limit}");

    sb.write_fake("#!/nonexistent/interpreter\n");
    let out = sb.cli(pid, &new);
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{stdout}{stderr}");
    assert!(stderr.contains("fake-claude"), "names the program: {stderr}");
    let screen = sb.cli(pid, &["capture", "-t", stdout.trim()]);
    assert!(String::from_utf8_lossy(&screen.stdout).contains("fake-claude"), "the tile shows the reason");
}

/// Mit Rückfrage (Standard) und laufendem Claude beendet SIGTERM die App nicht, sondern fragt nach, genau wie Swift
/// (`AppDelegate.swift`): nach einigen Sekunden leben App und Fake-claude noch. Aufräumen übernimmt `Drop`.
#[test]
fn sigterm_asks_first_while_claude_runs() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut sb = Sandbox::new("ask", true);
    let pid = sb.start_app();
    wait_until("Steuerkanal der App", Duration::from_secs(30), || exists(&sb.socket(pid)));
    let work = sb.root.join("work");
    let out = sb.cli(pid, &["new", "-d", "-c", work.to_str().unwrap()]);
    assert!(out.status.success(), "new: {}", String::from_utf8_lossy(&out.stderr));
    wait_until("Fake-claude läuft", Duration::from_secs(20), || sb.fake_claude_pid().is_some_and(alive));
    let claude = sb.fake_claude_pid().unwrap();

    run(&["/bin/kill", "-TERM", &pid.to_string()]);
    std::thread::sleep(Duration::from_secs(3));

    let app = sb.app.as_mut().unwrap();
    assert!(app.try_wait().unwrap().is_none(), "App darf bei offener Rückfrage nicht enden");
    assert!(alive(claude), "Fake-claude muss weiterlaufen");
}
