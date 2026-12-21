#!/usr/bin/env python3
"""Raises the Kadrell version: bump-version.py patch|minor|major

Sets the version in rust/Cargo.toml (the app for Mac and Windows) and windows/Cargo.toml (terminal app), both with their
Cargo.lock, and turns "## Unreleased" in CHANGELOG.md into "## x.y.z (date)". The native Mac app in app/ stays at 1.90.0.
Reads and writes UTF-8, also on Windows (cp1252 would be the default there).
"""
import datetime
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"
RUST = ROOT / "rust/Cargo.toml"
RUST_LOCK = ROOT / "rust/Cargo.lock"
WINDOWS = ROOT / "windows/Cargo.toml"
WINDOWS_LOCK = ROOT / "windows/Cargo.lock"


def bump(version, part):
    major, minor, patch = map(int, version.split("."))
    if part == "major":
        return f"{major + 1}.0.0"
    if part == "minor":
        return f"{major}.{minor + 1}.0"
    return f"{major}.{minor}.{patch + 1}"


def sub(pattern, repl, text, path, count=1):
    """Replaces `count` matches (0: all), at least one has to exist."""
    new, n = re.subn(pattern, repl, text, count=count)
    if n < 1:
        sys.exit(f"{path.relative_to(ROOT)}: pattern not found: {pattern}")
    return new


def main():
    if len(sys.argv) != 2 or sys.argv[1] not in ("patch", "minor", "major"):
        sys.exit("Usage: tools/bump-version.py patch|minor|major")

    texts = {p: p.read_text(encoding="utf-8") for p in (CHANGELOG, RUST, RUST_LOCK, WINDOWS, WINDOWS_LOCK)}
    if not re.search(r"^## Unreleased\s*\n+- ", texts[CHANGELOG], re.M):
        sys.exit("CHANGELOG.md: write entries below '## Unreleased' first.")

    old = re.search(r'(?m)^version = "(\d+\.\d+\.\d+)"', texts[RUST]).group(1)
    new = bump(old, sys.argv[1])
    for cargo in (RUST, WINDOWS):
        texts[cargo] = sub(r'(?m)^(version = )"[\d.]+"', rf'\g<1>"{new}"', texts[cargo], cargo)
    # Our own crates only: kadrell and kadrell-*, no crate from outside has such a name.
    for lock in (RUST_LOCK, WINDOWS_LOCK):
        texts[lock] = sub(r'(name = "kadrell(?:-[a-z0-9]+)?"\nversion = )"[\d.]+"', rf'\g<1>"{new}"', texts[lock], lock, 0)
    texts[CHANGELOG] = sub(r"(?m)^## Unreleased", f"## {new} ({datetime.date.today():%Y-%m-%d})", texts[CHANGELOG], CHANGELOG)

    for path, text in texts.items():
        path.write_text(text, encoding="utf-8")
    print(f"{old} -> {new}")


if __name__ == "__main__":
    assert bump("1.2.3", "patch") == "1.2.4"
    assert bump("1.2.3", "minor") == "1.3.0"
    assert bump("1.2.3", "major") == "2.0.0"
    main()
