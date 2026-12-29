#!/bin/bash
# Windows-Release: Release-Build ohne Pfade des Rechners -> Installer -> Prüfsumme und Manifest in
# rust/target/dist-windows/. Nur unter Windows (Git Bash), braucht dasselbe wie installer-windows.sh und uv.
#
#   rust/tools/release-windows.sh             # nur bauen und bereitlegen
#   rust/tools/release-windows.sh --upload    # zusätzlich nach kadrell.malura.de/download/ laden
#
# Das Ziel für --upload kommt wie bei tools/release.sh aus KADRELL_DEPLOY_TARGET (user@host:/pfad, optional aus
# tools/deploy.local.env). Windows und Mac erscheinen unabhängig: latest-windows.json hat eine eigene Version,
# latest.json bleibt unberührt. Der Installer ist unsigniert.
set -euo pipefail
unset CDPATH

rust_dir="$(cd "$(dirname "$0")/.." && pwd)"
repo_dir="$(cd "$rust_dir/.." && pwd)"
upload=0
while [ $# -gt 0 ]; do
    case "$1" in
        --upload) upload=1 ;;
        -h|--help) sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unbekannte Option: $1" >&2; exit 2 ;;
    esac
    shift
done

[ -f "$repo_dir/tools/deploy.local.env" ] && . "$repo_dir/tools/deploy.local.env"
target="${KADRELL_DEPLOY_TARGET:-}"
if [ "$upload" = 1 ] && [ -z "$target" ]; then
    echo "KADRELL_DEPLOY_TARGET nicht gesetzt (tools/deploy.local.env oder Umgebung)." >&2; exit 1
fi

cd "$rust_dir"
version="$(awk '/^\[workspace.package\]/{p=1;next} /^\[/{p=0} p && /^version[[:space:]]*=/{gsub(/"/,"",$3); print $3; exit}' Cargo.toml)"
[ -n "$version" ] || { echo "Keine Version in $rust_dir/Cargo.toml gefunden." >&2; exit 1; }

# Pfade des Rechners gehören nicht ins veröffentlichte Binary. \x1f trennt, die Pfade dürfen Leerzeichen haben.
home_w="$(cygpath -w "$HOME")"
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$home_w=home"$'\x1f'"--remap-path-prefix=$(cygpath -w "$repo_dir")=kadrell"
cargo build --release --locked --target-dir target/release-build -p kadrell
binary="$rust_dir/target/release-build/release/kadrell.exe"
if grep -aqF "$home_w" "$binary"; then echo "Pfade aus $home_w stehen im Binary." >&2; exit 1; fi

tools/installer-windows.sh --binary "$binary"

out=target/dist-windows
rm -rf "$out"; mkdir -p "$out"
setup="Kadrell-Setup-$version.exe"
cp "target/installer/$setup" "$out/$setup"
sha="$(sha256sum "$out/$setup" | awk '{print $1}')"
echo "$sha" > "$out/$setup.sha256"
# Changelog-Zeilen der Version als Hinweise im Dialog der App (wie tools/release.sh).
uv run --no-project python - "$version" "$sha" "$out/latest-windows.json" <<'PY'
import json, sys
version, sha, out = sys.argv[1:]
notes, inside = [], False
with open("../CHANGELOG.md", encoding="utf-8") as changelog:
    for line in changelog:
        line = line.rstrip()
        if line.startswith("## "):
            if inside:
                break
            inside = line == f"## {version}" or line.startswith(f"## {version} ")
        elif inside and line.strip().startswith("- "):
            notes.append(line.strip()[2:])
url = f"https://kadrell.malura.de/download/Kadrell-Setup-{version}.exe"
with open(out, "w", encoding="utf-8", newline="\n") as manifest:
    json.dump({"version": version, "url": url, "sha256": sha, "notes": notes}, manifest, ensure_ascii=False)
PY

if [ "$upload" = 1 ]; then
    host="${target%%:*}"; path="${target#*:}"
    # Das Manifest zuletzt: erst wenn der Installer da ist, darf die App ihn finden.
    scp "$out/$setup" "$out/$setup.sha256" "$target/"
    scp "$out/latest-windows.json" "$target/"
    ssh "$host" "cd $path && cp -f $setup Kadrell-Setup.exe && chmod 644 $setup $setup.sha256 Kadrell-Setup.exe latest-windows.json && chown www-data:www-data $setup $setup.sha256 Kadrell-Setup.exe latest-windows.json"
    echo "Hochgeladen: https://kadrell.malura.de/download/$setup (und /download/latest-windows.json)"
else
    echo "Bereit in $rust_dir/$out (nicht hochgeladen, dafür --upload)."
fi
