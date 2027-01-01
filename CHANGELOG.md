# Changelog

Neueste Version oben.

## 2.9.0 (2027-01-01)

- Feature: Beim Start einer Pi-Kachel über die Kommandozeile lassen sich Modell und Denkstufe für diese Sitzung wählen.

## 2.8.1 (2026-12-31)

- Fix: Beim Start von Codex-Kacheln entfällt die Warnung zur gewählten Reasoning-Stufe.

## 2.8.0 (2026-12-31)

- Feature: Lokale Codex-Konten direkt im Einstellungen-Tab „Konten“ anzeigen und wechseln.

## 2.7.0 (2026-12-31)

- Feature: Die Statistik zeigt jetzt auch den Verlauf der Codex-Limits, je Konto ein eigenes Diagramm.

## 2.6.0 (2026-12-31)

- Feature: Die Statusleiste zeigt Konto und Kontingente der fokussierten Codex-Session.
- Feature: Lokale Codex-Konten im Kontomenü wechseln und für neue Sessions verwenden.
- Feature: Dateien auf eine Terminal-Kachel ziehen und ihre Pfade einfügen.
- Fix: Mac: Das native Session-Menü zeigt das aktuelle Kürzel zum Umbenennen.
- Fix: Mac: Kadrell weist nach dem Ersetzen der laufenden App auf den Neustart für den Heimnetz-Zugriff hin.
- Fix: Nach einem Claude-Kontowechsel folgt die nächste Nutzungsabfrage dem Takt des neuen Kontos.

## 2.5.5 (2026-12-31)

- Fix: Eine geänderte Belegung zum Umbenennen ersetzt F2 sofort, auch im Session-Menü.

## 2.5.4 (2026-12-29)

- Fix: Der Tipp zu wartenden Sessions ist jetzt auch in schmalen Fenstern zu sehen.

## 2.5.3 (2026-12-29)

- Fix: Der Tipp zu wartenden Sessions nennt jetzt das richtige Tastenkürzel, auch nach eigener Belegung.

## 2.5.2 (2026-12-29)

- Fix: Mac: Beim Beenden oder Abschalten einer Extension laufen auch Programme nicht mehr weiter, die sie genau in diesem Moment startet.

## 2.5.1 (2026-12-29)

- Fix: Mac: Stürzt eine Extension ab, laufen die von ihr gestarteten Programme nicht mehr im Hintergrund weiter.

## 2.5.0 (2026-12-29)

- Feature: Unter Windows findet Kadrell neue Versionen jetzt selbst und installiert sie auf Klick. Laufende Sessions bleiben dabei offen, die neue Version startet mit dem nächsten Neustart.

## 2.4.3 (2026-12-29)

- Fix: Mac: Wird eine Extension gestoppt oder abgeschaltet, während sie gerade Programme startet, laufen diese nicht mehr im Hintergrund weiter.

## 2.4.2 (2026-12-29)

- Fix: Auch im Gruppen-Dialog und beim Startordner in den Einstellungen finden abgekürzte Pfade versteckte Ordner, wenn du den Punkt mittippst, zum Beispiel `~/.config/kad`.

## 2.4.1 (2026-12-29)

- Fix: Im Dialog für neue Sessions finden abgekürzte Pfade auch versteckte Ordner, wenn du den Punkt mittippst, zum Beispiel `~/.config/kad`.

## 2.4.0 (2026-12-29)

- Feature: Kadrell legt auch den Verlauf der Nutzung im Claude-Ordner ab, ohne Zugangsdaten und E-Mail-Adressen, damit sich die Verläufe mehrerer Geräte zusammenführen lassen.

## 2.3.0 (2026-12-29)

- Feature: Das Konto-Menü zeigt auch die Codex-Accounts deiner anderen Geräte, mit „Codex“ davor.
- Feature: Kadrell gibt neben den Claude-Accounts auch die Nutzung deines angemeldeten Codex-Accounts an andere Geräte weiter, ohne Zugangsdaten und E-Mail-Adresse.

## 2.2.2 (2026-12-29)

- Fix: Unter Windows geht das Schließen von Kacheln und das Beenden der App auf ausgelasteten Rechnern deutlich schneller.

## 2.2.1 (2026-12-29)

- Fix: Das Konto-Menü zeigt die Nutzung jedes Accounts vollständig, auch Reset und Alter der Messung werden nicht mehr abgeschnitten.

## 2.2.0 (2026-12-29)

- Feature: Das Konto-Menü zeigt auch die Accounts und Stände deiner anderen Geräte, wenn ein Abgleich sie mitbringt.
- Feature: Kadrell legt die Nutzung deiner Accounts nach jeder Messung im Claude-Ordner ab, ohne Zugangsdaten und E-Mail-Adressen, damit andere Geräte sie anzeigen können.

## 2.1.6 (2026-12-28)

- Fix: Mehrere im Explorer kopierte Dateien landen beim Einsetzen als einzelne Pfade in der Kachel statt zusammengeklebt.

## 2.1.5 (2026-12-28)

- Fix: Unter Windows finden Claude-Kacheln Git Bash wieder, wenn `CLAUDE_CODE_GIT_BASH_PATH` gesetzt ist. Vorher scheiterten Hooks mit „ParserError“.

## 2.1.4 (2026-12-24)

- Fix: ⌘M legt das Fenster auf dem Mac wieder im Dock ab.

## 2.1.3 (2026-12-22)

- Fix: Lässt sich eine Session nicht starten, zeigt die Kachel jetzt den Grund statt leer zu bleiben, und `kadrell new` meldet den Fehler.

## 2.1.2 (2026-12-22)

- Fix: Mit sehr vielen Sessions auf dem Mac scheitern neue Sessions nicht mehr mit „Too many open files“.
- Fix: „Start fehlgeschlagen“ verschwindet aus der oberen Leiste, sobald die Session doch läuft oder entfernt ist.

## 2.1.1 (2026-12-22)

- Fix: Beim Schließen einer Kachel endet der Prozess dahinter jetzt sicher, auch wenn er nicht reagiert. Vorher konnten solche Prozesse unsichtbar weiterlaufen und Speicher belegen.

## 2.1.0 (2026-12-21)

- Änderung: Statuspunkt und Symbol sind eins. Jede Session zeigt in Baum, Kachel und Suche das Symbol von Claude, Codex, Pi oder Terminal in der Farbe ihres Status.

## 2.0.1 (2026-12-21)

- Fix: Mit Hintergrundbild bleibt zwischen Baum und Kacheln kein heller Strich mehr offen, auch nicht an den Seitenleisten der Extensions.
- Fix: Die Linie unter der oberen Leiste läuft sauber in die runde Ecke der Arbeitsfläche, statt davor abzubrechen.

## 2.0.0 (2026-12-21)

- Änderung: Kadrell ist neu gebaut. Dieselbe App läuft jetzt auf dem Mac und unter Windows (dort noch ohne Download), Aussehen und Bedienung bleiben gleich. Sessions, Gruppen, Konten und Einstellungen übernimmt sie beim ersten Start.
- Feature: Codex läuft als dritter Agent neben Claude und Pi. „Starten mit“ in „Neue Session“ bietet es an, sobald Codex installiert ist, in Skripten geht `kadrell new --codex`. Modell, Effort und Startmodus stehen in den Einstellungen unter Agenten.
- Feature: Die Einstellungen sind in sechs Tabs aufgeteilt: Allgemein, Agenten, Konten, Darstellung, Lokale Modelle und Tastenkürzel. 1 bis 6, ←/→ oder Strg+Tab wechselt, `/` sucht über alle Tabs.
- Feature: `kadrell kill-server` beendet Kadrell samt allen Sessions von der Kommandozeile aus, wie bei tmux.

## 1.90.0 (2026-12-04)

- Feature: Die Limit-Charts der Statistik zeigen den Tagesplan als rote Stufenlinie: wie viel vom 7-Tage-Limit man an jedem Tag seit dem Reset bei gleichmäßiger Nutzung verbraucht haben dürfte (14 %, 28 %, … 100 %).

## 1.89.1 (2026-11-22)

- Fix: Kadrell stürzt nicht mehr ab, wenn mehrere Aktualisierungen der Session-Liste gleichzeitig anlaufen, etwa beim Zurückwechseln zu Kadrell. Nachrichten werden dabei auch nicht mehr doppelt gezählt.

## 1.89.0 (2026-11-18)

- Feature: Erste Vorabversion für Windows, noch nicht zum Download. Sie zeigt alle Claude-Code-Sessions in einem Terminalfenster, links der Baum mit Status, rechts die gewählte Session, bedient wie tmux. Sie versteht dieselben Kommandozeilenbefehle wie die Mac-App, damit Skripte auf beiden Systemen laufen.

## 1.88.0 (2026-11-09)

- Feature: `kadrell new` kennt `--model` und `--effort`. Die neue Claude-Session startet damit mit dem gewünschten Modell (Alias wie `opus` oder Id wie `claude-opus-5-5`) und Effort (`low` bis `max`), ohne die Einstellung zu ändern. Das gilt auch mit `--resume` und bleibt nach einem Neustart der Session erhalten. Mit `--pi` oder `--host` gibt es eine Fehlermeldung. Ohne die Optionen bleibt alles wie bisher.

## 1.87.2 (2026-11-09)

- Fix: Nach einem Kontowechsel zeigt die Nutzungsanzeige oben sofort den letzten Stand des neuen Kontos statt der Zahlen des alten. Das gilt auch bei automatischem Wechsel.
- Fix: Meldet der Nutzungsdienst „zu viele Anfragen“, wartet Kadrell jetzt die genannte Zeit vollständig ab, statt nach höchstens 15 Minuten erneut zu fragen. Ein Messwert, der erst nach einem Kontowechsel ankommt, landet nicht mehr beim falschen Konto.

## 1.87.1 (2026-11-08)

- Änderung: Der Titel, den das lokale Modell neuen Sessions gibt, nennt nur noch das Thema und wiederholt nicht mehr den Projektnamen, den die Gruppe in der Seitenleiste schon zeigt.

## 1.87.0 (2026-11-08)

- Feature: Die Hilfe (⌥F1) lässt sich genauso durchsuchen: `/` öffnet ein Suchfeld, die Kürzel und Erklärungen filtern sich beim Tippen, Esc beendet die Suche und schließt danach die Hilfe.

## 1.86.0 (2026-11-08)

- Feature: In den Einstellungen (⌘,) öffnet `/` ein Suchfeld. Die Einstellungen filtern sich beim Tippen nach Titel und Abschnitt, ⏎ springt zum ersten Treffer, Esc beendet die Suche. In einem Textfeld bleibt `/` ein normales Zeichen.

## 1.85.3 (2026-11-08)

- Fix: Nach ⌘Q startet Kadrell nicht mehr von selbst wieder. Ein Aufruf der Kommandozeile (Skript, Statusleiste, Claude-Session) öffnet die App zehn Minuten lang nicht neu, wenn du sie gerade beendet hast. Selbst öffnen geht jederzeit, ebenso der Neustart-Befehl.

## 1.85.2 (2026-11-08)

- Fix: Ein Klick auf einen Bild-, PDF- oder anderen Binärpfad im Terminal öffnet die Datei in der Standard-App von macOS statt im eingestellten Editor. Text und Ordner gehen weiter in den Editor.

## 1.85.1 (2026-11-08)

- Fix: Neue Session (⌘N) zeigt keine Ordner mehr, die es nicht mehr gibt. Die Liste wird beim Öffnen gegen die Platte geprüft, auch Gruppen mit gelöschtem Ordner fehlen dort.

## 1.85.0 (2026-11-06)

- Feature: Neue Claude-Sessions bekommen nach dem ersten Prompt einen kurzen Titel von einem lokalen Modell (Ollama). Einschalten unter „Modelle für Funktionen“ (⌘,) bei „Sessiontitel“, Kadrell bietet dort `qwen3:1.7b` zum Laden an und startet Ollama bei Bedarf selbst. Ein eigener Name (F2) geht weiter vor.

## 1.84.1 (2026-11-06)

- Fix: Relative Pfade im Terminal (z. B. `docs/readme.md`) lassen sich anklicken und öffnen sich ab dem Ordner der Session. Ist ein Editor eingestellt, öffnet er sie, sonst die Standard-App.

## 1.84.0 (2026-11-04)

- Feature: Erweiterungen können die Auslastung des Hauptspeichers (RAM) in die Statusleiste unten schreiben, wie die Aktivitätsanzeige misst.

## 1.83.0 (2026-11-04)

- Feature: Mit ⌘⌥N (oder Datei › Neue Gruppe) legst du eine leere Gruppe mit Name, Ordner und Farbe an. Sie bleibt auch ohne Session stehen.
- Feature: Neue Session (⌘N) bietet an, einen noch nicht vorhandenen Ordner anzulegen, und startet die Session gleich darin.

## 1.82.0 (2026-11-04)

- Feature: Das Kontomenü zeigt bei jedem Limit, bis wann es läuft, in deiner Zeitzone (heute nur die Uhrzeit, sonst mit Wochentag).
- Feature: 5-Stunden-Limit, 7-Tage-Limit und Fable-Kontingent lassen sich in den Einstellungen unter Konten einzeln aus der Leiste nehmen.
- Fix: Der Plan eines Kontos kommt jetzt von Anthropic statt aus dem Login. Wer nach dem Anmelden auf Ultra gewechselt hat, sieht Ultra statt Max, und das 5-Stunden-Limit verschwindet.

## 1.81.0 (2026-11-04)

- Feature: Pi-Sessions können mit dem Standardmodell starten, das in Pi selbst eingestellt ist (Einstellungen › Modelle für Funktionen › Pi-Sessions › „Standard von Pi“), zum Beispiel ein Modell über Olla.

## 1.80.1 (2026-11-03)

- Fix: Pi-Sessions brechen nicht mehr mit „node: No such file or directory“ ab, wenn Kadrell aus dem Dock oder Finder gestartet wurde.

## 1.80.0 (2026-11-03)

- Feature: Neue Sessions fragen vor dem Start, ob Claude oder Pi laufen soll. Der zuletzt gewählte steht oben, ⏎ startet ihn, ↑↓ oder Tippen wählt den anderen. Gilt für ⌘N, ⌘⏎, die Kontextmenüs, Ordner im Baum und den Schnellstart. Ohne eingerichtetes Pi startet Claude wie bisher sofort.
- Entfernt: Tab im Schnellstart schaltet nicht mehr zwischen Claude und Pi um, das übernimmt die neue Auswahl.

## 1.79.0 (2026-11-03)

- Änderung: Hilfe, Umbenennen, Statistik und Extensions liegen jetzt auf ⌥F1, ⌥F2, ⌥F3 und ⌥F4. Die F-Tasten ohne ⌥ gehen an das Programm im Terminal, etwa htop über ssh.
- Feature: Die Kürzel für Hilfe, Statistik und Extensions lassen sich in den Einstellungen selbst belegen, auch wieder auf die blanken F-Tasten.

## 1.78.0 (2026-11-03)

- Feature: Die Statistik zeigt jeden Tagesbeginn als Linie in den Charts, in 24 Stunden und 30 Tagen mit Datum daran.
- Feature: Die Limit-Linien laufen jetzt über den ganzen Zeitraum. Wo nichts gemessen wurde, ist die Linie gestrichelt.
- Feature: In der Statistik lassen sich Projekte filtern: ↑/↓ wählt ein Projekt, Leertaste oder Klick zeigt nur die gewählten im Chart, ⌫ zeigt wieder alle.
- Feature: Die Projektliste der Statistik zeigt alle Projekte und sortiert mit s nach Anzahl, Name oder letzter Aktivität.

## 1.77.1 (2026-11-03)

- Änderung: Sessions in der Seitenleiste sind nicht mehr eingerückt, Statuspunkt und Titel stehen ganz links unter dem Gruppenpfeil.

## 1.77.0 (2026-11-02)

- Feature: Die Statistik (F3) füllt jetzt das Fenster und zeigt die Limits aller Accounts im Zeitverlauf: 5 Stunden, 7 Tage und Fable, je Account ein Chart.
- Feature: Die Statistik zeigt alle Prompts als Balken über die Zeit, nach Projekt gestapelt, mit Liste der Projekte. Auch ältere Prompts und Sessions außerhalb von Kadrell zählen mit.
- Feature: In der Statistik wählen 1 bis 4 oder die Pfeiltasten den Zeitraum: 24 Stunden, 7 Tage, 30 Tage oder 1 Jahr.

## 1.76.0 (2026-10-31)

- Feature: Verlaufssuche (⌘⇧H oder `#` in der Suche): findet jede frühere Claude-Session über ihren Titel und deine eigenen Prompts, auch längst beendete. ⏎ setzt sie in ihrem Ordner fort oder springt zu ihr, wenn sie schon läuft.

## 1.75.0 (2026-10-31)

- Feature: Pi-Sessions: Im Schnellstart (⌘⇧I) wechselt Tab zwischen Claude und Pi mit einem lokalen Modell. Das Modell wählst du unter Einstellungen › Modelle für Funktionen › Pi-Sessions, die Wahl bleibt für den nächsten Schnellstart.
- Feature: Pi-Sessions zeigen wie Claude-Sessions, ob sie arbeiten, warten oder fertig sind, und setzen nach einem Neustart dieselbe Konversation fort. Kadrell richtet dafür eine kleine Pi-Erweiterung selbst ein.
- Feature: `kadrell new --pi` startet eine Pi-Session von der Kommandozeile.

## 1.74.0 (2026-10-31)

- Änderung: Der automatische Kontowechsel verteilt jetzt durchgehend nach Wochentempo: aktiv ist das Konto, das gemessen an seinem Tagesbudget am meisten Luft hat, nicht erst kurz vor der Sperre. Die Einstellung heißt „Nach Wochentempo verteilen“.
- Änderung: Ultra-Konten (vorher Max 20x) haben seit dem 30.10.2026 kein 5-Stunden-Limit mehr: Kadrell blendet dort den 5h-Wert aus und wechselt deswegen nicht mehr.
- Änderung: Konten zeigen ihren Plan unter dem neuen Namen (Ultra, Max, Pro).
- Fix: Testinstanzen mit temporärem Profil wechseln das Claude-Konto nicht mehr automatisch.

## 1.73.0 (2026-10-31)

- Feature: Schnellstart (⌘⇧I): Idee eintippen, Kadrell erkennt das Projekt und startet dort eine Session mit der Idee als erstem Prompt, auf Wunsch mit Hilfe eines lokalen Modells.
- Feature: Lokale Modelle über Ollama und llama.cpp: installierte Modelle sehen, bei Ollama laden mit Fortschritt und auf ollama.com suchen, Modelle löschen.
- Feature: Einstellungen „Modelle für Funktionen“: je Funktion an/aus und Modellwahl aus den installierten Modellen.
- Feature: Statusleiste unten im Fenster, die Extensions befüllen können; ohne Einträge bleibt sie unsichtbar.
- Feature: Einträge der Statusleisten mit Aktion lassen sich über die Kommandopalette (⌘P, dann >) auslösen.
- Feature: Extensions können CPU-Last je Kern und Plattenbelegung abfragen, ohne Hilfsprozesse.
- Feature: Extension-Einstellungen können jetzt Zahlenfelder und Auswahlmenüs haben.
- Feature: Extensions bekommen einen Sprachwechsel sofort mit, ohne Neustart.
- Feature: Kadrell kann Extensions zum Testen aus einem anderen Ordner laden, ohne die installierten anzufassen.
- Feature: Sessions lassen sich im Baum per Ziehen auf eine andere Gruppe verschieben, auch per Rechtsklick „Verschieben nach“ und in der Suche. Sie behalten ihren Ordner und laufen weiter.
- Feature: Gruppen haben ein Kontextmenü (Rechtsklick auf die Gruppenzeile): neue Session oder Terminal darin, alle zeigen, bearbeiten, Favorit, Ordner kopieren, im Finder oder Editor öffnen, schließen.
- Feature: Beim Bearbeiten einer Gruppe lässt sich jetzt auch ihr Ordner ändern. Laufende Sessions bleiben, wo sie sind, neue starten im neuen Ordner.
- Änderung: Die Einstellungen sind fast so breit wie das Fenster, verteilen sich auf zwei Spalten und fahren beim Öffnen von oben herein.
- Änderung: Arbeitende Sessions zeigen im Baum, in Kachelköpfen und Stack-Zeilen einen ruhig atmenden Punkt statt der Strich-Anzeige; bei „Bewegung reduzieren“ steht er still.
- Änderung: ⌃⏎ öffnet im Baum kein Kontextmenü mehr, sondern geht an die Session, weil Claude Code die Taste selbst verlangt. Das Kontextmenü bleibt auf ⇧F10.
- Fix: Die Arbeitsanzeige einer Session geht nach einem Abbruch in Claude (Esc, ⌃C) zuverlässig auf „fertig“ zurück.
- Fix: Nach einer erteilten oder abgelehnten Freigabe zeigt die Session wieder den richtigen Zustand statt weiter „wartet“.
- Fix: Dialoge, Einstellungen und die Suche passen Größe und Lage sofort an, wenn das Fenster größer, kleiner oder verschoben wird.

## 1.72.0 (2026-10-23)

- Änderung: Dialoge, Einstellungen, Hilfe (F1), Statistik (F3), Extensions (F4) und die Suche (⌘P) sind neu gestaltet: erhabene Fläche mit runden Ecken und feinen Fugen, Knöpfe als Tasten, Eingabefelder eingelassen, die Auswahl in Listen als Rahmen.
- Änderung: Die rechte Seitenleiste zeigt ihre Tabs als Tasten und ihre Abschnitte mit gesperrten Überschriften.
- Fix: Links, Überschriften und Fehlermeldungen in Dialogen sind auch in hellen Farbschemata, Nord und Solarized gut lesbar.
- Änderung: Kacheln und Stack-Zeilen sind neu gestaltet: neutrale Köpfe mit kleinem Farbpunkt der Gruppe statt eingefärbter Flächen, feine Fugen zwischen den Kacheln und unter den Köpfen. Die fokussierte Kachel hat einen kräftigen Rahmen in Schriftfarbe.
- Änderung: Arbeitende Sessions zeigen auch in Kachelköpfen und Stack-Zeilen die Strich-Anzeige statt eines pulsierenden Punkts.
- Änderung: Wartet eine Session oder hat sie einen Fehler, während im Hintergrund noch ein Kommando läuft, zeigt ihr Punkt weiter die Warte- bzw. Fehlerfarbe, und VoiceOver sagt „wartet“ bzw. „Fehler“.
- Änderung: Fährt die Maus über eine Kachel, ändert sich ihr Rand nicht mehr.
- Fix: Wer direkt nach dem Start mit ⌘N eine Session anlegt, bevor Kadrell Claude Code gefunden hat, bringt die App nicht mehr zum Absturz: der Dialog bleibt offen, bis Claude Code gefunden ist.
- Fix: Seitlich gescrollte Kacheln und die erste Stack-Zeile folgen der runden Ecke der Arbeitsfläche, statt abgeschnitten zu werden.
- Fix: Bei Kachel-Deckkraft unter 100 % zeigt die runde Ecke keinen deckenden Streifen mehr.
- Fix: Die Striche der Arbeits-Anzeige stehen bei jeder UI-Größe gleichmäßig weit auseinander.
- Fix: Das Layout-Symbol in der Leiste ist so groß wie die Schrift der übrigen Tasten.

## 1.71.0 (2026-10-22)

- Änderung: Der Baum ist neu gestaltet: Gruppen stehen als ruhige Überschriften mit kleinem Farbpunkt da, die gezeigte Session hat einen Rahmen, arbeitende Sessions zeigen eine Strich-Anzeige statt eines pulsierenden Punkts.
- Änderung: Baum, Arbeitsfläche und Seitenleisten sind durch feine Fugen getrennt, die Arbeitsfläche hat oben links eine runde Ecke.
- Entfernt: Das Baum-Design „Getönte Gruppen“. Wer es benutzt hat, sieht jetzt „Klassisch“.

## 1.70.0 (2026-10-22)

- Feature: Neues Farbschema „Instrument“ (dunkel und hell), Standard für neue Installationen.
- Änderung: Die Leiste oben ist neu gestaltet: Schalter als Tasten, Trennungen als feine Fugen, rechts ein Status-Display mit Klartext („2 ARBEITEN · 1 WARTET“) und Uhr.
- Entfernt: Die Anzeige von Gruppe und Session in der Mitte der Leiste.

## 1.69.0 (2026-10-16)

- Fix: Der automatische Account-Wechsel fragt das Ziel vorher live ab und wechselt nicht mehr auf einen Account, der in Wirklichkeit schon am Limit ist.
- Feature: Nicht aktive Accounts werden alle 20 Minuten im Hintergrund abgefragt. Das Account-Menü zeigt damit auch deren aktuellen Stand, etwa wenn sie gerade auf einem anderen Rechner laufen.
- Feature: Ist die angezeigte Nutzung älter als 10 Minuten (etwa weil der Server Anfragen drosselt), steht sie grau in der Leiste, der Tooltip nennt das Alter.
- Änderung: Die Nutzung des aktiven Accounts wird alle 5 statt alle 3 Minuten abgefragt.
- Fix: Mit mehreren Fenstern zeigt jetzt jedes Fenster den aktuellen Nutzungsstand, nicht nur das zuletzt aktive.

## 1.68.1 (2026-10-12)

- Fix: Remote-Kacheln zu Hosts ohne tmux (auch Windows mit PowerShell) öffnen jetzt die normale Shell des Hosts, statt mit einer Fehlermeldung sofort zu schließen.
- Änderung: Die Extensions für SSH, Git und Jira liegen jetzt in eigenen GitHub-Repos und lassen sich über die Extension-Suche (F4) installieren.

## 1.68.0 (2026-10-12)

- Feature: Extensions können ihr Panel jetzt auch in einem Dock links unter dem Baum zeigen, nicht nur rechts. Die SSH-Extension nutzt das und listet die Hosts aus ~/.ssh/config links.
- Feature: Beim Öffnen einer Remote-Kachel über die Fernsteuerung lässt sich die tmux-Session angeben (`kadrell new --host <Host> --tmux <Session>`).
- Fix: Die rechte Sidebar klappt beim Ausblenden (⌘⌥B) jetzt vollständig weg. Vorher blieb rechts eine leere Spalte stehen, die Arbeitsfläche wurde nicht breiter.
- Fix: Im Extensions-Dialog hat die Warnung vor dem ersten Einschalten jetzt Abstand zur Liste, statt direkt daran zu kleben.

## 1.67.1 (2026-10-10)

- Fix: Die SSH-Hosts aus `~/.ssh/config` erscheinen wieder in der SSH-Extension, auch die über `Include` eingebundenen. Remote-Sessions lassen sich zudem per Kommandozeile öffnen (`kadrell ssh-hosts`, `kadrell new --host <host>`).

## 1.67.0 (2026-10-09)

- Feature: Kadrell lässt sich jetzt ohne manuelles Beenden neu starten: über das Menü „Kadrell neu starten", die Palette-Suche „Neu starten" oder ein in den Einstellungen belegbares Kürzel. Die laufenden Sessions kommen danach automatisch wieder.

## 1.66.1 (2026-10-09)

- Feature: Extensions können ihre Texte jetzt in der eingestellten Sprache (Deutsch oder Englisch) anzeigen.

## 1.66.0 (2026-10-09)

- Feature: Der Neue-Session-Dialog (⌘N) kann jetzt Einträge von Extensions anbieten, zum Beispiel entfernte Repositories zum Klonen. Die Auswahl übernimmt die jeweilige Extension.

## 1.65.2 (2026-10-06)

- Fix: Dateipfade in der Ausgabe lassen sich jetzt auch anklicken, wenn direkt ein Satzpunkt dahinter steht. Der Punkt gehört nicht mehr zum Link.
- Fix: Das Kürzel zum Ausblenden der fokussierten Kachel liegt jetzt auf ⌥Esc und funktioniert wieder. Die alte Belegung ⌘Esc wurde von macOS abgefangen und hat nie ausgelöst.

## 1.65.1 (2026-10-06)

- Fix: Extensions laufen sicherer und sauberer: von Extensions gestartete Programme werden vollständig beendet, Netzwerkzugriffe gehen nur noch über http/https, und eine Extension kann Kadrell nicht mehr selbst beenden.

## 1.65.0 (2026-10-05)

- Feature: Extensions lassen sich jetzt direkt in Kadrell finden und installieren. Im Extensions-Dialog (F4) unter „Entdecken" nach öffentlichen GitHub-Extensions suchen und mit einem Klick installieren oder aktualisieren.
- Feature: Vor dem ersten Einschalten einer Extension fragt Kadrell einmal nach, weil Extensions fremden Code ohne Sandbox mit deinen Rechten ausführen.

## 1.64.0 (2026-10-04)

- Feature: Extensions in Lua erweitern Kadrell um eigene Funktionen, an- und abschaltbar im neuen Extensions-Dialog (F4).
- Feature: Rechte Seitenleiste für Inhalte aus Extensions, Fokus mit ⌘3, ein- und ausblenden mit ⌘⌥B.
- Feature: Extensions können eigene Einträge in der Statusleiste zeigen.
- Feature: Anleitung für eigene Extensions unter kadrell.malura.de/extensions.

## 1.63.0 (2026-10-04)

- Feature: Claude-Sessions starten jetzt im Fullscreen-Modus. Dadurch wiederholt sich der Text beim Scrollen durch eine lange Session nicht mehr. In den Einstellungen unter Claude abschaltbar.

## 1.62.0 (2026-10-03)

- Feature: In den Einstellungen lässt sich jetzt festlegen, wie das Kadrell-Symbol in der Menüleiste erscheint: mit Symbol und Text, nur als Symbol (spart Platz) oder ganz aus.
- Fix: Beim Ausblenden der Seitenleiste mit ⌘B bleibt keine vertikale Linie mehr am Rand stehen.
- Änderung: Die ausgeblendete Seitenleiste lässt sich nicht mehr mit der Maus wieder herausziehen; sie kommt nur noch über ⌘B zurück, und zwar auf ihrer vorherigen Breite.

## 1.60.3 (2026-10-03)

- Fix: Das Fenster „Neue Session" hat jetzt eine feste Höhe und scrollt, statt beim Tippen je nach Anzahl der Treffer in der Größe zu springen.

## 1.60.2 (2026-10-02)

- Fix: Absturz behoben, der auftreten konnte, wenn man eine Session per ⌘W schloss, während der Mauszeiger über der Seitenleiste stand. Die Seitenleiste merkte sich die überfahrene Zeile und griff nach dem Schließen noch auf die bereits entfernte Zeile zu.

## 1.60.1 (2026-10-02)

- Fix: Kadrell startet jetzt auch dann, wenn ein anderes Programm (z. B. DDEV/mutagen, ein Backup- oder Sync-Dienst) die Profil-Sperrdatei offen hält. Vorher konnte Kadrell sich dadurch beim Start sofort wieder beenden.

## 1.60.0 (2026-09-30)

- Feature: Neue Einstellung „Bei zu schnellem 7-Tage-Verbrauch wechseln". Ist sie an, wechselt Kadrell schon dann auf einen entspannteren Account, wenn dein Wochenverbrauch zu schnell steigt und ein früher Lockout droht, nicht erst beim Erreichen der Auslastungsschwelle. Default aus.

## 1.59.0 (2026-09-24)

- Änderung: Die Omni-Suche (⌘P) bündelt Treffer jetzt nach Gruppe wie die Seitenleiste: passt ein Gruppenname, siehst du die Gruppe als Überschrift und alle ihre Sessions eingerückt darunter, sonst nur die passenden Sessions je Gruppe. So kommst du schneller auf die gesuchten Sessions.
- Änderung: Die normale Suche prüft jetzt nur noch Session-Titel und Pfad, nicht mehr den Terminal-Inhalt. Dadurch tauchen keine fremden Sessions mehr auf, nur weil ihr Verlauf zufällig die Buchstaben enthält. Der Terminal-Inhalt bleibt über die „/"-Suche durchsuchbar.
- Fix: Nach dem Schließen der Omni-Suche mit Esc bekommt das zuletzt fokussierte Terminal die Tastatur wieder, ohne dass du erst hineinklicken musst.

## 1.58.1 (2026-09-23)

- Änderung: Der Wochen-Plan (die Vergleichslinie fürs 7-Tage-Limit) rechnet jetzt tageweise hoch: gleich nach dem Reset steht dir Tag 1 (rund 14 %) komplett zur Verfügung, jeder weitere Tag gibt rund 14 % mehr frei, bis am siebten Tag 100 %. Vorher stieg die Linie sekündlich und stand direkt nach dem Reset auf 0 %, wodurch jede Nutzung sofort als „über Plan" galt (gelbe/rote Anzeige und Warnung).

## 1.58.0 (2026-09-23)

- Feature: Der automatische Account-Wechsel bevorzugt jetzt den Account mit dem meisten 7-Tage-Spielraum (statt einfach dem leersten), damit dein Wochenlimit gleichmäßiger über die Woche reicht. Konten mit vollem 5-Stunden-Fenster werden dabei übersprungen.
- Feature: Warnung, wenn dein 7-Tage-Limit schneller vollläuft als der gleichmäßige Wochenplan erlaubt, samt Prognose, wann du bei dem Tempo gesperrt wärst. Blockiert nicht, nur ein Hinweis, abschaltbar in den Einstellungen.

## 1.57.0 (2026-09-23)

- Feature: Neues Layout „Reihe": alle Sessions liegen gleich breit nebeneinander in einer Reihe, ohne Scrollen.
- Feature: Das Layout „Scrollen" hat jetzt wie das Grid einen Spaltenregler in der Leiste, der einstellt, wie viele Spalten gleichzeitig sichtbar sind.

## 1.56.3 (2026-09-22)

- Fix: Ein normaler Klick auf eine bereits ausgewählte Session wählt jetzt nur noch diese eine aus, statt sie aus der Mehrfachauswahl herauszunehmen. Einzelne Sessions an- und abwählen geht weiterhin mit ⌘-Klick.

## 1.56.2 (2026-09-21)

- Fix: Eine Kachel, die schon sichtbar auf der Arbeitsfläche liegt, bekommt keine Marke „neu" mehr, wenn sie fertig wird.

## 1.56.1 (2026-09-21)

- Feature: Haiku steht in den Einstellungen jetzt als weiteres Modell zur Auswahl.

## 1.56.0 (2026-09-19)

- Änderung: Das Hintergrundbild füllt jetzt Baum und Arbeitsfläche zusammen, ohne Balken. Der Baum folgt der Deckkraft der Kacheln, unter 100 % scheint das Bild auch dort durch.
- Fix: Bei Deckkraft unter 100 % ist der Terminalgrund jetzt genauso durchsichtig wie der Rand um das Terminal, statt heller oder dunkler abzustechen. Vorher wirkten besonders helle Farbschemata kaum durchsichtig.
- Fix: In den Einstellungen wirken Farbschema und UI-Größe sofort im Dialog, vorher zeigte er erst bei der nächsten Änderung den vorigen Stand.
- Fix: Nach dem Ausblenden des Baums mit ⌘B bleibt keine senkrechte Linie mehr an der Stelle des Trenners stehen.

## 1.55.2 (2026-09-18)

- Änderung: Im Dialog „Gruppe bearbeiten" stehen die Farbpaletten jetzt immer offen, statt sich erst auf Klick aufzuklappen.
- Entfernt: Die eigene Farbauswahl (Custom) im Gruppen-Dialog ist weg, die Paletten reichen.

## 1.55.1 (2026-09-18)

- Entfernt: Der einmalige Hinweis „⌘⏎ startet eine zweite Session im selben Ordner" nach der ersten Session erscheint nicht mehr.

## 1.55.0 (2026-09-18)

- Feature: Neben dem Kreis-Knopf hat jede Kachel jetzt einen Quadrat-Knopf, der sie auf die ganze Arbeitsfläche zoomt (wie ⌥Z). Im Zoom wird der Knopf zum Minus und verkleinert wieder.

## 1.54.0 (2026-09-18)

- Feature: Jede Kachel hat oben rechts jetzt einen Kreis-Knopf, der sie aus der Ansicht nimmt, ohne die Session zu beenden. Die Session läuft weiter und lässt sich jederzeit wieder einblenden.

## 1.53.1 (2026-09-18)

- Fix: Eine Session, die gerade sichtbar auf der Arbeitsfläche liegt, bekommt kein „NEU" mehr in der Seitenleiste, auch wenn sie nicht die fokussierte Kachel ist. Holt man eine bereits als neu markierte Session in den Blick, verschwindet die Marke.

## 1.53.0 (2026-09-18)

- Feature: Nach einem automatischen Account-Wechsel bei erreichtem Limit erscheint jetzt eine Meldung, welcher Account gerade aktiv ist. Sie lässt sich mit „Nicht mehr anzeigen" dauerhaft abschalten und in den Einstellungen wieder einschalten.

## 1.52.4 (2026-09-18)

- Fix: Eine fertige Session bleibt jetzt auf „untätig" und kippt nicht mehr nach etwa einer Minute Nichtstun fälschlich auf „wartet" (Sanduhr).

## 1.52.3 (2026-09-18)

- Feature: Fährt man mit der Maus über die Nutzungswerte (5 h, 7 Tage, Fable) in der Leiste, zeigt der Tooltip jetzt zusätzlich, wann das Fenster zurücksetzt (Uhrzeit und in wie lange).

## 1.52.2 (2026-09-18)

- Fix: In den gefüllten Pillen der oberen Leiste (wartende und fertige Sessions, aktiver Account) sitzt der Text jetzt waagerecht mittig statt leicht nach rechts gerückt.

## 1.52.1 (2026-09-18)

- Änderung: Der automatische Wechsel merkt sich jetzt auch, wann die Fenster (5 h, 7 Tage) je Account zurücksetzen. Sind beide Accounts voll, wechselt Kadrell auf den, dessen Fenster inzwischen wieder frei ist, sobald der reguläre Abgleich das erkennt. Im Konto-Menü steht bei so einem Account „5h frei“ statt des alten Prozentwerts.

## 1.52.0 (2026-09-18)

- Feature: Das Konto-Menü in der Leiste zeigt zu jedem Account seinen letzten bekannten Verbrauch (5 h und 7 Tage) samt Alter, damit du vor dem Wechsel siehst, wo noch Platz ist.
- Änderung: Der automatische Wechsel geht auf den Account mit dem meisten Rest und nur, wenn der spürbar leerer ist. Sind zwei Accounts ähnlich voll, bleibt es stehen, statt alle paar Minuten hin und her zu springen.
- Fix: „Angemeldeten Account hinzufügen“ verschwindet, sobald der gerade angemeldete Account schon in der Liste steht.

## 1.51.1 (2026-09-18)

- Fix: Der aktive Account in der oberen Leiste wird nicht mehr mitten in der Adresse abgeschnitten.
- Änderung: Nach einem Kontowechsel holt Kadrell die Nutzungswerte sofort neu, statt bis zur nächsten regulären Abfrage zu warten.

## 1.51.0 (2026-09-18)

- Feature: Mehrere Claude-Accounts in einem Fenster. In den Einstellungen unter „Konten“ den gerade angemeldeten Account hinzufügen, danach über die Konto-Pille rechts in der Leiste oder per ⌘P zwischen den Accounts wechseln, ohne neues Login. Alle Sessions laufen auf dem gewählten Account.
- Feature: Optionaler automatischer Wechsel. Auf Wunsch springt Kadrell selbst auf einen anderen Account, sobald der aktive sein 5-Stunden- oder 7-Tage-Kontingent fast aufgebraucht hat.

## 1.50.3 (2026-09-18)

- Fix: Im Suchfeld (⌘N) und in den Pfadfeldern der Einstellungen sitzt der Text jetzt senkrecht mittig im Feld statt am oberen Rand, und der Platzhalter erscheint nur noch einmal statt doppelt.

## 1.50.1 (2026-09-18)

- Fix: In der oberen Leiste stehen alle Texte jetzt sauber senkrecht mittig und auf einer Linie, statt leicht nach oben verrutscht.

## 1.50.0 (2026-09-17)

- Feature: Vor dem 7-Tage-Wert in der Leiste steht jetzt der Plan-Stand: so viel dürfte zu dieser Stunde der Woche verbraucht sein. Der eigene Wert ist grün, solange er darunter liegt, gelb kurz davor, rot sobald er darüber ist.
- Fix: Die Kurzinfos der Nutzungsanzeige blieben auf Englisch deutsch.

## 1.49.0 (2026-09-17)

- Feature: Läuft in einer Session noch ein Hintergrund-Kommando, während Claude schon wieder wartet, pulsiert ihr Punkt blau statt still zu stehen. Gilt im Baum, in der Kachelleiste und in der Stapel-Ansicht.

## 1.48.1 (2026-09-17)

- Fix: In den Eingabefeldern steht der Text jetzt senkrecht mittig statt am oberen Rand.
- Änderung: Die Pfadzeilen in den Einstellungen sind genauso hoch wie die Auswahlfelder daneben.

## 1.48.0 (2026-09-17)

- Feature: Claude-Sessions melden Status, Titel, erste Eingabe und letzte Antwort per Hook an Kadrell, automatisch für jeden gestarteten Prozess. Kadrell liest deren Dateien nicht mehr im Sekundentakt.
- Feature: `kadrell status` meldet den Zustand einer Session von außen, `kadrell hook claude` ist der Hook dazu.
- Feature: F3 zeigt eine Statistik: geschickte Nachrichten, geöffnete Sessions und Terminals, Kachelwechsel und der Rekord gleichzeitig offener Sessions. Auch über das Kadrell-Menü und die Suche (⌘P).

## 1.47.0 (2026-09-17)

- Feature: Mittelklick auf eine Session im Baum schließt sie, auf eine Gruppe die ganze Gruppe. Mit ⌥ ohne Rückfrage, wie beim X.

## 1.46.0 (2026-09-17)

- Änderung: Eine Gruppe ohne Sessions verschwindet jetzt immer, sobald sie kein Herz mehr hat. Bisher blieb sie stehen, wenn sie einmal umbenannt oder umgefärbt worden war.

## 1.45.0 (2026-09-17)

- Feature: Ein Knopf in der Leiste trennt alle fertigen Sessions auf einmal. Die Kacheln bleiben stehen, ein Klick setzt die Konversation fort.
- Feature: Fertige Sessions lassen sich nach einer einstellbaren Zeit automatisch trennen (Einstellungen, 0 Minuten = nie). Die Session, in der du gerade bist, bleibt verbunden.
- Änderung: Die Leiste zeigt statt „läuft x/y“ die Sessions je Status in den Farben der Statuspunkte: arbeitend, wartend, fertig, mit Fehler, getrennt, dahinter die Gesamtzahl.

## 1.44.0 (2026-09-17)

- Feature: Die Gruppierung nach Projekt lässt sich abschalten („GRP“ in der Leiste, ⌥G). Aus stehen alle Sessions in einer Liste, mit dem Projektnamen vor dem Titel.
- Feature: Die flache Liste hat ihre eigene Reihenfolge zum Ziehen. Umschalten zwischen gruppiert und flach sortiert nichts um, beide Reihenfolgen bleiben gespeichert.
- Änderung: Beim Sortieren nach Status steht bei gleichem Stand jetzt die neuere Session oben. Frisch gestartete tauchen oben auf und rutschen nach unten, sobald sie fertig sind.

## 1.43.0 (2026-09-17)

- Feature: Die Sprache lässt sich in den Einstellungen zwischen Deutsch, Englisch und der Sprache des Systems umschalten, sofort und ohne Neustart.
- Feature: Beim ersten Start stehen zwei Flaggen über „Erste Session starten“, damit die Sprache gleich passt.

## 1.42.0 (2026-09-17)

- Feature: Rechtsklick auf markierten Text in einer Session zeigt Kopieren und Einsetzen statt des Session-Menüs.

## 1.41.0 (2026-09-17)

- Feature: In der Modellauswahl steht jetzt auch Opus 4.8 mit 1M-Kontext.

## 1.40.3 (2026-09-17)

- Änderung: Ein Klick auf eine schon ausgewählte Session in der Seitenleiste nimmt sie wieder aus der Auswahl.

## 1.40.2 (2026-09-17)

- Fix: Wurde Kadrell während des Betriebs aktualisiert, hängt die App beim Wählen eines Hintergrundbilds oder Ordners nicht mehr. Stattdessen kommt der Hinweis, Kadrell neu zu starten.

## 1.40.1 (2026-09-17)

- Fix: Mit ⌘A markierte Sessions sind in der Seitenleiste sofort hervorgehoben, nicht erst nach einigen Sekunden.

## 1.40.0 (2026-09-17)

- Feature: Neue Einstellung „Verlauf zum Zurückscrollen“ (1.000 bis 50.000 Zeilen, Standard 10.000). Bisher hielt jedes Terminal nur 500 Zeilen, lange Claude-Antworten waren nach oben hin abgeschnitten. Gilt sofort auch für laufende Sessions.

## 1.39.0 (2026-09-17)

- Feature: Einstellung „Sessions dürfen andere Sessions steuern“. Ist sie aus, darf eine Session per `kadrell` nur Sessions ihrer eigenen Gruppe steuern und lesen.
- Feature: ⌘N bietet an, einen nicht existierenden Ordner anzulegen und dort zu starten (⌘⏎), statt stumm nichts zu tun, und zeigt an, solange Git-Repos gesucht werden.
- Feature: Die Statusleiste zeigt Tooltips zu jedem Modul (Layout, Nutzung, laufende Sessions und mehr).
- Feature: Systembenachrichtigung, wenn eine Session wartet oder fertig wird und du sie gerade nicht siehst. Ein Klick holt das Fenster und fokussiert die Session. Einstellbar: aus, nur wartet (Standard) oder wartet und fertig.
- Feature: Das Menüleisten-Icon listet wartende und ungesehen fertige Sessions als Menü, ein Klick springt zur Session. Titel und Dock-Badge zählen ungesehene fertige mit.
- Feature: Kadrell prüft beim Start und danach alle 24 Stunden, ob eine neuere Version bereitsteht, und zeigt das dezent in der Statusleiste mit Changelog-Zeilen und Download-Link. Abschaltbar unter „Nach Updates suchen“.
- Feature: Nach einem Update zeigt Kadrell einmalig, was neu ist, jederzeit erneut über den Menüpunkt „Was ist neu“.
- Feature: Fehlt claude, zeigt Kadrell den Installationsbefehl zum Kopieren und „Erneut prüfen“, ohne Neustart. Eine zu alte claude-Version blockiert nicht mehr, nur ein Hinweis in der Leiste.
- Feature: Der ⌘N-Dialog zeigt, mit welchem Modell und Rechte-Modus eine neue Session startet.
- Feature: Der Baum ist per Tastatur bedienbar: ←/→ klappt Gruppen, ⏎ öffnet, ⌫ schließt, ⌃⏎ zeigt das Kontextmenü, ⌥⌘↑/↓ tauscht mit dem Nachbarn. Für VoiceOver ist er eine echte Gliederung, und VoiceOver kündigt an, wenn eine Session wartet oder fertig ist.
- Feature: Status-Punkte zeigen bei „Farben nicht unterscheiden“ zusätzlich eine Form, und Animationen respektieren „Bewegung reduzieren“.
- Feature: Sichtbarer Tastaturfokus in Einstellungen, Rückfragen und „Gruppe bearbeiten“, die Farbwahl dort ist per Tastatur bedienbar, „Nicht mehr fragen“ ist eine echte Checkbox.
- Änderung: Kadrell erkennt selbst, aus welcher Session ein `kadrell`-Befehl kommt. Eine Umgebungsvariable reicht nicht mehr, um sich als andere Session auszugeben.
- Änderung: Terminal-Inhalte und Startbefehle stehen nicht mehr lesbar im Systemprotokoll. Hooks laufen nur noch, wenn sie dir gehören und nicht für andere beschreibbar sind.
- Änderung: Geschlossene Sessions merken sich ihre Konversations-Id (die letzten 50), zuletzt benutzte Ordner für „Neue Session“ verfallen nach 90 Tagen.
- Änderung: Weniger Last: Baum, Arbeitsfläche und Statusleiste zeichnen nicht, solange das Fenster verdeckt ist, Transcripts werden nur noch ab der letzten Stelle gelesen, und Shell- und Remote-Sessions lösen keine Transcript-Suche mehr aus.
- Änderung: Mehrere Sessions starten in Wellen statt strikt nacheinander.
- Änderung: Ohne Sessions führt der Leerzustand mit einem großen Knopf direkt zur ersten Session, statt beim ersten Start ungefragt die Hilfe zu öffnen. Ein einmaliger Tipp in der Leiste erklärt ⌘⏎ und die Bedeutung von Gelb.
- Änderung: ⌘N durchsucht beim ersten Mal nicht mehr das ganze Home-Verzeichnis, sondern übliche Projektordner.
- Änderung: Sekundärtext, Warte-Anzeige und Beschriftungen auf farbigen Feldern (Marke „neu“, Leiste) sind in allen Farbschemata gut lesbar, besonders in hellen. Das verändert die gedämpften Grautöne jedes Schemas leicht.
- Fix: Eine neue Session, die während einer Aktualisierung angelegt wird, verschwindet nicht mehr, und ihr Claude-Prozess läuft weiter. Auch Umbenennen oder Schließen wird nicht mehr von einer gleichzeitigen Aktualisierung rückgängig gemacht.
- Fix: Gestoppte und geschlossene Terminals geben ihren Speicher frei, und beim Stoppen enden auch die von Claude gestarteten Unterprozesse.
- Fix: Kadrell hängt beim Start nicht mehr, wenn das Shell-Profil einen Hintergrunddienst startet.
- Fix: Mit verlegtem Claude-Datenordner (`CLAUDE_CONFIG_DIR`) werden Konversationen nach dem Neustart wieder fortgesetzt.
- Fix: Eine liegengebliebene Datei eines alten Claude-Prozesses ordnet einer Kachel keine fremde Konversation mehr zu.
- Fix: Eine erste Nachricht, die mit einem Bindestrich beginnt, kann keine Claude-Optionen mehr einschleusen. Remote-Sessions mit Sonderzeichen im tmux-Namen oder Hostnamen führen keine fremden Befehle mehr aus.
- Fix: `kadrell send` mischt Text und Enter nicht mehr, wenn direkt danach ein weiterer `send` folgt.
- Fix: `kadrell` bricht nicht mehr mit „alte Version“ ab, wenn die App gerade erst startet, sondern wartet.
- Fix: Kaputte oder halb geschriebene Sessions- und Gruppen-Dateien werden nicht mehr still geleert, das Original bleibt als Sicherungskopie liegen und Kadrell meldet es.
- Fix: Ein fehlerhafter Ladevorgang räumt keine Gruppen mehr leer, und eine doppelte Session-Id bringt Kadrell nicht mehr zum Absturz.
- Fix: Die ⌘P-Suche reagiert bei vielen Terminals mit langem Verlauf nicht mehr träge.
- Fix: Startet Claude sofort mit Fehler, zeigt die Kachel Exit-Code und letzte Zeilen statt denselben Fehlversuch stumm zu wiederholen. Ein gelöschter Ordner zeigt „Ordner fehlt“.
- Fix: Der Übernahme-Dialog für Hintergrund-Sessions braucht ⌘⏎, sobald eine Session gerade arbeitet. Fehlermeldungen zeigen nur noch „OK“, wo Abbrechen nichts anderes täte.

## 1.38.0 (2026-09-17)

- Feature: Kadrell gibt es jetzt auch auf Englisch. Die Sprache folgt dem System: steht Deutsch in der Sprachliste, bleibt es deutsch, sonst Englisch. Einstellbar pro App unter Systemeinstellungen › Allgemein › Sprache & Region › Apps.

## 1.37.0 (2026-09-17)

- Feature: Neues Fenster (⌘⇧T) zeigt dieselben Sessions mit eigener Auswahl, eigenem Layout und Fokus, zum Beispiel für einen zweiten Monitor. Offene Fenster kommen beim Neustart wieder.
- Feature: Zeigt ein anderes Fenster dieselbe Session, steht dort „In anderem Fenster“. Ein Klick holt das Terminal herüber.
- Feature: Ein Zusatzfenster schließen (⌘⇧W oder roter Knopf) beendet keine Session.

## 1.36.0 (2026-09-17)

- Feature: Neues Layout „Frei“ wie in i3: an jeder Kachel legst du mit ⌃⌥⇧→ oder ⌃⌥⇧↓ fest, ob die nächste rechts oder unten entsteht, auch per Klick auf „TEILT“ in der Leiste.
- Feature: Neues Layout „Scrollen“ wie in niri: Spalten mit fester Breite (⌃⌥←/→ schaltet ⅓, ½, ⅔), die Fläche scrollt seitlich per Wischen oder ⇧ + Mausrad, die fokussierte Kachel rückt von selbst ins Bild.
- Feature: Zeittracking-Hooks erkennen den Worktree, in dem eine Session tatsächlich arbeitet, auch wenn sie im Hauptverzeichnis gestartet wurde. Wechselt die fokussierte Session den Worktree, feuert der Hook erneut, und der Kachelkopf zeigt dessen Branch.
- Feature: VoiceOver und Sprachsteuerung erkennen Baum, Statusleiste, Kacheln, Stack-Zeilen und Suche, samt Status und Aktionen wie Umbenennen und Schließen.
- Feature: Kadrell meldet, wenn die installierte Claude-CLI älter als die getestete Version ist.
- Feature: Ein leerer Erststart zeigt, wie viele Claude-Sessions gerade interaktiv in anderen Terminals laufen, und verweist auf den tmux-Import.
- Änderung: Deutlich weniger Hintergrundlast: Terminal-Text wird nur noch für die Suche gelesen statt zweimal pro Sekunde, und bei verstecktem oder inaktivem Fenster fragt Kadrell Sessions seltener ab.

## 1.35.0 (2026-09-17)

- Änderung: Wird eine Session fertig oder wartet auf dich, während du woanders bist (andere Session oder Kadrell im Hintergrund), bekommt sie im Baum einen hellen, fetten Titel und die Marke „neu“, auch wenn sie die fokussierte ist. Die Marke bleibt, bis du die Session anklickst, in ihr Terminal klickst oder sie fokussierst, und übersteht einen Neustart. Arbeitet die Session wieder, verschwindet sie.
- Entfernt: Fettschrift bei jeder neuen Ausgabe im Transcript, sie markierte auch laufende Sessions und fehlte an der fokussierten.

## 1.34.0 (2026-09-17)

- Feature: Neue Layouts „Haupt + Spalte“ (eine große Kachel links, der Rest rechts untereinander) und „Spirale“ (jede Kachel halbiert den Rest, wie bspwm). Das Layout-Symbol in der Leiste öffnet die Auswahl, ⌘L schaltet reihum.
- Feature: Trennlinien zwischen Kacheln lassen sich mit der Maus ziehen, Doppelklick verteilt wieder gleich. ⌃⌥-Pfeiltasten verschieben die Linie an der fokussierten Kachel um 5 %. Die Aufteilung gehört zum Layout: Terminals werden der Reihe nach eingefüllt, die Größen bleiben, auch wenn andere Sessions nachrücken.
- Feature: Im Grid legt „‹ SP ›“ in der Leiste die Spaltenzahl fest, unter 1 wählt Kadrell sie wieder automatisch.
- Änderung: Fokus bewegen und Kacheln tauschen mit ⌥- und ⌥⇧-Pfeilen folgen jetzt der tatsächlichen Lage der Kacheln.
- Fix: Reste von temporären Profilen werden beim nächsten Start weggeräumt.

## 1.33.0 (2026-09-17)

- Feature: Profile: `--profile <name>` startet eine weitere Kadrell-Instanz mit eigenen Sessions, Gruppen und Einstellungen. Ohne Namen gilt wie bisher das Standardprofil, bestehende Daten bleiben unverändert. Ein neues Profil übernimmt die Einstellungen des Standardprofils.
- Feature: „Neue Instanz mit temporärem Profil“ im App-Menü öffnet ein Wegwerfprofil, das beim Beenden spurlos verschwindet.
- Änderung: Nur noch eine Instanz pro Profil statt einer Instanz insgesamt. Das Fenster zeigt den Profilnamen im Titel.

## 1.32.2 (2026-09-16)

- Fix: Der Schieberegler für die UI-Größe übernimmt den Wert erst beim Loslassen, der Einstellungsdialog springt beim Ziehen nicht mehr mit.

## 1.32.1 (2026-09-16)

- Änderung: Zahlenwerte in den Einstellungen (Schriftgröße, Zeilenabstand, UI-Größe, Abstände, Deckkraft) haben Schieberegler statt langer Dropdowns, der Wert steht daneben.
- Änderung: Host-Gruppen im Baum tragen kein Server-Symbol mehr, nur ihre Sessions.

## 1.32.0 (2026-09-16)

- Feature: Neuer Bereich „Anpassen“ in den Einstellungen: Hintergrundbild für die Arbeitsfläche (wählen, hineinziehen oder Pfad eintippen) und Deckkraft der Kacheln von 0 bis 100 %. Unter 100 % scheint das Bild durch Kacheln und Terminals, der Text bleibt voll sichtbar.

## 1.31.0 (2026-09-16)

- Feature: Neue Einstellung „Abstand zwischen Kacheln“, von 0 bis 64 px.
- Änderung: Viel größere Bereiche in den Einstellungen: Terminal-Schrift 6 bis 72 pt, Zeilenabstand 50 bis 300 %, UI-Größe 50 bis 200 %, Innenabstand der Kacheln 0 bis 64 px.

## 1.30.0 (2026-09-16)

- Feature: Einstellungen gelten sofort, ohne Speichern. Esc oder „Fertig“ schließt den Dialog.
- Feature: Eigener Bereich „Auto-Modus“ in den Einstellungen: der Auto-Modus gilt jetzt standardmäßig für alle Sessions im Baum, nicht nur für die Auswahl. Umstellbar auf „nur die Auswahl im Baum“.

## 1.29.0 (2026-09-16)

- Feature: Sounds: leiser Ton, wenn eine Session auf dich wartet oder fertig wird, die du gerade nicht siehst. Dazu kurze Töne beim Öffnen und Entfernen von Sessions und beim Umschalten von AUTO und SYNC. Einstellbar unter „Sounds“ (aus, nur wartet und fertig, alle).
- Feature: Der Statuspunkt im Baum pulsiert zweimal, wenn eine Session zu warten beginnt, und blitzt kurz auf, wenn sie fertig ist.
- Feature: Neue Sessions gleiten im Baum ein, Kacheln blenden beim Öffnen ein und beim Entfernen aus.
- Feature: Der Kachelrahmen blendet beim Fokuswechsel weich über, AUTO, SYNC und SORT füllen sich beim Einschalten aus der Mitte, die Nutzungswerte zählen zum neuen Stand hoch.
- Feature: Beim Umsortieren per Ziehen rastet ein Force-Touch-Trackpad spürbar ein.

## 1.28.0 (2026-09-16)

- Feature: Remote-Sessions: ⌘⇧N oder „@“ in der Palette verbindet per ssh mit einem Host aus der ssh-Konfiguration (inklusive eingebundener Dateien) und hängt sich an dessen tmux. „@host:“ zeigt die tmux-Sessions des Hosts zur Auswahl oder legt eine neue an. Jeder Host bekommt eine eigene Gruppe mit Server-Symbol, mehrere Sessions pro Host sind möglich, nach einem Neustart wird neu verbunden.
- Änderung: Das „+“ einer Host-Gruppe öffnet die Session-Auswahl des Hosts. Schließen einer Remote-Kachel trennt nur die Verbindung, die tmux-Session auf dem Host läuft weiter.

## 1.27.1 (2026-09-16)

- Fix: Einstellungen ließen sich immer mit Esc schließen, auch wenn der Dialog nach einem Klick daneben oder einem Dropdown den Fokus verloren hatte. Vorher konnte die abgedunkelte Fläche liegen bleiben und alle Klicks blockieren.

## 1.27.0 (2026-09-16)

- Feature: ⌘N ist jetzt ein einziges Suchfeld: ein paar Buchstaben finden Gruppen, zuletzt benutzte Ordner und alle Git-Projekte unter dem Projektordner. Oft und kürzlich benutzte Ordner stehen oben.
- Feature: Pfade lassen sich abkürzen: `~/d/p/kad` findet `~/development/projects/kadrell`. Tab übernimmt den markierten Pfad, ein `/` danach zeigt seine Unterordner.
- Feature: Ordner aus dem Finder in den ⌘N-Dialog oder direkt in den Baum ziehen startet dort eine Session.
- Feature: Ganz oben in ⌘N stehen der Ordner des vordersten Finder-Fensters und ein Ordnerpfad aus der Zwischenablage. Für den Finder fragt macOS einmal nach der Erlaubnis.
- Feature: ⌘O im ⌘N-Dialog öffnet die Ordnerauswahl im Finder.
- Änderung: Der Startordner in den Einstellungen heißt jetzt Projektordner, lässt sich direkt tippen (mit Tab-Abkürzung) oder hineinziehen und ist die Wurzel für die Projektsuche.

## 1.26.2 (2026-09-16)

- Änderung: Dialoge (Einstellungen, neue Session, Gruppe bearbeiten, umbenennen) bestätigt jetzt ⏎ statt ⌘⏎. Rückfragen, die löschen oder beenden, brauchen weiter ⌘⏎.

## 1.26.1 (2026-09-16)

- Änderung: Im kompakten Baum stehen die Status-Punkte im Gruppenkopf nur noch bei eingeklappter Gruppe. Aufgeklappt zeigen die Zeilen den Status ja schon.

## 1.26.0 (2026-09-16)

- Änderung: Die Einstellungen sind jetzt eine Tabelle: jede Auswahl ist ein gleich breites Dropdown statt einer Reihe von Knöpfen, auch an/aus.
- Änderung: Die Tastenkürzel scrollen mit den übrigen Einstellungen statt in einem eigenen kleinen Bereich.
- Fix: In Dialogen bleibt die Fußleiste mit dem Knopf (z. B. Speichern) immer sichtbar, auch wenn der Inhalt scrollt.

## 1.25.1 (2026-09-16)

- Änderung: Ungelesene Sessions sind nur noch am fetten Titel erkennbar, der kleine Punkt direkt vor dem Titel ist weg.
- Fix: Nach dem Update auf 1.25.0 waren fast alle Sessions als ungelesen markiert. Jetzt zählt nur, was seit dem ersten Start neu dazukommt.

## 1.25.0 (2026-09-16)

- Feature: Terminal ohne Claude direkt aus einer Gruppe: ⌘ gedrückt halten und auf den +-Knopf einer Gruppe klicken öffnet statt einer Claude-Session ein Terminal, das Icon wechselt dabei zum Terminal-Symbol.
- Feature: Wartende Sessions sind jetzt überall sichtbar: Zahl im Dock-Icon, „N warten“ in der Leiste (klickbar wählt alle aus), Anzeige auch an eingeklappten Gruppen, in der Suche zuoberst, und das Dock meldet sich bei einer neu wartenden Session. Neues Kürzel springt zur nächsten wartenden Session.
- Feature: Menüleisten-Icon mit Kurzstatus. ⌘W und der rote Knopf schließen nur noch das Fenster, Kadrell läuft im Hintergrund weiter, ein Klick aufs Dock- oder Menüleisten-Icon holt es zurück.
- Feature: Ungelesen-Markierung: Sessions mit neuer Antwort seit dem letzten Blick zeigen ihren Titel fett mit Punkt, wie in Mail.
- Feature: Rechtsklick-Kontextmenü für Sessions an Baum-Zeile, Kachel und Stack-Zeile, das Menü Session bekommt Tastenkürzel.
- Änderung: Destruktive Rückfragen (Stoppen, Entfernen, Beenden) bestätigt man jetzt mit ⌘⏎ statt mit blankem ⏎, das verhindert versehentliches Löschen.
- Änderung: Schließen ohne Rückfrage läuft jetzt über ⌥ statt ⌘, damit ein ⌘-Klick zur Auswahl nicht mehr aus Versehen eine Session löscht.
- Fix: Die leere Arbeitsfläche zeigt jetzt den passenden Zustand: Laden, „noch keine Session“ mit Hinweis auf ⌘N, oder eine Fehlermeldung, wenn claude nicht gefunden wird.
- Fix: Gruppen mit eigenem Namen oder eigener Farbe verschwinden nicht mehr, wenn ihre letzte Session endet oder die Sessionliste kurz leer ist.
- Fix: Ein unerwartetes Ende des Terminal-Prozesses löscht keine Session mehr ungewollt.

## 1.24.0 (2026-09-16)

- Feature: Farbschemata für die ganze Oberfläche und die Terminals, dunkel und hell: Catppuccin Mocha und Latte, Monokai, Dracula, Nord, Gruvbox, One Dark, Solarized Dark und Light, GitHub Light. Auswahl in den Einstellungen unter Darstellung.

## 1.23.4 (2026-09-16)

- Fix: Im kompakten Baum sitzt die Trennlinie direkt unter der letzten Session einer Gruppe, ohne Lücke.

## 1.23.3 (2026-09-16)

- Fix: Terminals ohne Claude starten nach dem Beenden der App wieder in dem Ordner, in den zuletzt mit `cd` gewechselt wurde.

## 1.23.2 (2026-09-16)

- Fix: Beim Beenden mit ⌘Q startet die zuletzt beendete Session nicht mehr kurz neu.

## 1.23.1 (2026-09-16)

- Fix: Die Vorschau (⌥J/⌥K) zeigt bei einer noch nicht gestarteten Session nicht mehr endlos „Startet …“, sondern dass ⏎ oder ein Klick sie startet.

## 1.23.0 (2026-09-16)

- Feature: Klick auf die Farbe im Dialog „Gruppe bearbeiten“ klappt sieben Farbpaletten auf (Catppuccin, Tailwind, Nord, Dracula, Gruvbox, Rosé Pine, Okabe-Ito), ein Klick auf ein Kästchen übernimmt die Farbe.
- Änderung: Neue Gruppen bekommen reihum 14 statt 10 Farben.

## 1.22.2 (2026-09-16)

- Änderung: Terminals ohne Claude tragen im Baum ein kleines Monitor-Symbol vor dem Statuspunkt statt „Terminal ·“ im Namen.

## 1.22.1 (2026-09-16)

- Fix: Bei eingeschaltetem Sync sind alle Kacheln, die die Eingabe bekommen, sichtbar ausgewählt.

## 1.22.0 (2026-09-16)

- Feature: ⌘T öffnet ein Terminal ohne Claude im Ordner der fokussierten Session. `exit` schließt die Kachel wieder.

## 1.21.1 (2026-09-16)

- Fix: Sync-Eingabe schickt Tippen jetzt wirklich an alle offenen Kacheln statt mehrfach in die aktive.

## 1.21.0 (2026-09-16)

- Feature: ⌥O schaltet die Sortierung des Baums weiter (aus, A–Z, Status).
- Fix: Die gewählte Sortierung ordnet den Baum jetzt wirklich um, auch beim Blättern mit ⌥J und ⌥K.
- Änderung: Dialoge erscheinen mittig im Fenster und wachsen nach oben und unten.

## 1.20.0 (2026-09-16)

- Feature: Sync-Eingabe: Mit ⌥I oder Klick auf „SYNC“ oben links geht alles, was du tippst oder einfügst, an alle offenen Sessions gleichzeitig.

## 1.19.0 (2026-09-16)

- Feature: ⌘⇧B klappt alle Gruppen im Baum auf einmal zu, nochmal ⌘⇧B klappt alle wieder auf. Auch im Menü Ansicht.

## 1.18.0 (2026-09-16)

- Änderung: ⌘A wählt alle Sessions der Gruppen aus, in denen schon etwas ausgewählt ist. Nochmal ⌘A stellt die Auswahl davor wieder her.
- Feature: ⌘⇧A wählt alle Sessions über alle Gruppen aus, nochmal ⌘⇧A geht zurück zur Auswahl davor.

## 1.17.1 (2026-09-16)

- Fix: In schmalen Kacheln überlappen sich Titel und Branch nicht mehr. Wird es eng, verschwinden erst Projekt und Branch, der Titel bleibt stehen.

## 1.17.0 (2026-09-16)

- Feature: ⌘F sucht im Terminal, ⌘G und ⌘⇧G springen zum nächsten und vorigen Treffer.
- Feature: ⌘⇧F sucht in allen laufenden Terminals gleichzeitig. Ein Treffer öffnet die Session und springt genau an die Stelle.

## 1.16.0 (2026-09-16)

- Feature: Neuer Sortier-Schalter oben in der Leiste: aus (eigene Reihenfolge), A–Z oder nach Status (wartet, arbeitet, fertig). Sortiert Gruppen und die Sessions darin.

## 1.15.0 (2026-09-16)

- Feature: `kadrell move` verschiebt eine Session in eine andere Gruppe, ohne sie zu beenden.

## 1.14.0 (2026-09-16)

- Feature: `kadrell new --resume` übernimmt eine bestehende Claude-Konversation, zum Beispiel aus tmux, sobald sie dort beendet ist.

## 1.13.2 (2026-09-16)

- Fix: Dialoge, die höher als das Fenster sind (etwa die Einstellungen), lassen sich jetzt scrollen.
- Fix: Beim Design „Getönte Gruppen“ gibt es über der ersten Gruppe keinen leeren Streifen mehr.

## 1.13.1 (2026-09-16)

- Fix: Beim Anklicken einer Session im Baum blitzt die vorher gewählte Zeile nicht mehr kurz mit einem Rahmen auf.

## 1.13.0 (2026-09-16)

- Feature: Auto-Modus (Schalter „AUTO“ oben links): von den ausgewählten Sessions erscheinen nur die, die gerade auf deine Antwort warten. Nach der Antwort verschwindet die Kachel nach drei Sekunden wieder. In den Einstellungen lassen sich auch arbeitende Sessions dazunehmen.

## 1.12.0 (2026-09-16)

- Feature: Kadrell lässt sich wie tmux von außen steuern: `kadrell ls`, `kadrell new-group`, `kadrell new`, `kadrell send`, `kadrell capture` und weitere Befehle, auch aus einer Claude-Session heraus. `kadrell help` zeigt alle.
- Feature: Neuer Menüpunkt „Kommandozeilen-Tool installieren“ legt das Kommando `kadrell` an.

## 1.11.0 (2026-09-16)

- Feature: Der Baum hat jetzt drei Designs zur Auswahl (Einstellungen, Baum und Kacheln): Klassisch, Getönte Gruppen und Kompakt.
- Feature: Die Laufzeit der Sessions im Baum lässt sich ausblenden.
- Änderung: Die Knöpfe im Baum erscheinen beim Überfahren als kleine schwebende Leiste. Laufzeit und Namen verrutschen nicht mehr, und der Knopf unter der Maus wird hervorgehoben.
- Änderung: Gruppenköpfe zeigen die Anzahl ihrer Sessions.

## 1.10.1 (2026-09-16)

- Fix: Der Trenner zwischen Baum und Arbeitsfläche lässt sich wieder zuverlässig greifen, auch nach einer Änderung der UI-Größe. Vorher reagierte er oft nur genau auf der Linie.

## 1.10.0 (2026-09-16)

- Feature: Hooks wie bei tmux. Eigene Skripte laufen, wenn eine Session angelegt, fokussiert oder entfernt wird, und bekommen Ordner, Session-Id und Titel mit. Damit lässt sich z. B. ein Zeiterfassungs-Ticket beim Wechseln der Session umschalten.

## 1.9.0 (2026-09-16)

- Feature: Rückfragen wie „Session beenden und entfernen?“ haben ein Häkchen „Nicht mehr fragen“. In den Einstellungen unter „Rückfragen“ lässt sich jede einzeln wieder ein- und ausschalten.

## 1.8.1 (2026-09-16)

- Fix: Ein Klick in das Terminal einer Kachel gibt ihr wieder die Tastatur, auch wenn mehrere Sessions offen sind. Vorher ging das nur über die Titelzeile.

## 1.8.0 (2026-09-16)

- Fix: Sessions, denen Claude Code keinen Titel gibt, heißen jetzt nach ihrer ersten Nachricht statt nach Ordner und Id.
- Feature: ⌥J und ⌥K blättern durch alle Sessions im Baum und zeigen die jeweilige Session groß als Vorschau. ⏎ öffnet sie, Esc bringt die vorherigen Kacheln unverändert zurück.
- Feature: ⌘ + Mausrad ändert die Schriftgröße aller Terminals auf einmal.
- Feature: Sessions lassen sich umbenennen, per F2 (auch im Baum) oder über den Stift neben dem X an Kachel und Baum-Zeile. Ein selbst vergebener Name bleibt, auch wenn Claude Code später einen eigenen Titel setzt. Leer speichern gibt den Namen wieder an Claude zurück.
- Änderung: Terminals werden auf der GPU gezeichnet (Metal). Das senkt die CPU-Last bei laufender Ausgabe deutlich; abschaltbar in den Einstellungen unter Darstellung.
- Änderung: Der Status der Sessions kommt direkt aus den Session-Dateien von Claude Code, statt alle zwei Sekunden einen Claude-Prozess zu starten.
- Fix: Der Baum zeichnet beim Pulsieren nur noch die Statuspunkte laufender Sessions neu, nicht mehr alle Zeilen.
- Fix: Textänderungen in sichtbaren Terminals lösen kein Neuzeichnen aller Kacheln und des Baums mehr aus.

## 1.7.0 (2026-09-16)

- Feature: Neuer Hotkey ⌥E öffnet den Ordner der fokussierten Session im externen Editor. Das Editor-Kommando (z. B. `code`) steht in den Einstellungen unter Sessions.

## 1.6.0 (2026-09-16)

- Feature: Die Kopfzeile jeder Session zeigt den aktuellen Git-Branch des Projektordners.

## 1.5.1 (2026-09-16)

- Fix: ⌘N öffnet immer den Dialog zur Gruppenwahl, auch wenn der Baum den Fokus hat. Vorher startete es dort wie ⌘⏎ sofort eine Session in der Gruppe der fokussierten Session.

## 1.5.0 (2026-09-16)

- Änderung: Die Einstellungen sind wie die F1-Hilfe in Bereiche gegliedert: Sessions, Claude, Darstellung, Baum und Kacheln, Tastenkürzel. Die Tastenkürzel-Liste ist zusätzlich in Navigation und Kacheln verwalten unterteilt.

## 1.4.0 (2026-09-16)

- Feature: Gruppen lassen sich per Herz als Favorit markieren. Eine favorisierte Gruppe bleibt im Baum stehen, auch wenn ihre letzte Session geschlossen wurde, und startet per Plus wieder eine neue.
- Feature: Neuer Bereich „Claude“ in den Einstellungen: Bypass-Modus erlauben, Startmodus, Modell und Effort für neu gestartete Sessions festlegen.

## 1.3.3 (2026-09-16)

- Änderung: ⌘W schließt nicht mehr Kadrell, sondern beendet und entfernt die fokussierte Session (mit Rückfrage).

## 1.3.2 (2026-09-16)

- Fix: Die Mikrofon-Freigabe gilt jetzt für die ganze App, macOS fragt nicht mehr in jeder Session neu.

## 1.3.1 (2026-09-16)

- Änderung: Die Hilfe (F1) ist nach Bereichen gegliedert: Sessions öffnen, Navigation, Kacheln verwalten, Fenster und App.

## 1.3.0 (2026-09-16)

- Feature: In den Einstellungen unter „Sessions" lässt sich wählen, ob die Kachel nach dem Beenden von Claude (zweimal ⌃C, /exit) stehen bleibt oder sich schließt. Fortsetzen geht danach weiter per Klick im Baum.

## 1.2.0 (2026-09-16)

- Änderung: Kacheln tragen immer ihre Gruppenfarbe in Kopfzeile, Rahmen und leicht im Hintergrund, die ausgewählte Kachel etwas kräftiger.

## 1.1.1 (2026-09-16)

- Fix: ⌘M legt das Fenster wieder im Dock ab, dazu gibt es jetzt das Menü „Fenster".

## 1.1.0 (2026-09-16)

- Änderung: Der Pfad einer Gruppe steht in der Seitenleiste klein und eingerückt unter dem Gruppennamen, bei wenig Platz werden die vorderen Ordner abgekürzt (`~/d/p/projekt`).
- Änderung: Stack-Zeilen zeigen den Pfad der Session jetzt standardmäßig, ebenfalls abgekürzt, wenn der Platz nicht reicht.
- Entfernt: Der Ordner einer Gruppe lässt sich nicht mehr ändern, für einen anderen Ordner eine neue Gruppe anlegen.
- Fix: F1 schließt die offene Hilfe wieder, nicht nur Esc.

## 1.0.0 (2026-09-16)

- Änderung: Kadrell startet Claude selbst statt als Hintergrund-Session. Claude arbeitet dadurch nicht mehr automatisch in einem eigenen Worktree.
- Änderung: Beim Beenden von Kadrell enden die Sessions. Beim nächsten Start geht es in jeder angezeigten Session mit dem bisherigen Verlauf weiter.
- Feature: Beenden (⌘Q, Fenster schließen, Dock, Abmelden) fragt nach, solange Claude läuft, und zeigt, welche Sessions gerade arbeiten. Erst nach der Bestätigung wird Claude sauber beendet.
- Änderung: Eine neue Session steht sofort im Baum und rechts, ohne Wartezeit.
- Änderung: Beendet sich Claude in einer Kachel, bleibt die Kachel stehen. Ein Klick darauf setzt die Session fort.
- Änderung: Schließen entfernt die Session nur aus Kadrell, die Konversation bleibt erhalten.
- Feature: Laufende Hintergrund-Sessions werden beim Start zur Übernahme angeboten.
- Entfernt: Sessions aus anderen Terminals erscheinen nicht mehr automatisch, ebenso das Angebot, doppelte Sessions zu löschen.

## 0.2.1 (2026-09-16)

- Fix: Der Rahmen einer Kachel unter der Maus wird nur noch minimal heller statt fast weiß.

## 0.2.0 (2026-09-15)

- Feature: Die Einstellungen (⌘,) zeigen jetzt die installierte Version.

## 0.1.0 (2026-09-15)

- Feature: Alle Claude-Hintergrund-Sessions als Baum links, Terminals rechts als Grid oder Stack.
- Feature: Sessions und Gruppen lassen sich per Ziehen umsortieren.
- Feature: Tastenkürzel nach tmux-Vorbild, in den Einstellungen frei belegbar.
- Feature: ⌘N merkt sich den zuletzt gewählten Ordner, ⌘⏎ startet im Ordner der fokussierten Session.
- Feature: Beim Start werden doppelte Sessions zum Löschen angeboten.
- Feature: Claude-Nutzung (5h, 7 Tage) in der Leiste.
- Fix: Geschlossene Sessions verschwinden sofort aus der Liste.
- Fix: Schnell hintereinander gestartete Sessions bleiben alle sichtbar.
- Fix: Claude darf in den Terminals aufs Mikrofon zugreifen.
