import XCTest
@testable import Kadrell

/// Absturz in 1.88.0: zwei gleichzeitige `pollNow` ließen `Transcript.refresh` parallel auf mehreren Threads laufen,
/// beide schrieben in dasselbe statische Dictionary, Speicherzugriffsfehler. Abgesichert an beiden Enden: Polls laufen
/// nie parallel, und `Transcript.refresh` hält parallele Aufrufer trotzdem aus.
final class ConcurrentPollTests: XCTestCase {
    /// Viele Threads, je eigene unbekannte sessionIds: jeder Aufruf schreibt seine Sperrfrist ins gemeinsame Gedächtnis.
    /// Ohne Schutz stürzt der Testprozess hier ab.
    func testTranscriptRefreshSurvivesParallelCallers() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("kadrell-race-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("projects"), withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let configDir = dir.path
        DispatchQueue.concurrentPerform(iterations: 400) { i in
            let ids = (0..<50).map { "race-\(i)-\($0)" }
            XCTAssertTrue(Transcript.refresh(ids, configDir: configDir, cache: [:]).isEmpty)
        }
    }

    /// `nonisolated(unsafe)` schaltet die Prüfung des Compilers ab, genau so entstand der Absturz. Die Liste kennt nur
    /// Werte, die ausschließlich der Main-Thread schreibt oder die vor allen Threads einmal gesetzt werden. Alles, was
    /// abseits des Main-Threads geschrieben wird, gehört hinter einen `Mutex` (Beispiel `Transcript.notFoundUntil`).
    func testNoNewUnprotectedGlobalState() throws {
        let allowed: Set<String> = [
            "App/MainWindow.swift footerHideDelay", "App/Profile.swift defaults", "App/Profile.swift lockFD",
            "Extensions/Host/ExtHost.swift out", "Extensions/Host/ExtHost.swift lua", "Extensions/Host/ExtHost.swift lastTicks",
            "Services/Feedback.swift reduceMotion", "Services/Localization.swift bundle", "Services/Localization.swift locale",
            "Services/Stats.swift defaults", "Theme.swift current", "Theme.swift scale",
        ]
        let sources = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Kadrell")
        let name = try Regex(#"nonisolated\(unsafe\).*?\b(?:var|let)\s+(\w+)"#)
        var found: [String] = []
        for case let file as URL in FileManager.default.enumerator(at: sources, includingPropertiesForKeys: nil)!
        where file.pathExtension == "swift" {
            let relative = String(file.standardizedFileURL.path.dropFirst(sources.standardizedFileURL.path.count + 1))
            for line in try String(contentsOf: file, encoding: .utf8).components(separatedBy: "\n") {
                guard let m = line.firstMatch(of: name), let n = m.output[1].substring else { continue }
                found.append("\(relative) \(n)")
            }
        }
        XCTAssertEqual(Set(found).subtracting(allowed).sorted(), [],
                       "neuer nonisolated(unsafe)-Zustand: per Mutex schützen oder, wenn nur der Main-Thread schreibt, hier eintragen")
    }

    /// Fünf gleichzeitige Anstöße (Poll-Schleife, App kommt nach vorn, Reload, …) während eines laufenden Polls:
    /// höchstens ein Nachlauf statt fünf paralleler Polls. Jeder Poll fragt genau einmal `pids` ab.
    @MainActor
    func testConcurrentPollsAreCoalesced() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("kadrell-poll-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("sessions"), withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let cli = ClaudeCLI(binary: "/usr/bin/false", environment: ["CLAUDE_CONFIG_DIR": dir.path])
        let r = SessionRegistry(cli: cli, url: dir.appendingPathComponent("sessions.json"))
        var polls = 0
        r.pids = { polls += 1; return [:] }

        await withTaskGroup(of: Void.self) { group in
            for _ in 0..<5 { group.addTask { await r.pollNow() } }
        }
        XCTAssertLessThanOrEqual(polls, 2, "ein Poll plus höchstens ein Nachlauf für alle, die währenddessen kamen")

        let before = polls
        await r.pollNow()
        XCTAssertEqual(polls, before + 1, "danach startet ein Anstoß wieder sofort einen eigenen Poll")
    }
}
