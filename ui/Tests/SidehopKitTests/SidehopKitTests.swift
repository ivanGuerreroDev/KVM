import Foundation
import Testing

@testable import SidehopKit

private let secret = String(repeating: "0f", count: 32)

@Suite struct ParsingTests {
    @Test func linesBecomeEvents() {
        #expect(EngineEvent(line: "listening\t0.0.0.0:24850") == .listening)
        #expect(EngineEvent(line: "connected\t10.0.0.2") == .connected)
        #expect(EngineEvent(line: "disconnected") == .disconnected)
        #expect(EngineEvent(line: "focus\tremote") == .focus(isRemote: true))
        #expect(EngineEvent(line: "problem\twrong-secret\ttext") == .problem(.wrongSecret))
        #expect(EngineEvent(line: "problem\tnew-code\ttext") == .problem(.other))
        #expect(EngineEvent(line: "") == nil)
        #expect(EngineEvent(line: "focus\tnowhere") == nil)
    }

    @Test func codesSurviveCopyAndPaste() throws {
        let invite = try #require(Invite(host: "Mac-de-Ana.local", secret: secret))
        #expect(Invite(code: "\n \(invite.code) \n") == invite)
    }

    @Test(arguments: [
        "", "hola", "sidehop:mac.local", "sidehop:mac.local:123", "sidehop:-x:\(secret)", "sidehop:a b:\(secret)",
        "sidehop::\(secret)", "otro:mac.local:\(secret)", "sidehop:mac.local:\(secret):x",
    ])
    func badCodesAreRefused(code: String) {
        #expect(Invite(code: code) == nil)
    }
}

@MainActor
private final class FakeEngine: Engine {
    var report = "listen\ttrue\npost\ttrue\n"
    var isPaired = true
    var commands: [[String]] = []
    var inputs: [String] = []
    var started: [[String]] = []
    var stopped = 0
    var running = 0
    var mostRunning = 0
    var isBroken = false
    var send: (@MainActor (EngineEvent?) -> Void)?

    func run(_ arguments: [String], input: String?) async throws -> String {
        commands.append(arguments)
        if let input { inputs.append(input) }
        if isBroken, arguments == ["invite"] { throw EngineError() }
        if arguments == ["unpair"] { (isPaired, isBroken) = (false, false) }
        if arguments == ["invite"] || arguments == ["pair"] { isPaired = true }
        return arguments == ["invite"] ? "\(secret)\n" : "\(report)paired\t\(isPaired)\n"
    }

    func start(
        _ arguments: [String], onEvent: @escaping @MainActor (EngineEvent?) -> Void
    ) throws -> any EngineSession {
        started.append(arguments)
        running += 1
        mostRunning = max(mostRunning, running)
        send = onEvent
        return Session(engine: self)
    }

    struct Session: EngineSession {
        let engine: FakeEngine
        /// Takes a while, like the real one.
        func stop() async {
            try? await Task.sleep(for: .milliseconds(30))
            engine.stopped += 1
            engine.running -= 1
        }
    }
}

@MainActor
@Suite struct AppModelTests {
    private let engine = FakeEngine()
    private let defaults: UserDefaults
    private let model: AppModel

    init() {
        let name = "sidehop-tests-\(UUID().uuidString)"
        defaults = UserDefaults(suiteName: name)!
        defaults.removePersistentDomain(forName: name)
        model = AppModel(engine: engine, defaults: defaults)
    }

    /// Waits for the tasks that the model starts by itself.
    private func until(_ condition: () -> Bool) async {
        for _ in 0..<200 where !condition() { try? await Task.sleep(for: .milliseconds(5)) }
        #expect(condition())
    }

    @Test func theServerStartsRightAfterItIsChosen() async {
        #expect(model.step == .welcome)
        await model.choose(.server)
        #expect(model.step == .home)
        await until { engine.started == [["serve", "--ui", "--side", "right"]] }
        #expect(model.status == .waiting)
        engine.send?(.connected)
        engine.send?(.focus(isRemote: true))
        #expect(model.status == .connected(isRemote: true))
    }

    @Test func theClientPairsWithACode() async throws {
        await model.choose(.client)
        #expect(model.step == .pairing)
        let invite = try #require(Invite(host: "otra.local", secret: secret))
        #expect(await model.accept(invite))
        #expect(engine.inputs == [secret])
        #expect(engine.commands.contains(["unpair"]))
        await until { engine.started == [["connect", "--ui", "otra.local"]] }
        let again = AppModel(engine: engine, defaults: defaults)
        await again.refresh()
        #expect(again.step == .home, "the setup must survive a restart")
    }

    @Test func sharingStartsWhenThePermissionsArrive() async {
        engine.report = "listen\tfalse\npost\ttrue\n"
        await model.choose(.server)
        #expect(model.step == .permissions)
        #expect(engine.started.isEmpty)
        engine.report = "listen\ttrue\npost\ttrue\n"
        await model.refresh()
        #expect(model.step == .home)
        await until { engine.started.count == 1 }
        await model.refresh()
        #expect(engine.started.count == 1, "a second look must not start it twice")
    }

    @Test func losingAPermissionAsksForItAgain() async {
        await model.choose(.server)
        await until { engine.send != nil }
        engine.report = "listen\ttrue\npost\tfalse\n"
        engine.send?(.problem(.permission))
        engine.send?(nil)
        #expect(model.step == .permissions)
        engine.report = "listen\ttrue\npost\ttrue\n"
        await model.refresh()
        await until { engine.started.count == 2 }
    }

    @Test func movingTheOtherMacRestartsTheEngine() async {
        await model.choose(.server)
        await until { engine.send != nil }
        let old = engine.send
        model.move(to: .left)
        await until { engine.started.last == ["serve", "--ui", "--side", "left"] }
        old?(nil)
        #expect(model.isOn && model.status == .waiting, "an old engine must not affect the new one")
    }

    @Test func quickChangesNeverRunTwoEngines() async {
        await model.choose(.server)
        await until { engine.send != nil }
        model.move(to: .left)
        try? await Task.sleep(for: .milliseconds(5))
        model.move(to: .top)
        model.setOn(false)
        try? await Task.sleep(for: .milliseconds(5))
        model.setOn(true)
        await until { engine.started.last == ["serve", "--ui", "--side", "top"] }
        #expect(engine.mostRunning == 1 && engine.running == 1)
    }

    @Test func aServerThatCannotMakeItsSecretIsNotAskedForACode() async {
        (engine.isBroken, engine.isPaired) = (true, false)
        await model.choose(.server)
        #expect(model.step == .broken)
        await model.reset()
        #expect(model.step == .welcome)
        await model.choose(.server)
        #expect(model.step == .home)
    }

    @Test func aWrongChoiceCanBeUndoneBeforeAllowingAnything() async {
        engine.report = "listen\tfalse\npost\tfalse\n"
        await model.choose(.server)
        #expect(model.step == .permissions)
        model.goBack()
        await model.choose(.client)
        #expect(model.step == .pairing && engine.started.isEmpty)
    }

    @Test func anEngineThatEndsIsReported() async {
        await model.choose(.server)
        await until { engine.send != nil }
        engine.send?(.problem(.portInUse))
        engine.send?(nil)
        #expect(!model.isOn && model.status == .off && model.problem == .portInUse)
        model.setOn(true)
        #expect(model.problem == nil)
        await until { engine.started.count == 2 }
        engine.send?(nil)
        #expect(model.problem == .stopped)
    }

    @Test func aServerThatLostItsSecretMakesAnother() async {
        await model.choose(.server)
        engine.isPaired = false
        await model.refresh()
        #expect(model.step == .home)
        #expect(engine.commands.suffix(3) == [["doctor", "--ui"], ["invite"], ["doctor", "--ui"]])
    }

    @Test func resettingForgetsEverything() async {
        await model.choose(.server)
        await until { engine.send != nil }
        await model.reset()
        #expect(model.step == .welcome && !model.isOn && !model.isPaired)
        #expect(engine.commands.last == ["unpair"])
        await until { engine.stopped == 1 }
    }
}

/// These run the shell in place of the engine.
@MainActor
@Suite struct ProcessEngineTests {
    private let engine = ProcessEngine(executable: URL(filePath: "/bin/sh"))

    @Test func commandsGetInputAndReturnOutput() async throws {
        #expect(try await engine.run(["-c", "read line; echo \"<$line>\""], input: "hola") == "<hola>\n")
        await #expect(throws: EngineError.self) { try await engine.run(["-c", "exit 3"], input: nil) }
    }

    @Test func anEngineThatIgnoresEverythingIsKilled() async throws {
        var events: [EngineEvent?] = []
        let script = "trap '' TERM; printf 'connected\\tx\\n'; while :; do sleep 0.1; done"
        let impatient = ProcessEngine(executable: URL(filePath: "/bin/sh"), patience: .milliseconds(200))
        let session = try impatient.start(["-c", script]) { events.append($0) }
        for _ in 0..<200 where events.isEmpty { try await Task.sleep(for: .milliseconds(10)) }
        let start = ContinuousClock.now
        await session.stop()
        #expect(ContinuousClock.now - start < .seconds(2))
    }

    @Test func aSessionReportsEventsAtOnceAndStopsWhenAsked() async throws {
        var events: [EngineEvent?] = []
        // Like the engine, it runs until its input closes.
        let session = try engine.start(["-c", "printf 'connected\\tx\\n'; cat"]) { events.append($0) }
        for _ in 0..<200 where events.isEmpty { try await Task.sleep(for: .milliseconds(10)) }
        #expect(events == [.connected])
        await session.stop()
        for _ in 0..<200 where events.count < 2 { try await Task.sleep(for: .milliseconds(10)) }
        #expect(events == [.connected, nil])
    }
}
