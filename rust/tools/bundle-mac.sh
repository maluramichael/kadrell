#!/bin/bash
# Builds Kadrell.app from the Rust binary (macOS only), signed with the Hardened Runtime.
#
#   rust/tools/bundle-mac.sh [--release] [--binary <path>] [--out <folder>] [--sign <identity>]
#
# Without options: debug binary `rust/target/debug/kadrell`, output `rust/target/bundle/Kadrell.app`, ad-hoc signature.
# It does not build: run `cargo build` first (see rust/README.md). tools/release.sh signs with Developer ID.
#
# Identifier and executable name are those of the native app up to 1.90 (`app/`): macOS keeps the granted permissions,
# and sessions started by the old app still find their `$KADRELL` binary after the bundle has been replaced.
set -euo pipefail
unset CDPATH

BUNDLE_ID="de.malura.kadrell"
EXECUTABLE="Kadrell"

here="$(cd "$(dirname "$0")" && pwd)"
rust_dir="$(cd "$here/.." && pwd)"
repo_dir="$(cd "$rust_dir/.." && pwd)"
plist_template="$repo_dir/app/Kadrell/Info.plist"
plist_texts="$repo_dir/app/Kadrell/Localization/InfoPlist.xcstrings"
entitlements="$repo_dir/app/Kadrell/Kadrell.entitlements"
icon="$repo_dir/app/Kadrell/Resources/Kadrell.icns"

profile="debug"
binary=""
out_dir="$rust_dir/target/bundle"
identity="-"

while [ $# -gt 0 ]; do
    case "$1" in
        --release) profile="release" ;;
        --binary) binary="${2:?--binary needs a path}"; shift ;;
        --out) out_dir="${2:?--out needs a folder}"; shift ;;
        --sign) identity="${2:?--sign needs an identity}"; shift ;;
        -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

[ "$(uname -s)" = "Darwin" ] || { echo "bundle-mac.sh only runs on macOS." >&2; exit 1; }
[ -n "$binary" ] || binary="$rust_dir/target/$profile/kadrell"
for f in "$binary" "$plist_template" "$plist_texts" "$entitlements" "$icon"; do
    [ -f "$f" ] || { echo "Missing: $f" >&2; exit 1; }
done

# Version from [workspace.package] in rust/Cargo.toml.
version="$(awk '/^\[workspace.package\]/{p=1;next} /^\[/{p=0} p && /^version[[:space:]]*=/{gsub(/"/,"",$3); print $3; exit}' "$rust_dir/Cargo.toml")"
[ -n "$version" ] || { echo "No version in $rust_dir/Cargo.toml." >&2; exit 1; }
# The build number has to grow with every version, the native app ended at 153: 2.0.0 -> 20000, 2.1.3 -> 20103.
build="$(echo "$version" | awk -F. '{print $1 * 10000 + $2 * 100 + $3}')"

app="$out_dir/Kadrell.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/$EXECUTABLE"
cp "$icon" "$app/Contents/Resources/Kadrell.icns"

plist="$app/Contents/Info.plist"
cp "$plist_template" "$plist"
pb() { /usr/libexec/PlistBuddy -c "$1" "$plist"; }
pb "Set :CFBundleExecutable $EXECUTABLE"
pb "Set :CFBundleIdentifier $BUNDLE_ID"
pb "Set :CFBundleShortVersionString $version"
pb "Set :CFBundleVersion $build"
plutil -lint "$plist" >/dev/null

# Permission texts in both languages.
/usr/bin/python3 - "$plist_texts" "$app/Contents/Resources" <<'PY'
import json, pathlib, sys
texts = json.load(open(sys.argv[1], encoding="utf-8"))["strings"]
for lang in ("de", "en"):
    folder = pathlib.Path(sys.argv[2]) / f"{lang}.lproj"
    folder.mkdir()
    lines = [f'{key} = {json.dumps(t["localizations"][lang]["stringUnit"]["value"], ensure_ascii=False)};\n'
             for key, t in texts.items() if lang in t.get("localizations", {})]
    (folder / "InfoPlist.strings").write_text("".join(lines), encoding="utf-8")
PY
plutil -lint "$app"/Contents/Resources/*.lproj/InfoPlist.strings >/dev/null

# Hardened Runtime plus entitlements (microphone, Apple Events). Notarization needs a secure timestamp.
timestamp="--timestamp"
[ "$identity" != "-" ] || timestamp="--timestamp=none"
codesign --force --sign "$identity" --options runtime --entitlements "$entitlements" "$timestamp" "$app"
codesign --verify --strict --verbose=1 "$app" 2>&1 | sed 's/^/codesign: /'

echo "Bundle: $app"
echo "  Version $version ($build), $BUNDLE_ID, binary $binary"
