// Draws each screen, in light and dark, to PNG files in the folder given as the argument.

import AppKit
import SidehopKit
import SwiftUI

private let secret = String(repeating: "0f", count: 32)

@MainActor
private final class SampleEngine: Engine {
    var report = "listen\ttrue\npost\ttrue\npaired\ttrue\n"
    var send: (@MainActor (EngineEvent?) -> Void)?

    func run(_ arguments: [String], input: String?) async throws -> String {
        arguments == ["invite"] ? secret : report
    }

    func start(
        _ arguments: [String], onEvent: @escaping @MainActor (EngineEvent?) -> Void
    ) throws -> any EngineSession {
        send = onEvent
        return Session()
    }

    struct Session: EngineSession { func stop() async {} }
}

private struct SampleServices: SystemServices {
    let opensAtLogin = true
    func setOpensAtLogin(_ opens: Bool) -> Bool { opens }
    func request(_ permission: SystemPermission) {}
    func copySecretly(_ text: String) {}
}

private struct Sample {
    let name: String
    var role: Role?
    var report: String?
    var side = Side.right
    var events: [EngineEvent] = []
    var isPaused = false
}

private let samples = [
    Sample(name: "1-welcome"),
    Sample(name: "2-pairing", role: .client, report: "listen\ttrue\npost\ttrue\npaired\tfalse\n"),
    Sample(name: "3-permissions", role: .server, report: "listen\tfalse\npost\ttrue\npaired\ttrue\n"),
    Sample(name: "4-waiting", role: .server),
    Sample(name: "5-connected", role: .server, side: .left, events: [.connected]),
    Sample(name: "6-remote", role: .server, events: [.connected, .focus(isRemote: true)]),
    Sample(name: "7-problem", role: .server, events: [.problem(.wrongSecret), .disconnected]),
    Sample(name: "8-paused", role: .server, isPaused: true),
    Sample(name: "9-client", role: .client, events: [.connected]),
]

@MainActor
private func draw(_ sample: Sample, _ appearance: NSAppearance.Name, to folder: URL) async throws {
    let suite = "sidehop-snapshots"
    guard let defaults = UserDefaults(suiteName: suite) else { return }
    defaults.removePersistentDomain(forName: suite)
    let engine = SampleEngine()
    if let report = sample.report { engine.report = report }
    let model = AppModel(engine: engine, defaults: defaults)
    if let role = sample.role { await model.choose(role) }
    if sample.role == .client, sample.report == nil, let invite = Invite(host: "otra.local", secret: secret) {
        _ = await model.accept(invite)
    }
    model.move(to: sample.side)
    try await Task.sleep(for: .milliseconds(100))
    sample.events.forEach { engine.send?($0) }
    if sample.isPaused { model.setOn(false) }

    let window = NSWindow(
        contentRect: NSRect(origin: .zero, size: ContentView.size), styleMask: .borderless, backing: .buffered,
        defer: false)
    window.isReleasedWhenClosed = false
    window.appearance = NSAppearance(named: appearance)
    let content = ContentView(model: model, system: SampleServices()).background(Color(nsColor: .windowBackgroundColor))
    let view = NSHostingView(rootView: content)
    window.contentView = view
    view.layoutSubtreeIfNeeded()
    try await Task.sleep(for: .milliseconds(600))
    guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return }
    view.cacheDisplay(in: view.bounds, to: image)
    let suffix = appearance == .darkAqua ? "dark" : "light"
    try image.representation(using: .png, properties: [:])?.write(
        to: folder.appending(path: "\(sample.name)-\(suffix).png"))
}

guard CommandLine.arguments.count == 2 else {
    print("usage: Snapshots FOLDER")
    exit(1)
}
let folder = URL(filePath: CommandLine.arguments[1])
NSApplication.shared.setActivationPolicy(.prohibited)
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
for sample in samples {
    for appearance in [NSAppearance.Name.aqua, .darkAqua] { try await draw(sample, appearance, to: folder) }
}
