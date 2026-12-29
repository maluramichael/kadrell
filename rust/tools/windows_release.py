"""Decides whether release-windows.sh publishes a version and which changelog lines go into its manifest.

    windows_release.py <version> <changelog> [<published latest-windows.json>]

Prints the notes as a JSON list. Prints nothing on stdout if there is nothing to publish.
"""

import json
import re
import sys


def number(version):
    return tuple(int(part) for part in version.split("."))


def notes(changelog, version, published=None):
    """Lines for the manifest, or None if there is nothing to publish.

    `published` is the version on the server, None before the first release.
    """
    current = number(version)
    if published and number(published) >= current:
        return None
    oldest = number(published) if published else None
    lines, wanted = [], False
    for line in changelog.splitlines():
        heading = re.match(r"## (\d+\.\d+\.\d+)(?: |$)", line)
        if line.startswith("## "):
            found = number(heading[1]) if heading else None
            wanted = bool(found) and found <= current and (found > oldest if oldest else found == current)
        elif wanted and line.strip().startswith("- "):
            entry = line.strip()[2:]
            if not re.match(r"[^:]+: Mac:", entry):
                lines.append(entry)
    # An update without a single line for Windows is none; the first release is published anyway.
    return None if published and not lines else lines


def main(version, changelog, manifest=None):
    published = None
    if manifest:
        with open(manifest, encoding="utf-8") as file:
            published = json.load(file)["version"]
    with open(changelog, encoding="utf-8") as file:
        result = notes(file.read(), version, published)
    if result is None:
        print(f"Nothing to publish: {published} is on the server, this is {version}.", file=sys.stderr)
    else:
        # ASCII only, so that the Windows console encoding cannot garble umlauts.
        print(json.dumps(result))


if __name__ == "__main__":
    main(*sys.argv[1:])
