"""uv run --no-project python -m unittest discover -s rust/tools"""

import unittest

from windows_release import notes

LOG = """# Changelog

## Unreleased

- Feature: later

## 2.10.0 (2026-12-30)

- Feature: ten
- Fix: Mac: only there

## 2.9.1 (2026-12-29)

- Fix: nine
- Änderung: Mac: only there too

## 2.9.0

- Feature: old
"""

MAC_ONLY = """## 3.0.1

- Fix: Mac: only there

## 3.0.0

- Feature: three
"""


class WindowsRelease(unittest.TestCase):
    def test_published_version_and_notes(self):
        self.assertIsNone(notes(LOG, "2.9.1", "2.10.0"), "published is newer")
        self.assertIsNone(notes(LOG, "2.10.0", "2.10.0"), "published is equal")
        self.assertEqual(notes(LOG, "2.10.0", "2.9.1"), ["Feature: ten"], "published is older")
        self.assertEqual(notes(LOG, "2.10.0", "2.9.0"), ["Feature: ten", "Fix: nine"], "several versions")
        self.assertEqual(notes(LOG, "2.10.0"), ["Feature: ten"], "first release: current version only")
        self.assertIsNone(notes(MAC_ONLY, "3.0.1", "3.0.0"), "only Mac lines since the published one")
        self.assertEqual(notes(MAC_ONLY, "3.0.1"), [], "first release without a Windows line")


if __name__ == "__main__":
    unittest.main()
