#!/bin/bash
# Baut Release und Installer und legt die neue kadrell.exe in die bestehende Installation, auch wenn Kadrell läuft.
# Nur unter Windows (Git Bash). Danach „Kadrell neu starten“ in der App, dann läuft die neue Version.
#
#   rust/tools/install-windows.sh
#
# Windows sperrt die laufende exe gegen Schreiben, nicht gegen Umbenennen: die alte wird zu kadrell.exe.old-<zeit>,
# die neue kommt an ihren Platz. Der laufende Prozess meldet weiter den alten Pfad, der Neustart startet also die neue.
# Reste alter Läufe räumt der nächste Aufruf weg, sobald sie nicht mehr laufen. Ohne Installation: erst den Installer
# aus rust/target/installer/ einmal ausführen.
set -euo pipefail
unset CDPATH

rust_dir="$(cd "$(dirname "$0")/.." && pwd)"
app_dir="${LOCALAPPDATA:?}/Programs/Kadrell"
[ -f "$app_dir/kadrell.exe" ] || { echo "Keine Installation in $app_dir, erst den Installer ausführen." >&2; exit 1; }

(cd "$rust_dir" && cargo build --release -p kadrell)
"$rust_dir/tools/installer-windows.sh"

stamp="$(date +%Y%m%d-%H%M%S)"
put() {
  rm -f "$1".old-* 2>/dev/null || true
  mv "$1" "$1.old-$stamp"
  cp "$rust_dir/target/installer/stage/kadrell.exe" "$1"
}

put "$app_dir/kadrell.exe"
# `kadrell` on PATH (ssh, scripts) can still be the terminal app from windows/. It has its own profile
# (%APPDATA%\Kadrell), so it starts a second instance instead of reaching this app. A symlink made by the app stays.
cli="$HOME/.local/bin/kadrell.exe"
if [ -f "$cli" ] && [ ! -L "$cli" ]; then
  put "$cli"
  echo "Ersetzt: $cli (alte Datei: $cli.old-$stamp)"
fi
echo "Installiert: $app_dir/kadrell.exe. In Kadrell „Neu starten“ wählen."
