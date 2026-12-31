# Kadrell

One code base for macOS and Windows: Rust, [GPUI](https://www.gpui.rs) for the interface, embedded terminals. On the left
a tree of groups and sessions, on the right the selected sessions as tiles. Every tile runs its agent (Claude Code, Codex
or Pi) or a shell as a child process in a PTY. No daemon: when Kadrell quits, the processes end, and the next start
resumes the shown sessions with their history.

## Build on macOS

Needs macOS 15 and the Rust toolchain from `rust-toolchain.toml` (rustup installs it on its own).

```bash
cd rust
cargo build -p kadrell -p kadrell-app --features gpui-pre-platform/runtime_shaders
tools/bundle-mac.sh                                            # target/bundle/Kadrell.app, ad-hoc signed
open -n target/bundle/Kadrell.app --args --profile tmp         # throwaway profile
```

`runtime_shaders` compiles the Metal shaders at start. Leave it out if Xcode's Metal toolchain is installed.

`KADRELL_BACKGROUND=1` keeps an instance out of the way: no Dock icon, no focus, no visible window, while sessions and
control channel work as usual. Every test or script that starts the app sets it
(`open -g -n --env KADRELL_BACKGROUND=1 target/bundle/Kadrell.app --args --profile tmp`); leave it out only to look at the
window, for example for a screenshot.

## After replacing a running app on macOS

macOS can deny local network access to programs in Kadrell sessions after its app bundle is replaced on disk. When
Kadrell shows a restart hint, quit and reopen it when your sessions are ready. To check for the bundle identity error:

```bash
log show --last 5m --info --predicate 'subsystem == "com.apple.networkextension"'
```

## Build on Windows

```powershell
cd rust
cargo build -p kadrell
target\debug\kadrell.exe --profile tmp
```

`tools/installer-windows.sh` builds the installer (Inno Setup 6), `tools/install-windows.sh` updates an existing installation.

## Updates on Windows

The app asks `https://kadrell.malura.de/download/latest-windows.json` (`version`, `url`, `sha256`, `notes`) at start and
once a day, if "Check for updates" is on. The Mac has its own `latest.json`, so both release on their own schedule. A
click on the pill downloads the installer, compares the checksum, moves the running `kadrell.exe` aside and runs the
installer silently. Sessions keep running, the new version starts with the next restart. A copy that was not installed by
the installer (`cargo build`) opens the download instead.

`tools/release-windows.sh` builds installer, checksum and manifest into `target/dist-windows/`, `--upload` also copies them
to the server (installer first, manifest last). `--upload` is guarded:

- it stops on uncommitted changes, on a HEAD that is not on `origin/master` and if the published manifest cannot be read;
- it does nothing if the published version is the same or newer, or if all changelog lines since it are Mac only
  (`Fix: Mac: …`);
- the notes are the changelog lines of all versions since the published one, without the Mac only lines.

The logic for versions and notes is in `tools/windows_release.py`, its test runs with
`uv run --no-project python -m unittest discover -s tools`. `KADRELL_DEV_MANIFEST=<url>` points the check at a local
manifest for testing.

## Crates

| Crate | Content |
| --- | --- |
| `kadrell` | binary: app, command line (`kadrell <command>`) and the helper process of the extensions (`ext-host`) |
| `kadrell-app` | interface (GPUI) and the wiring of all other crates |
| `kadrell-core` | model and storage: groups, sessions, settings, profiles, shortcuts |
| `kadrell-control` | control channel: commands, protocol, server and client (`docs/cli-contract.md`) |
| `kadrell-claude` | agents: start arguments, hooks, status, transcripts, history, folder index, git, ssh |
| `kadrell-accounts` | accounts, usage, statistics, keychain or Credential Manager |
| `kadrell-models` | local models (Ollama, llama.cpp) |
| `kadrell-ext` | Lua extensions: host process, protocol, manifest, catalog |
| `kadrell-term` | terminal tile |
| `kadrell-tray` | menu bar or tray icon, notifications, badge, sounds |
| `kadrell-i18n` | German and English texts (Fluent) |

## Data

| | macOS | Windows |
| --- | --- | --- |
| Default profile | `~/Library/Application Support/de.malura.kadrell` | `%APPDATA%\KadrellRust` |
| Throwaway profile | `$TMPDIR/kadrell-rust-tmp-<pid>` | `%TEMP%\kadrell-rust-tmp-<pid>` |

On the Mac this is the folder of the native app up to 1.90, with the same file formats and keychain entries. The first
start takes its settings from `UserDefaults` into `settings.json` (`kadrell-core/src/swift_import.rs`). The old settings
stay untouched.

`PLAN.md` is the log of the port from Swift.

## Local Codex accounts

Kadrell discovers extra Codex homes in the `accounts` folder of your usual `CODEX_HOME` (by default
`~/.codex/accounts`). Set up each home with Codex itself. For example, on macOS, with the default home:

```bash
mkdir -p "$HOME/.codex/accounts/work"
CODEX_HOME="$HOME/.codex/accounts/work" codex login
```

Reopen Kadrell after adding a home. Select a confirmed account in the Codex section of the account menu. Kadrell uses
that home for new Codex sessions, and existing sessions keep the home used to create them. The usage bar shows the
account and limits of the focused Codex session.
