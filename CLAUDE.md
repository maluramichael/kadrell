# Kadrell

The app is the Rust workspace in `rust/` (GPUI), one code base for macOS and Windows. Structure and build: `rust/README.md`.

- `app/`: the native Mac app (Swift) up to 1.90.0, replaced by `rust/` in 2.0.0. Frozen: no features, no fixes, no
  version bumps. `rust/` still uses its `Info.plist`, entitlements, icon and string catalogs, so do not delete it.
- `windows/`: the older terminal app for Windows (`windows/README.md`). It shares only the contract below with `rust/`.

## CLI contract

`docs/cli-contract.md` (commands, flags, messages, `ls --json` as in `docs/contract/ls.json`) is what scripts rely on.
If a `kadrell` command or the `ls` output changes, update the contract in the same change. Do not touch code you cannot
build and test on the current machine: `cfg(windows)` parts and `windows/` only on Windows, `cfg(target_os = "macos")`
parts only on a Mac.

## Positioning (for agents, read before feature decisions)

Kadrell keeps all agent sessions a user runs in parallel (Claude Code, Codex, Pi) visible and usable in one window, for
people with very many sessions at the same time across several projects. Non-goals: no zoomable map (that was the
discarded first draft), no daemon or server of its own, no App Store sandbox (it would take the agents' access to
project folders and keychain). Yardstick for new features: fully usable by keyboard, no second tool beside Kadrell (more
windows of the same instance are fine), handling follows tmux habits instead of inventions. If a proposal does not fit,
ask before building.

## Writing Lua extensions

To write or change a Lua extension, read `docs/lua-extension-api.md` first: complete API (apiVersion 1), panel tree, hard
rules and a skeleton. Do not search the code for it. The source of truth is `rust/crates/kadrell-ext/lua/prelude.lua`; if
the API changes there, update the doc in the same change.

## Changelog and version with every commit or merge

1. Add user-visible changes to `CHANGELOG.md` below `## Unreleased` (create the section if missing), newest first.
   - One line per change, in German (the app shows the file), written for normal users:
     `- Feature: Sidebar kann jetzt maximal 900 px breit sein.`
   - Prefixes: `Feature:`, `Fix:`, `Änderung:`, `Entfernt:`.
   - No code, file names or classes. Leave out internals (refactoring, tests, docs).
2. Decide on the size of the step, then run `python3 tools/bump-version.py <part>` (on Windows
   `uv run --no-project python tools/bump-version.py <part>`, there is no `python3`):
   - `patch`: only small bug fixes.
   - `minor`: new features or several noticeable changes, nothing breaks.
   - `major`: something really big or breaking (handling fundamentally different, data or settings incompatible).
3. The script sets the version in `rust/` and `windows/` (`Cargo.toml` and `Cargo.lock`) and turns `## Unreleased` into the
   version heading. Commit these files along with the change.

The app shows the version in the settings (⌘,) and in About.

## Code quality: no warnings, low complexity

In `rust/`, before every commit (on a Mac without the Metal toolchain append
`--features gpui-pre-platform/runtime_shaders`):

- `cargo clippy --workspace --all-targets -- -D warnings` without findings.
- `cargo test --workspace` without failures.
- `uv tool run lizard crates -l rust -C 15 -w` reports nothing new. If a function gets too many branches, split it into
  small named functions. Reuse existing helpers, do not duplicate logic.
- `gpui-pre` turns on `serde_json/preserve_order` for the whole workspace: never rely on a sorted `serde_json::Map`.

## Bilingual: every user text through `kadrell-i18n`

Kadrell is German and English, switchable in the settings without a restart (a restart would end all sessions).

- The German source text is the key: `trd!("…")`, `de!("…")`, `tx`. Add new texts in both languages in the same change:
  `rust/crates/kadrell-i18n/locales/{de,en}/extra.ftl` and `src/extra.rs` (sorted). Tests fail if one is missing.
- `kadrell.ftl` and `catalog.rs` are generated from the string catalogs in `app/`, do not edit them by hand.

## Testing with the running app: always a fresh profile

Never quit or restart the user's own Kadrell (default profile), never touch its data. Start your own build for testing,
always with a throwaway profile:

```bash
open -n rust/target/bundle/Kadrell.app --args --profile tmp
```

- `tmp` keeps sessions, groups, socket and lock in `$TMPDIR/kadrell-rust-tmp-<pid>/`, takes over the settings of the
  default profile (without the selection) and deletes everything on quit. Do not adopt background sessions.
- Control it over the socket of the profile, otherwise the command reaches the user's own Kadrell:
  `KADRELL_SOCKET=$TMPDIR/kadrell-rust-tmp-<pid>/kadrell.sock rust/target/bundle/Kadrell.app/Contents/MacOS/Kadrell ls`.
- Quit only your own instance, by its pid and never by name: `kill -TERM <pid>` (pid from
  `/bin/ps -axo pid=,args= | grep "<worktree>/rust/target.*profile tmp"`).
- Named profiles (`--profile <name>`) stay below `~/Library/Application Support/de.malura.kadrell/profiles/<name>/`, so do
  not use them for testing. Every start cleans up what crashed throwaway profiles left behind.
- Open dialogs for screenshots without input: `KADRELL_DEV_OVERLAY=settings|stats|help|palette|…`, for the settings
  also `KADRELL_DEV_SETTINGS_TAB=1..6`. GPUI does not repaint covered windows.

Several sessions can work at the same time: each in its own worktree with its own `rust/target` and its own `tmp` profile.

## Release

Distributed with Developer ID and notarization, download at https://kadrell.malura.de, deliberately not through the Mac
App Store (the sandbox would take the agents' access to `~/.claude`, project folders and keychain). `tools/release.sh`
builds, signs, notarizes and uploads the Mac app. The exact steps are in the private runbook and only run on the Mac.
There is no published Windows build yet (`rust/tools/installer-windows.sh` builds the installer).
