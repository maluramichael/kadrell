# Usage files

Kadrell exchanges the usage of the Claude accounts with other devices through two files in the Claude Code data folder
(`~/.claude`, or `CLAUDE_CONFIG_DIR`). Kadrell talks to no server for this and holds no key: something else (a runner,
a sync tool) carries the data between devices.

Neither file holds an OAuth token or an e-mail address.

## `usage.json`: written by Kadrell

This device. Written after every measurement and every change of the accounts, atomically (temp file, then rename).
A temporary profile (`--profile tmp`) never writes it.

```json
{
  "aktiv": "9c1e44d0a7b2f813",
  "konten": [
    {
      "konto": "9c1e44d0a7b2f813",
      "name": "Ultra 9c1e",
      "plan": "Ultra",
      "session": null,
      "weekly": 16.0,
      "fable": 0.0,
      "session_reset": null,
      "weekly_reset": 1798027200,
      "gemessen": 1797540458
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `aktiv` | key of the account that is logged in on this device, or `null` |
| `konto` | first 16 hex characters of `sha256(e-mail in lower case)`, the same on every device |
| `name` | alias from Kadrell if it holds no `@`, otherwise plan name and 4 characters of the key (at most 40) |
| `plan` | plan name (at most 32), may be `null` |
| `session`, `weekly`, `fable` | used percent, 0 to 100, may be `null` (Ultra has no 5 hour limit) |
| `session_reset`, `weekly_reset` | Unix seconds, may be `null` |
| `gemessen` | Unix seconds of the measurement |

At most 20 accounts, the active one first. Accounts without a measurement are left out. The e-mail comes from the
account slot; without an active slot it is `oauthAccount.emailAddress` of `.claude.json`.

## `usage-alle.json`: read by Kadrell

All devices, one entry per account with its newest measurement. Kadrell reads only `konten`, with the fields above;
other keys are ignored, a missing or broken file counts as empty.

The account menu shows accounts without a local slot under "Other devices", and for a local slot the newer of the two
measurements.
