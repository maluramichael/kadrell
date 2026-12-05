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

rm -f "$app_dir"/kadrell.exe.old-* 2>/dev/null || true
mv "$app_dir/kadrell.exe" "$app_dir/kadrell.exe.old-$(date +%Y%m%d-%H%M%S)"
cp "$rust_dir/target/installer/stage/kadrell.exe" "$app_dir/kadrell.exe"
echo "Installiert: $app_dir/kadrell.exe. In Kadrell „Neu starten“ wählen."
