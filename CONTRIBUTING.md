# Contributing to Kadrell

Thanks for taking the time to contribute. This guide covers the build setup, the quality bar every change has to clear, and the commit conventions.

## Before you build a feature

Kadrell has a deliberate scope: keep all of a user's parallel agent sessions (Claude Code, Codex, Pi) visible and usable in one window, for people with many simultaneous sessions across projects. It is keyboard-first, needs no second tool beside it, and follows tmux habits rather than inventing its own. If an idea does not fit that, please open an issue and ask before building it. The positioning is spelled out in `CLAUDE.md`.

## Build setup

Kadrell is a Rust workspace in `rust/`, one code base for macOS 15 and newer (Apple Silicon) and Windows. [rustup](https://rustup.rs) installs the toolchain pinned in `rust/rust-toolchain.toml` on its own.

```bash
cd rust
cargo build -p kadrell -p kadrell-app --features gpui-pre-platform/runtime_shaders
tools/bundle-mac.sh
```

When testing against a running build, always use a fresh throwaway profile so you never touch your own Kadrell data:

```bash
open -n target/bundle/Kadrell.app --args --profile tmp
```

The Windows build and an overview of the crates are in [rust/README.md](rust/README.md). The Swift app in `app/` ended with version 1.90 and takes no changes.

## Code quality

Every change has to pass these in `rust/` before it is ready (on macOS add `--features gpui-pre-platform/runtime_shaders`):

- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `uv tool run lizard crates -l rust -C 15 -w` must not report anything new. When a function grows too branchy, split it into small named functions instead of adding more branches, and reuse the existing helpers rather than duplicating logic.

## Bilingual user text

Kadrell is German and English, switchable in settings without a restart. Every user-facing string has to exist in both languages. The German text is the key in the code (`trd!("…")`), the translations are in `rust/crates/kadrell-i18n/locales/{de,en}/extra.ftl` with an entry in `src/extra.rs`. Tests fail if one is missing.

## Commits, changelog and version

- User-visible changes go at the top of `CHANGELOG.md` under `## Unreleased` (create the section if it is missing), newest first. One line per change, written for a normal user, prefixed with `Feature:`, `Fix:`, `Änderung:` (change) or `Entfernt:` (removed). Pure internals (refactors, tests, docs) are not listed.
- Bump the version with `python3 tools/bump-version.py <patch|minor|major>`: `patch` for small bug fixes, `minor` for new features or several noticeable changes, `major` for something large or breaking. The script sets the version in `rust/` and `windows/` and turns `## Unreleased` into the version heading. Commit those files along with your change.
- Do not add a co-author trailer to commits.

## Pull requests

- Base branch is `master`.
- Keep pull requests focused and describe what changed and why. The pull request template walks through the checklist.
- Confirm the build is clean, the tests pass and lizard is clean before marking a pull request ready.
- Maintainers do the merge after review.

## Reporting bugs and requesting features

Use the issue templates. Bug reports need your macOS version, Kadrell version, Claude Code version and clear steps to reproduce. Feature requests should say what problem you are trying to solve and keep the positioning above in mind.
