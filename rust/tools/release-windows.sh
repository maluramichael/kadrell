#!/bin/bash
# Windows release: release build without paths of this machine -> installer -> checksum and manifest in
# rust/target/dist-windows/. Windows only (Git Bash), needs what installer-windows.sh needs, plus uv.
#
#   rust/tools/release-windows.sh             # only build
#   rust/tools/release-windows.sh --upload    # also publish to kadrell.malura.de/download/
#
# --upload needs a clean checkout whose HEAD is on origin/master, and does nothing if the published version is the same
# or newer, or if all changes since it are Mac only. The target comes from KADRELL_DEPLOY_TARGET (user@host:/path),
# optionally from tools/deploy.local.env (also the one of the main checkout). Windows and Mac are released
# independently: latest-windows.json has its own version, latest.json stays untouched. The installer is unsigned.
set -euo pipefail
unset CDPATH

rust_dir="$(cd "$(dirname "$0")/.." && pwd)"
repo_dir="$(cd "$rust_dir/.." && pwd)"
upload=0
while [ $# -gt 0 ]; do
    case "$1" in
        --upload) upload=1 ;;
        -h|--help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

env_file="$repo_dir/tools/deploy.local.env"
# Gitignored, so a worktree does not have it: take the one of the main checkout.
[ -f "$env_file" ] || env_file="$(git -C "$repo_dir" rev-parse --path-format=absolute --git-common-dir)/../tools/deploy.local.env"
[ -f "$env_file" ] && . "$env_file"
target="${KADRELL_DEPLOY_TARGET:-}"
if [ "$upload" = 1 ]; then
    [ -n "$target" ] || { echo "KADRELL_DEPLOY_TARGET is not set (tools/deploy.local.env or environment)." >&2; exit 1; }
    changes="$(git -C "$repo_dir" status --porcelain)"
    [ -z "$changes" ] || { echo "Uncommitted changes, nothing published:" >&2; echo "$changes" >&2; exit 1; }
    git -C "$repo_dir" fetch --quiet origin master
    git -C "$repo_dir" merge-base --is-ancestor HEAD origin/master || { echo "HEAD is not on origin/master, nothing published." >&2; exit 1; }
fi

cd "$rust_dir"
version="$(awk '/^\[workspace.package\]/{p=1;next} /^\[/{p=0} p && /^version[[:space:]]*=/{gsub(/"/,"",$3); print $3; exit}' Cargo.toml)"
[ -n "$version" ] || { echo "No version in $rust_dir/Cargo.toml." >&2; exit 1; }

# Decide before the build what goes out: a run with nothing to publish ends in seconds.
published=()
if [ "$upload" = 1 ]; then
    mkdir -p target
    url=https://kadrell.malura.de/download/latest-windows.json
    status="$(curl -sS --max-time 30 -o target/published-windows.json -w '%{http_code}' "$url")" || { echo "Cannot fetch $url." >&2; exit 1; }
    case "$status" in
        200) published=(target/published-windows.json) ;;
        404) ;;
        *) echo "$url answers $status, nothing published." >&2; exit 1 ;;
    esac
fi
notes="$(uv run --no-project python tools/windows_release.py "$version" ../CHANGELOG.md ${published[@]+"${published[@]}"})"
[ -n "$notes" ] || exit 0

# Paths of this machine do not belong into the published binary. \x1f separates, paths may contain spaces.
home_w="$(cygpath -w "$HOME")"
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$home_w=home"$'\x1f'"--remap-path-prefix=$(cygpath -w "$repo_dir")=kadrell"
cargo build --release --locked --target-dir target/release-build -p kadrell
binary="$rust_dir/target/release-build/release/kadrell.exe"
if grep -aqF "$home_w" "$binary"; then echo "Paths from $home_w are in the binary." >&2; exit 1; fi

tools/installer-windows.sh --binary "$binary"

out=target/dist-windows
rm -rf "$out"; mkdir -p "$out"
setup="Kadrell-Setup-$version.exe"
cp "target/installer/$setup" "$out/$setup"
sha="$(sha256sum "$out/$setup" | awk '{print $1}')"
echo "$sha" > "$out/$setup.sha256"
uv run --no-project python - "$version" "$sha" "$notes" "$out/latest-windows.json" <<'PY'
import json, sys
version, sha, notes, out = sys.argv[1:]
url = f"https://kadrell.malura.de/download/Kadrell-Setup-{version}.exe"
with open(out, "w", encoding="utf-8", newline="\n") as manifest:
    json.dump({"version": version, "url": url, "sha256": sha, "notes": json.loads(notes)}, manifest, ensure_ascii=False)
PY

if [ "$upload" = 1 ]; then
    host="${target%%:*}"; path="${target#*:}"
    # The manifest last: the app may only find the installer once it is there.
    scp "$out/$setup" "$out/$setup.sha256" "$target/"
    scp "$out/latest-windows.json" "$target/"
    ssh "$host" "cd $path && cp -f $setup Kadrell-Setup.exe && chmod 644 $setup $setup.sha256 Kadrell-Setup.exe latest-windows.json && chown www-data:www-data $setup $setup.sha256 Kadrell-Setup.exe latest-windows.json"
    echo "Published: https://kadrell.malura.de/download/$setup (and /download/latest-windows.json)"
else
    echo "Ready in $rust_dir/$out (not published, use --upload)."
fi
