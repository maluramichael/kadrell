//! Windows: install a newer version over the running one. Download and checksum come first, so a failure there leaves the
//! installation untouched. Windows locks a running exe against writing but not against renaming: the old one moves aside,
//! the installer (Inno Setup, `rust/installer/kadrell.iss`) writes the new one next to the running sessions, and only
//! "Neu starten" runs it. If the installer fails, the old exe moves back.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use kadrell_accounts::{HttpClient, HttpRequest, Method};
use kadrell_i18n::trd;
use sha2::{Digest, Sha256};

use super::update::UpdateManifest;

/// Only a copy made by the installer is updated in place. A `cargo build` or a copied exe keeps the download link.
pub fn is_installed(exe: &Path) -> bool {
    cfg!(windows) && exe.parent().is_some_and(|dir| dir.join("unins000.exe").is_file())
}

/// Downloads the installer of `m` into `work`, checks it and lets `run(installer, app_folder)` install it over `exe`.
/// The error is the text for the user.
pub fn install(client: &dyn HttpClient, m: &UpdateManifest, exe: &Path, work: &Path, run: impl FnOnce(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    let installer = download(client, m, work)?;
    let result = swap(&installer, exe, run).map_err(|e| trd!("Installation fehlgeschlagen: %@", e));
    let _ = fs::remove_file(&installer);
    let _ = fs::remove_dir(work);
    result
}

fn download(client: &dyn HttpClient, m: &UpdateManifest, work: &Path) -> Result<PathBuf, String> {
    let failed = |e: String| trd!("Download fehlgeschlagen: %@", e);
    let request = HttpRequest { method: Method::Get, url: m.url.clone(), headers: Vec::new(), body: None, timeout: Duration::from_secs(600) };
    let response = client.send(&request).map_err(|e| failed(e.to_string()))?;
    if response.status != 200 {
        return Err(failed(format!("HTTP {}", response.status)));
    }
    // A manifest without a checksum never matches: nothing unchecked is run.
    let sha256: String = Sha256::digest(&response.body).iter().map(|b| format!("{b:02x}")).collect();
    if !sha256.eq_ignore_ascii_case(m.sha256.trim()) {
        return Err(trd!("Die Prüfsumme stimmt nicht, nichts wurde verändert."));
    }
    let installer = work.join("kadrell-update.exe");
    fs::create_dir_all(work).and_then(|()| fs::write(&installer, &response.body)).map_err(|e| failed(e.to_string()))?;
    Ok(installer)
}

fn swap(installer: &Path, exe: &Path, run: impl FnOnce(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    let dir = exe.parent().ok_or_else(|| exe.display().to_string())?;
    remove_old(exe);
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default();
    let old = PathBuf::from(format!("{}.old-{stamp}", exe.display()));
    fs::rename(exe, &old).map_err(|e| e.to_string())?;
    let result = run(installer, dir).and_then(|()| if exe.is_file() { Ok(()) } else { Err(format!("{} ?", exe.display())) });
    if result.is_err() {
        // A half written exe goes first, then the old one takes its place again.
        let _ = fs::remove_file(exe);
        if let Err(e) = fs::rename(&old, exe) {
            eprintln!("kadrell: {} -> {}: {e}", old.display(), exe.display());
        }
    }
    result
}

/// Removes what earlier updates left behind. A file that still runs stays until the next time.
fn remove_old(exe: &Path) {
    let (Some(dir), Some(name)) = (exe.parent(), exe.file_name()) else { return };
    let prefix = format!("{}.old-", name.to_string_lossy());
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Runs the installer without any window. `/NOCLOSEAPPLICATIONS`: never end Kadrell and with it the sessions.
pub fn run_installer(installer: &Path, dir: &Path) -> Result<(), String> {
    let status = Command::new(installer)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/NOCLOSEAPPLICATIONS"])
        .arg(format!("/DIR={}", dir.display()))
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(status.to_string()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kadrell_accounts::{HttpError, HttpResponse};

    struct Fake(Result<HttpResponse, HttpError>);

    impl HttpClient for Fake {
        fn send(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            self.0.clone()
        }
    }

    fn served(body: &str) -> Fake {
        Fake(Ok(HttpResponse { status: 200, headers: Vec::new(), body: body.as_bytes().to_vec() }))
    }

    /// Matches no body of these tests.
    const WRONG: &str = "41B0E5DEB0262F2FE5DAD8BF4A5A4A5C5A3E6E5A4A5D7A1D6D1E5A4C2F1B3A90";

    fn manifest(sha256: &str) -> UpdateManifest {
        UpdateManifest { version: "9.0.0".into(), url: "https://example.invalid/setup.exe".into(), sha256: sha256.into(), notes: Vec::new() }
    }

    fn sum_of(text: &str) -> String {
        Sha256::digest(text).iter().map(|b| format!("{b:02X}")).collect()
    }

    /// A folder with an "installed" exe, removed when the test ends.
    struct App(PathBuf);

    impl App {
        fn new(name: &str) -> App {
            let dir = std::env::temp_dir().join(format!("kadrell install {name} {}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("kadrell.exe"), "old").unwrap();
            fs::write(dir.join("kadrell.exe.old-1"), "older").unwrap();
            App(dir)
        }

        fn exe(&self) -> PathBuf {
            self.0.join("kadrell.exe")
        }

        fn install(&self, client: &Fake, sha256: &str, run: impl FnOnce(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
            install(client, &manifest(sha256), &self.exe(), &self.0.join("work"), run)
        }

        fn olds(&self) -> usize {
            fs::read_dir(&self.0).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().contains(".old-")).count()
        }
    }

    impl Drop for App {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_checked_installer_runs_with_the_exe_moved_aside() {
        let app = App::new("ok");
        let (exe, dir) = (app.exe(), app.0.clone());
        let result = app.install(&served("new installer"), &sum_of("new installer"), |installer, folder| {
            assert_eq!(fs::read_to_string(installer).unwrap(), "new installer");
            assert_eq!(folder, dir);
            assert!(!exe.exists(), "the running exe is out of the way");
            fs::write(&exe, "new").map_err(|e| e.to_string())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(fs::read_to_string(app.exe()).unwrap(), "new");
        assert_eq!(app.olds(), 1, "the version before stays, older ones go");
        assert!(!app.0.join("work").exists());
    }

    #[test]
    fn a_wrong_or_missing_checksum_and_no_network_touch_nothing() {
        let app = App::new("refused");
        let never = |_: &Path, _: &Path| -> Result<(), String> { panic!("the installer must not run") };
        for sha256 in [WRONG, ""] {
            assert!(app.install(&served("new installer"), sha256, never).unwrap_err().contains("Prüfsumme"));
        }
        assert!(app.install(&Fake(Err(HttpError("offline".into()))), WRONG, never).unwrap_err().contains("offline"));
        let missing = Fake(Ok(HttpResponse { status: 404, ..HttpResponse::default() }));
        assert!(app.install(&missing, WRONG, never).unwrap_err().contains("404"));
        assert_eq!(fs::read_to_string(app.exe()).unwrap(), "old");
        assert_eq!(app.olds(), 1);
    }

    #[test]
    fn a_failing_installer_puts_the_old_exe_back() {
        let app = App::new("failed");
        let exe = app.exe();
        let half = app.install(&served("x"), &sum_of("x"), |_, _| {
            fs::write(&exe, "half").unwrap();
            Err("exit code 5".into())
        });
        assert!(half.unwrap_err().contains("exit code 5"));
        assert_eq!(fs::read_to_string(app.exe()).unwrap(), "old");
        assert!(app.install(&served("x"), &sum_of("x"), |_, _| Ok(())).is_err(), "no new exe is a failure");
        assert_eq!(fs::read_to_string(app.exe()).unwrap(), "old");
    }

    #[test]
    fn only_a_copy_with_an_uninstaller_counts_as_installed() {
        let app = App::new("installed");
        assert!(!is_installed(&app.exe()));
        fs::write(app.0.join("unins000.exe"), "").unwrap();
        assert_eq!(is_installed(&app.exe()), cfg!(windows));
    }
}
