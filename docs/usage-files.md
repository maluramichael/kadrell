# Usage files

Kadrell exchanges the usage of the Claude and Codex accounts with other devices through three files in the Claude Code data folder
(`~/.claude`, or `CLAUDE_CONFIG_DIR`). Kadrell talks to no server for this and holds no key: something else (a runner,
a sync tool) carries the data between devices.

None of them holds an OAuth token or an e-mail address.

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
    },
    {
      "konto": "7be20c94d1f6a358",
      "provider": "codex",
      "name": "Plus 7be2",
      "plan": "Plus",
      "session": 23.0,
      "weekly": 8.0,
      "fable": null,
      "session_reset": 1797551258,
      "weekly_reset": 1798058858,
      "gemessen": 1797540458
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `aktiv` | key of the Claude account that is logged in on this device, or `null`; never a Codex account |
| `konto` | first 16 hex characters of `sha256(e-mail in lower case)`, the same on every device; for Codex of `sha256("codex:" + e-mail in lower case)`, so the same e-mail gives two keys |
| `provider` | `"codex"` for a Codex account; missing for a Claude account |
| `name` | alias from Kadrell if it holds no `@`, otherwise plan name and 4 characters of the key (at most 40) |
| `plan` | plan name (at most 32), may be `null` |
| `session`, `weekly`, `fable` | used percent, 0 to 100, may be `null` (Ultra has no 5 hour limit, Codex no `fable`) |
| `session_reset`, `weekly_reset` | Unix seconds, may be `null` |
| `gemessen` | Unix seconds of the measurement |

At most 20 accounts, the active one first, the Codex account last (the cut never drops it). Accounts without a
measurement are left out. The e-mail comes from the account slot; without an active slot it is
`oauthAccount.emailAddress` of `.claude.json`.

### The Codex account

Every 5 minutes Kadrell starts `codex app-server`, asks `account/read` and `account/rateLimits/read` and ends it again.
The windows are told apart by `windowDurationMins`: 300 is `session`, 10080 is `weekly`, a missing one is `null`. There
is no entry without Codex, without a login, or with an API key or Bedrock instead of a ChatGPT plan. When a reading
fails, the last entry stays with its old `gemessen`. Kadrell does not read `~/.codex/auth.json`.

## `usage-history-shared.jsonl`: written by Kadrell

The measured history of the Claude and Codex accounts on this device, one JSON object per line. A temporary profile never writes it.

```json
{"konto":"9c1e44d0a7b2f813","name":"Ultra 9c1e","gemessen":1797540458,"weekly":16.0,"fable":0.0}
```

The fields are those of `usage.json`, `name`, `weekly` and `fable` may be `null`. A Codex line has no `provider`, its `konto`
is the key of the Codex account and `fable` is always `null`. Its `name` is `null` in rows from before the first reading.
In the local `usage-history.jsonl` a Codex account has the id `codex:<konto>`.

- At start Kadrell replaces the file atomically with the whole `usage-history.jsonl` of its profile, which it only reads
  for this: one line per account and 5 minute step (`gemessen // 300`), the latest measurement wins, sorted by step.
- After that it appends one line per measurement, so a step can have more than one line until the next start. Readers
  take the one with the highest `gemessen`.
- Measurements of a slot that no longer exists or has no e-mail are left out, their number is printed to stderr at start.
- Several profiles share the file like `usage.json`: the one that started last has written its history.

## `usage-alle.json`: read by Kadrell

All devices, one entry per account with its newest measurement. Kadrell reads only `konten`, with the fields above
(`provider` may also be `"claude"`); other keys are ignored, a missing or broken file counts as empty.

The account menu shows accounts without a local slot under "Other devices", and for a local slot the newer of the two
measurements. Accounts of another provider carry its name ("Codex · Plus 7be2") and never count for a Claude slot.
