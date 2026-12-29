# Kadrell

<!-- links:start -->
[![Support me on Ko-fi](https://malura.de/assets/badge/kofi.svg)](https://malura.de/go/kofi?ref=kadrell)
[![Check out my page](https://malura.de/assets/badge/malura.svg)](https://malura.de/go/site?ref=kadrell)
[![Join the Discord](https://malura.de/assets/badge/discord.svg)](https://malura.de/go/discord?ref=kadrell)
<!-- links:end -->

**Every Claude Code and Codex session in one window, kept visible and usable.**

Kadrell is an app for macOS and Windows for people who run a lot of Claude Code, Codex or Pi sessions at once across several projects. A tree on the left groups sessions by project with a status dot each; the terminals sit on the right in a grid, stack or zoom. No server, no account, no tracking. Kadrell starts the agents itself as child processes. It is written in Rust, one code base for both systems.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform: macOS 15+ | Windows 11](https://img.shields.io/badge/Platform-macOS%2015%2B%20%7C%20Windows%2011-lightgrey.svg)](https://kadrell.malura.de)
[![Download for macOS](https://img.shields.io/badge/Download-macOS-blue.svg)](https://kadrell.malura.de/download/Kadrell.dmg)
[![Download for Windows](https://img.shields.io/badge/Download-Windows-blue.svg)](https://kadrell.malura.de/download/Kadrell-Setup.exe)

![Grid layout](https://kadrell.malura.de/screenshots/grid.png)

## Why Kadrell

Terminal tabs and a plain tmux session both work until you have eight, ten, twelve Claude Code sessions open. Then a flat tab bar stops telling you which session is working, which is waiting for you and which has finished, and you end up clicking through them one by one.

Kadrell keeps them all in a single window:

- **A tree, not a flat tab bar.** Sessions are grouped by project folder, each with the symbol of its agent in the status color, runtime and a "new" mark for sessions that finished or started waiting while you were looking elsewhere.
- **Tiling layouts like i3 and bspwm, not a rigid grid.** Grid, stack, main + column, spiral, i3-style free split and niri-style scrolling columns. Split lines are draggable; the split belongs to the layout, not the individual session.
- **tmux shortcuts, not a new set of habits.** Focus, swap, zoom, sync, rename: the defaults follow tmux and every shortcut is rebindable. If tmux is in your muscle memory, there is nothing new to learn.
- **Everything local.** No server to run, no account to create, nothing sent anywhere. Kadrell launches and holds the Claude processes itself.

## Screenshots

| Stack | Zoom | Help |
| --- | --- | --- |
| ![Stack layout](https://kadrell.malura.de/screenshots/stack.png) | ![Zoomed tile](https://kadrell.malura.de/screenshots/zoom.png) | ![Help overlay](https://kadrell.malura.de/screenshots/help.png) |

## Features

- **Claude Code, Codex and Pi.** Pick the agent when you start a session. Model, effort and start mode have defaults in the settings.
- **Project tree with status.** Group per project folder, sessions underneath with the symbol of what runs in them (Claude, Codex, Pi or a terminal), colored by status (working, waiting, done, error, disconnected), runtime and a "new" mark for unseen finished or waiting sessions.
- **Grid, stack and zoom, plus more layouts.** Grid, stack, main + column, spiral (each tile halves the rest, like bspwm), free (i3-style splits set per tile) and scrolling (niri-style fixed-width columns). Draggable split lines, or move them with keyboard arrows.
- **Status count in status colors.** The bar shows how many sessions are working, waiting, done, in error and disconnected, each in its status color, with the total behind it.
- **Usage and quota display with a plan gauge.** The 5-hour and 7-day Claude usage sit in the bar. The 7-day value is shown against a plan pace for the current hour of the week: green while you are below it, yellow just before, red once you are over.
- **Pulsing blue dot for background commands.** If a background command is still running in a session while Claude is already waiting again, its dot pulses blue instead of sitting still, in the tree, the tile bar and the stack view.
- **Disconnect all finished at once.** A button in the bar disconnects every finished session in one go; the tiles stay, a click resumes the conversation. Finished sessions can also auto-disconnect after an adjustable delay.
- **Switch language without a restart.** German and English, changeable in settings and applied immediately, so a restart never takes your Claude processes with it.
- **Statistics (⌥F3).** Limits of every account over time, prompts over time per project, plus lifetime counters. Everything stays on your Mac.
- **Grouping is optional.** Turn off grouping by project (⌥G) and all sessions stand in a single list with the project name before the title. Grouped and flat keep separate drag orders.
- **Resume after restart.** When Kadrell quits, the processes end; on the next start each shown session resumes with its history.
- **Terminal font, scaling and scrollback.** Pick any installed monospace font, adjust size, line spacing and padding, and set the scrollback buffer from 1,000 to 50,000 lines.
- **Favorites.** Mark a group as a favorite so it stays in the tree even after its last session closes, ready to start a new one.
- **Remote sessions.** ⌘⇧N connects over ssh to a host from your ssh config and attaches to its tmux, in the same interface as local sessions.
- **Profiles.** `--profile <name>` starts a second instance with its own sessions, groups and settings; `--profile tmp` is a throwaway profile for testing.
- **Command-line control.** A `kadrell` command drives the running app over a Unix socket, tmux-style: `kadrell ls`, `new`, `send`, `capture`, `select`, `layout` and more.
- **Keyboard-first and accessible.** The tree is fully keyboard-operable and a real outline for VoiceOver; status symbols add a shape under "differentiate without color" and animations respect "reduce motion".

## Install

### Download the DMG

Grab the signed, notarized build from [kadrell.malura.de/download/Kadrell.dmg](https://kadrell.malura.de/download/Kadrell.dmg) and drag Kadrell into Applications. It needs macOS 15 or newer and runs on Apple Silicon. Older builds stay available at [kadrell.malura.de/download/](https://kadrell.malura.de/download/).

### Windows

Download [Kadrell-Setup.exe](https://kadrell.malura.de/download/Kadrell-Setup.exe) and run it. It needs Windows 11, 64 bit, installs for your user without admin rights and updates from inside the app. The installer is not signed: if Windows warns you on start, choose "More info" and then "Run anyway".

### Homebrew (macOS)

```bash
brew install --cask maluramichael/tap/kadrell
```

Same DMG, installed into Applications. Kadrell updates itself, so `brew upgrade` leaves it alone unless you pass `--greedy`.

### Build from source

On a Mac you need macOS 15 and [rustup](https://rustup.rs), which installs the pinned toolchain on its own.

```bash
cd rust
cargo build -p kadrell -p kadrell-app --features gpui-pre-platform/runtime_shaders
tools/bundle-mac.sh
open target/bundle/Kadrell.app
```

Structure, tests and the Windows build are described in [rust/README.md](rust/README.md) and [CONTRIBUTING.md](CONTRIBUTING.md). The native Swift app up to version 1.90 is in the git history (`app/`, last in commit 8583f49).

## Keyboard shortcuts

Defaults follow tmux and are rebindable in settings (⌘,). The table shows the Mac keys. On Windows `⌘` and `⌥` are `Alt` and a new session is `Ctrl+N`; where two shortcuts would collide (tiles 1 to 9, for example) Windows uses `Alt+Shift`, and `Alt+F1` lists them all.

| Shortcut | Action |
| --- | --- |
| `⌘N` | New session (search over groups, recent folders and git repos) |
| `⌘⇧N` | Remote session over ssh |
| `⌘⏎` | New session in the focused session's folder |
| `⌘T` | Terminal without Claude in the same folder |
| `⌘P` | Command and search palette |
| `⌘F` / `⌘G` / `⌘⇧G` | Find in terminal, next, previous |
| `⌘⇧F` | Find across all running terminals |
| `⌘⇧H` | Search all past Claude sessions by title and your own prompts, ⏎ resumes in its folder |
| `⌘B` | Toggle the tree |
| `⌘L` | Cycle layout |
| `⌥Esc` | Close the focused tile |
| `⌘W` | Close the focused session |
| `⌘⇧T` / `⌘⇧W` | Open / close an extra window |
| `⌥←↑→↓` | Move focus |
| `⌥⇧←↑→↓` | Swap tiles |
| `⌥1…⌥9` | Focus a tile directly |
| `⌥Z` | Zoom the focused tile |
| `⌥I` | Sync input to all open tiles |
| `⌥J` / `⌥K` | Preview through the tree |
| `⌥G` / `⌥O` | Toggle grouping / sort |
| `⌥F1` / `⌥F2` / `⌥F3` / `⌥F4` | Help / rename / statistics / extensions (plain F keys stay with the terminal; all rebindable in Settings) |
| `⌘,` | Settings |

## Privacy

Kadrell has no server, no account and no tracking. It runs entirely on your machine and holds the agent processes locally. See the [privacy statement](https://kadrell.malura.de/datenschutz.html).

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) for the build setup, the code quality rules (clippy, tests, lizard, bilingual user text) and the commit and changelog conventions. Please also read the [Code of Conduct](CODE_OF_CONDUCT.md).

## License and attribution

Kadrell is released under the [MIT License](LICENSE), so you are free to use, modify and redistribute it. If you fork it or build on it, please keep the authorship of **Michael Malura** visible and link back to [kadrell.malura.de](https://kadrell.malura.de). It is a small courtesy, not a legal condition, and it is much appreciated.

## Support

If Kadrell saves you time, you can support the work over Ko-fi:

[![Buy me a coffee](https://img.shields.io/badge/Ko--fi-Support-ff5e5b?logo=ko-fi&logoColor=white)](https://ko-fi.com/malura)

---

Kadrell is an independent project with no affiliation to Anthropic. Claude is a trademark of Anthropic, PBC.

Bugs, questions, ideas: come to the [Discord](https://malura.de/go/discord?ref=kadrell).
