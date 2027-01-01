# Kadrell-CLI: gemeinsamer Vertrag von Mac und Windows

Seit 2.0.0 ist Kadrell auf dem Mac und unter Windows dieselbe App (`rust/`). Die ältere Windows-Terminal-App
(`windows/`) teilt mit ihr keinen Code, aber diese Schnittstelle. Skripte wie start-my-day rufen auf beiden Systemen dieselben Befehle auf und lesen dieselbe
JSON-Ausgabe. Ändert sich hier etwas, ziehen beide Seiten im selben Arbeitsgang nach.

Quelle der Wahrheit: `rust/crates/kadrell-control` (Befehle, Flags, Meldungen, Ausführung, `ls`). Die
Windows-Terminal-App bildet sie in `windows/src/command.rs` und `windows/src/app.rs` nach. Die frühere Swift-App (bis
1.90.0) hatte dieselben Befehle bis auf `kill-server`, `new --codex` und `hook codex`.

## Befehle

Gleich auf beiden Systemen, mit denselben Flags und Fehlermeldungen (`kadrell: <meldung>` auf stderr, Exit 1):

| Befehl | Ausgabe |
| --- | --- |
| `ls [--json]` | Gruppen und Sessions, JSON siehe unten |
| `new-group <ordner> [--name N] [--color #rrggbb]` | Gruppen-Id (Favorit, bleibt leer stehen) |
| `new [-t gruppe] [-c ordner] [--name N] [-d] [--resume id] [--model m] [--effort e] [prompt …]` | Session-Key in der letzten Zeile |
| `select`, `rename`, `move`, `set-group`, `stop`, `resume`, `kill`, `kill-group` | nichts |
| `send [-t s] [--no-enter] <text …>`, `send [-t s] -k <taste …>` | nichts, kehrt erst nach dem Enter zurück |
| `capture [-t s] [--all]` | Bildschirmtext, Leerzeichen am Zeilenende und leere Zeilen am Schluss entfernt |
| `status working\|waiting\|idle [-t s] [--session-id] [--title] [--waiting-for] [--message] [--first-prompt]` | nichts |
| `hook claude` | liest Hook-JSON von stdin, meldet `status`, endet immer mit 0 |

Ziele (`-t`): Session-Key, sessionId oder deren Anfang, Titel; Gruppen-Id oder deren Anfang, Gruppenname.
Exakt geht vor Anfang, mehrdeutig ist ein Fehler. Ohne `-t` gilt die aufrufende Session
(`KADRELL_SESSION_KEY`), sonst die fokussierte. `new` ohne `-t` und `-c` aus einer Session heraus landet in deren
Gruppe und Ordner.

Lässt sich der Prozess der Kachel gar nicht starten (Programm fehlt, keine freie Datei mehr), enden `new` und `resume` in
der Rust-App mit Exit 1 und dem Grund auf stderr, in der Sprache der App. Die Kachel bleibt und zeigt den Grund, `new` gibt
ihren Key trotzdem auf stdout aus: `resume` versucht es erneut, `kill` entfernt sie. Stirbt der Prozess erst nach dem
Start oder bereitet die App ihn noch vor (`--host`, `--pi` mit llama.cpp), ist der Exit-Code 0.

Dazu `ssh-hosts [--json]`, `layout grid|main|spiral|custom|scroll|stack`, `zoom [-t s]`, `new --host/--tmux/--pi`
und `select -a`. Sie gelten in der App (`rust/`, Mac und Windows). Die
Windows-Terminal-App (`windows/`) meldet sie als unbekannt.

Pi in der Rust-App ab 2.9.0 unterstützt `new --pi [--model provider/id] [--effort off|minimal|low|medium|high|xhigh|max]`.
Bei explizitem Modell prüft die CLI den vollständigen Namen in `pi --list-models`, etwa `local-ollama/qwen4-128k:latest`.
Ein unbekannter Name ergibt Exit 1 ohne Kachel. Ohne `--model` gilt die Einstellung „Pi-Sessions“.
`--effort` setzt Pis `--thinking`. Nach `stop` und `resume` sowie beim Neustart bleiben die Optionen und Pis
`--session-id` erhalten. `new --pi` lässt sich nicht mit `--resume`, `--host` oder `--codex` kombinieren.

Codex CLI (Rust-App, Windows und Mac): `new --codex [--model m] [--effort e]` (`--effort` dort auch `ultra`, nicht mit
`--pi`, `--resume` oder `--host`) und `hook codex` (wie `hook claude`, für die Hooks von Codex).

`kill-server` (beendet die Instanz, alle Sessions enden, wie bei tmux) gibt es in der Windows-Terminal-App und in der
Rust-App, auf Windows wie auf dem Mac. Die Swift-Mac-App kennt es nicht.

## `ls --json`

Die Tests `list_json_matches_contract` prüfen die Rust-App gegen `docs/contract/ls-rust.json` und die ältere
Windows-Terminal-App gegen `docs/contract/ls.json`. Die Rust-App nennt ab 2.9.0 pro Kachel zusätzlich
`harness` (`pi`, `codex`, `claude`, `shell` oder `ssh`) und `model` (gespeichertes Startmodell, sonst `null`).
`running` gibt an, ob der Prozess läuft. Pi meldet Arbeit als `running`, Dialoge als `waiting` und das Ende
einer Antwort als `idle`. Eine Rückfrage im Antworttext bleibt `idle`.
`branch` und
`focused` fehlen, wenn es keinen Branch bzw. keine fokussierte Session gibt. `status` ist bei laufendem
Prozess `running`, `waiting`, `idle` oder `error`, sonst `stopped` (gestoppt oder noch nicht gestartet) oder
`ended` (Prozess hat sich selbst beendet). `layout` ist in der Windows-Terminal-App immer `stack`, in der Mac- und
der Rust-App der gewählte Modus.

## Umgebung jeder Kachel

`KADRELL_SESSION_KEY` (Key der Kachel), `KADRELL_SOCKET` (Mac: Pfad des Unix-Sockets, Windows: Pfad der
Endpunktdatei mit Port und Token), `KADRELL` (Pfad des Binaries, für die Hook-Zeile). Jeder Claude-Prozess bekommt
per `--settings` die Hooks SessionStart, UserPromptSubmit, PermissionRequest, Notification und Stop mit der Zeile
`[ -n "$KADRELL_SOCKET" ] && exec "$KADRELL" hook claude || exit 0`.

Codex-Kacheln (Rust-App) bekommen ihre Hooks per `-c hooks.<Ereignis>=…`: SessionStart, UserPromptSubmit,
PermissionRequest, PostToolUse, Stop und Interrupt mit der Zeile `"$KADRELL" hook codex`, unter Windows
`kadrell hook codex` (der Ordner von `kadrell.exe` steht dort vorn im PATH der Kachel). Codex merkt sich die einmalige
Zustimmung am Wortlaut der Zeile: wird sie geändert, fragt es jeden Nutzer erneut.

## Steuerkanal

Eine Zeile JSON `{"argv": [...], "cwd": "...", "caller": "..."}` hin, eine Zeile `{"status": 0, "stdout": "...",
"stderr": "..."}` zurück. Mac: Unix-Socket, nur der eigene Benutzer (Dateirechte, `getpeereid`). Windows: TCP auf
127.0.0.1, die Anfrage trägt zusätzlich `token` aus der Endpunktdatei im Profilordner.
