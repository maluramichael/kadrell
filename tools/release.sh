#!/bin/bash
# Release ohne App Store: Rust-App (`rust/`) bauen -> Bündel mit Developer ID und Hardened Runtime ->
# gestaltetes DMG (tools/dmg) -> Notarisierung bei Apple -> Staple -> Upload nach kadrell.malura.de/download/ -> Cask im Homebrew-Tap.
#
# Einmalig vorher (interaktiv, macht Michael):
#   1. Zertifikat "Developer ID Application" im Developer-Portal anlegen und in den Schlüsselbund
#      importieren. Prüfen: security find-identity -v -p codesigning | grep "Developer ID"
#   2. xcrun notarytool store-credentials kadrell --apple-id <Apple-ID> --team-id <your-team-id>
#      (fragt nach einem App-spezifischen Passwort von appleid.apple.com)
#
# Aufruf aus dem Repo-Root: tools/release.sh            # baut, notarisiert, lädt hoch
#                           tools/release.sh --no-upload  # nur lokal bauen
#                           tools/release.sh --force      # auch wenn die Version schon auf dem Server liegt
# Idempotent: liegt Kadrell-<version>.dmg schon unter /download/, passiert nichts (Exit 0).
# Alle Versionen bleiben dort liegen, Kadrell.dmg zeigt immer auf die neueste.
set -euo pipefail
unset CDPATH   # sonst gibt cd den Pfad aus und SCRIPT_DIR hat zwei Zeilen
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_DIR/rust"

UPLOAD=1; FORCE=0
for a in "$@"; do case "$a" in --no-upload) UPLOAD=0;; --force) FORCE=1;; esac; done
PROFILE=kadrell                       # notarytool keychain profile
# Deploy-Ziel aus der Umgebung, optional aus der gitignored tools/deploy.local.env geladen.
[ -f "$SCRIPT_DIR/deploy.local.env" ] && . "$SCRIPT_DIR/deploy.local.env"
TARGET="${KADRELL_DEPLOY_TARGET:-}"          # z. B. user@host:/var/www/kadrell/download (SSH-Host in ~/.ssh/config)
DEPLOY_HOST="${TARGET%%:*}"; DEPLOY_PATH="${TARGET#*:}"
if [ "$UPLOAD" = 1 ] && [ -z "$TARGET" ]; then
  echo "FEHLER: KADRELL_DEPLOY_TARGET nicht gesetzt (tools/deploy.local.env oder Umgebung). Mit --no-upload nur lokal bauen." >&2; exit 1
fi
OUT=target/dist
VERSION=$(awk '/^\[workspace.package\]/{p=1;next} /^\[/{p=0} p && /^version[[:space:]]*=/{gsub(/"/,"",$3); print $3; exit}' Cargo.toml)
[ -n "$VERSION" ] || { echo "FEHLER: keine Version in rust/Cargo.toml." >&2; exit 1; }
DMG="$OUT/Kadrell-$VERSION.dmg"

security find-identity -v -p codesigning | grep -q "Developer ID Application" \
  || { echo "FEHLER: kein 'Developer ID Application'-Zertifikat im Schlüsselbund (siehe Kopf des Skripts)." >&2; exit 1; }
xcrun notarytool history --keychain-profile "$PROFILE" >/dev/null 2>&1 \
  || { echo "FEHLER: notarytool-Profil '$PROFILE' fehlt (siehe Kopf des Skripts)." >&2; exit 1; }

if [ "$UPLOAD" = 1 ] && [ "$FORCE" = 0 ] && ssh "$DEPLOY_HOST" "test -s $DEPLOY_PATH/Kadrell-$VERSION.dmg"; then
  echo "==> Kadrell-$VERSION.dmg liegt schon auf dem Server, nichts zu tun (--force zum Überschreiben)."
  exit 0
fi

rm -rf "$OUT"; mkdir -p "$OUT"

echo "==> Build $VERSION"
# runtime_shaders: Metal-Shader zur Laufzeit übersetzen, Xcode bringt den Metal-Compiler nicht mehr mit.
# Pfade des Rechners gehören nicht ins veröffentlichte Binary.
export MACOSX_DEPLOYMENT_TARGET=15.0
export RUSTFLAGS="--remap-path-prefix=$HOME=/home --remap-path-prefix=$REPO_DIR=/kadrell"
export CFLAGS="-ffile-prefix-map=$HOME=/home"
cargo build --release --locked --target-dir target/release-build -p kadrell -p kadrell-app --features gpui-pre-platform/runtime_shaders
BINARY=target/release-build/release/kadrell
if grep -aqF "$HOME" "$BINARY"; then echo "FEHLER: Pfade aus $HOME stehen im Binary." >&2; exit 1; fi

echo "==> Bündel mit Developer ID"
tools/bundle-mac.sh --binary "$BINARY" --out "$OUT/export" --sign "Developer ID Application"
APP="$OUT/export/Kadrell.app"
codesign --verify --deep --strict "$APP"
codesign -d --entitlements - "$APP" 2>/dev/null | grep -q audio-input || { echo "FEHLER: Mikrofon-Entitlement fehlt." >&2; exit 1; }

echo "==> DMG"
# Gestaltetes Fenster: Hintergrund mit Version (1x und @2x), feste Icon-Plätze, Volume-Icon. dmgbuild schreibt die
# .DS_Store ohne Finder-Fernsteuerung; gepinnt, vor jedem Versionswechsel auf Supply-Chain-Risiken prüfen.
BG_DIR=$(mktemp -d)
swift "$SCRIPT_DIR/dmg/background.swift" "$VERSION" "$BG_DIR/background.png" 1
swift "$SCRIPT_DIR/dmg/background.swift" "$VERSION" "$BG_DIR/background@2x.png" 2
uv tool run --from dmgbuild==1.6.7 dmgbuild -s "$SCRIPT_DIR/dmg/settings.py" -D app="$APP" \
  -D background="$BG_DIR/background.png" -D icon="$REPO_DIR/app/Kadrell/Resources/Kadrell.icns" "Kadrell $VERSION" "$DMG"
rm -rf "$BG_DIR"
codesign --sign "Developer ID Application" --timestamp "$DMG"

echo "==> Notarisierung (wartet auf Apple, meist 1 bis 5 Minuten)"
xcrun notarytool submit "$DMG" --keychain-profile "$PROFILE" --wait
xcrun stapler staple "$DMG"
spctl -a -t open --context context:primary-signature -v "$DMG" 2>&1 | tail -1

echo "==> Manifest (Update-Prüfung der App, siehe rust/crates/kadrell-app/src/misc/update.rs)"
SHA256_FILE="$DMG.sha256"
SHA=$(shasum -a 256 "$DMG" | awk '{print $1}')
echo "$SHA" > "$SHA256_FILE"
# Changelog-Zeilen der Version als JSON-Array, gleiche Logik wie WhatsNew.notes(version:changelog:).
NOTES_JSON=$(python3 - "$VERSION" <<'PY'
import json, sys
version = sys.argv[1]
lines, in_section = [], False
with open("../CHANGELOG.md", encoding="utf-8") as f:
    for raw in f:
        raw = raw.rstrip("\n")
        if raw.startswith("## "):
            if in_section: break
            in_section = raw == f"## {version}" or raw.startswith(f"## {version} ")
            continue
        if not in_section: continue
        t = raw.strip()
        if t.startswith("- "): lines.append(t[2:])
print(json.dumps(lines, ensure_ascii=False))
PY
)
cat > "$OUT/latest.json" <<JSON
{"version": "$VERSION", "url": "https://kadrell.malura.de/download/Kadrell-$VERSION.dmg", "sha256": "$SHA", "notes": $NOTES_JSON}
JSON

if [ "$UPLOAD" = 1 ]; then
  echo "==> Upload nach $TARGET"
  ssh "$DEPLOY_HOST" "mkdir -p $DEPLOY_PATH"
  # Kein --chmod: das macOS-System-rsync (openrsync) kennt --chmod=F644 nicht. Rechte lokal setzen.
  chmod 644 "$DMG" "$SHA256_FILE" "$OUT/latest.json"
  rsync -a --no-o --no-g "$DMG" "$SHA256_FILE" "$OUT/latest.json" "$TARGET/"
  ssh "$DEPLOY_HOST" "cd $DEPLOY_PATH && cp -f Kadrell-$VERSION.dmg Kadrell.dmg && cp -f Kadrell-$VERSION.dmg.sha256 Kadrell.dmg.sha256 && chmod 644 *.dmg *.sha256 latest.json && chown -R www-data:www-data $DEPLOY_PATH"
  echo "==> https://kadrell.malura.de/download/Kadrell-$VERSION.dmg (und /download/Kadrell.dmg, /download/latest.json)"

  echo "==> Homebrew-Tap (brew install --cask maluramichael/tap/kadrell)"
  TAP=$(mktemp -d)
  git clone -q --depth 1 git@github.com:maluramichael/homebrew-tap.git "$TAP"
  sed -i '' -e "s/^  version \".*\"/  version \"$VERSION\"/" -e "s/^  sha256 \".*\"/  sha256 \"$SHA\"/" "$TAP/Casks/kadrell.rb"
  git -C "$TAP" diff --quiet || { git -C "$TAP" commit -qam "Kadrell $VERSION" && git -C "$TAP" push -q; }
  rm -rf "$TAP"
fi
echo "==> fertig: $DMG"
