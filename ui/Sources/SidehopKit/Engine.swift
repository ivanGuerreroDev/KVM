import Foundation

/// Runs the `sidehop` program that does the actual work.
@MainActor
public protocol Engine {
    /// Runs a short command and returns what it prints.
    func run(_ arguments: [String], input: String?) async throws -> String
    /// Starts sharing. `onEvent` gets each event, and `nil` when the program ends.
    func start(_ arguments: [String], onEvent: @escaping @MainActor (EngineEvent?) -> Void) throws -> any EngineSession
}

@MainActor
public protocol EngineSession {
    /// Returns once the program has released the keyboard and ended.
    func stop() async
}

public struct EngineError: Error {}

public struct ProcessEngine: Engine {
    private let executable: URL
    /// How long an engine may take to obey, each time that we ask.
    private let patience: Duration

    public init(executable: URL, patience: Duration = .seconds(2)) {
        self.executable = executable
        self.patience = patience
    }

    public func run(_ arguments: [String], input: String?) async throws -> String {
        let (process, standardInput, output) = makeProcess(arguments)
        try process.run()
        if let input {
            try standardInput.fileHandleForWriting.write(contentsOf: Data("\(input)\n".utf8))
        }
        try standardInput.fileHandleForWriting.close()
        let text = try await Task.detached {
            let data = try output.fileHandleForReading.readToEnd() ?? Data()
            process.waitUntilExit()
            return String(decoding: data, as: UTF8.self)
        }.value
        guard process.terminationStatus == 0 else { throw EngineError() }
        return text
    }

    public func start(
        _ arguments: [String], onEvent: @escaping @MainActor (EngineEvent?) -> Void
    ) throws -> any EngineSession {
        let (process, input, output) = makeProcess(arguments)
        try process.run()
        Task {
            do {
                for try await line in output.fileHandleForReading.bytes.lines {
                    if let event = EngineEvent(line: line) { onEvent(event) }
                }
            } catch {
                // A failed read means the same as the end of the output.
            }
            onEvent(nil)
        }
        return ProcessSession(process: process, input: input, patience: patience)
    }

    private func makeProcess(_ arguments: [String]) -> (Process, input: Pipe, output: Pipe) {
        let process = Process()
        let (input, output) = (Pipe(), Pipe())
        process.executableURL = executable
        process.arguments = arguments
        process.standardInput = input
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
        return (process, input, output)
    }
}

/// The engine stops when its input closes, which also happens if this app crashes.
private struct ProcessSession: EngineSession {
    let process: Process
    let input: Pipe
    let patience: Duration

    private static let step = Duration.milliseconds(20)

    func stop() async {
        try? input.fileHandleForWriting.close()
        if await hasEnded() { return }
        process.terminate()
        if await hasEnded() { return }
        // It may be stuck while it holds the keyboard, and macOS gives that back when the process is gone.
        kill(process.processIdentifier, SIGKILL)
        _ = await hasEnded()
    }

    private func hasEnded() async -> Bool {
        let deadline = ContinuousClock.now + patience
        while process.isRunning, ContinuousClock.now < deadline { try? await Task.sleep(for: Self.step) }
        return !process.isRunning
    }
}
