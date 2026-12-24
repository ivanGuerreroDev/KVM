import Foundation
import Observation

public enum Role: String, Sendable {
    /// Has the keyboard and the mouse.
    case server
    /// Is controlled from the server.
    case client
}

public enum Side: String, CaseIterable, Sendable {
    case left, right, top, bottom
}

public struct Permissions: Equatable, Sendable {
    public var canListen: Bool
    public var canPost: Bool

    public init(canListen: Bool, canPost: Bool) {
        self.canListen = canListen
        self.canPost = canPost
    }

    func areEnough(for role: Role) -> Bool {
        canPost && (canListen || role == .client)
    }
}

/// The app's state, and everything that the user can do.
@MainActor
@Observable
public final class AppModel {
    public enum Step: Equatable {
        case welcome, pairing
        /// The server couldn't make its secret.
        case broken
        case permissions, home
    }

    public enum Status: Equatable {
        case off
        /// On, and waiting for the other Mac.
        case waiting
        case connected(isRemote: Bool)
    }

    public private(set) var role: Role?
    public private(set) var side: Side
    public private(set) var isPaired = false
    public private(set) var permissions: Permissions?
    public private(set) var isOn: Bool
    public private(set) var status = Status.off
    public private(set) var problem: Problem?

    private var host: String?
    private let engine: any Engine
    private let defaults: UserDefaults
    private var session: (any EngineSession)?
    /// Changes with each start or stop, so that a late event from an old session is ignored.
    private var generation = 0
    /// Whether to start as soon as everything is ready, without waiting for the user to ask.
    private var startsWhenReady = true
    /// Ends when every earlier engine has, since each one holds the port and the keyboard until then.
    private var stopping: Task<Void, Never>?

    private enum Key {
        static let role = "role", side = "side", host = "host", isOn = "isOn"
    }

    public init(engine: any Engine, defaults: UserDefaults = .standard) {
        self.engine = engine
        self.defaults = defaults
        role = defaults.string(forKey: Key.role).flatMap(Role.init)
        side = defaults.string(forKey: Key.side).flatMap(Side.init) ?? .right
        host = defaults.string(forKey: Key.host)
        isOn = defaults.bool(forKey: Key.isOn)
    }

    public var step: Step {
        guard let role else { return .welcome }
        guard isPaired, role == .server || host != nil else { return role == .server ? .broken : .pairing }
        guard let permissions, permissions.areEnough(for: role) else { return .permissions }
        return .home
    }

    /// Reads what may have changed outside the app, and starts sharing if it was on.
    public func refresh() async {
        do {
            try await examine()
            // If someone deleted the secret, a server can always make another.
            if role == .server, !isPaired { try await prepareServer() }
        } catch {
            problem = .stopped
            return
        }
        if step == .home, isOn, session == nil, startsWhenReady { restart() }
    }

    private func prepareServer() async throws {
        _ = try await engine.run(["invite"], input: nil)
        try await examine()
    }

    private func examine() async throws {
        let answers = Set(try await engine.run(["doctor", "--ui"], input: nil).split(separator: "\n"))
        permissions = Permissions(
            canListen: answers.contains("listen\ttrue"), canPost: answers.contains("post\ttrue"))
        isPaired = answers.contains("paired\ttrue")
    }

    public func choose(_ role: Role) async {
        // This goes first, so that the next screen is already the right one. If it fails, that screen says so.
        if role == .server { try? await prepareServer() }
        self.role = role
        defaults.set(role.rawValue, forKey: Key.role)
        problem = nil
        if role == .server {
            await finishSetup()
        } else {
            isPaired = false
        }
    }

    /// Goes back to the first screen without forgetting anything.
    public func goBack() {
        role = nil
        problem = nil
        defaults.removeObject(forKey: Key.role)
    }

    /// The code for the other Mac. Not kept, since it has the secret.
    public func makeInvite() async -> Invite? {
        guard let secret = try? await engine.run(["invite"], input: nil), let host = Invite.localHost() else {
            return nil
        }
        return Invite(host: host, secret: secret.trimmingCharacters(in: .whitespacesAndNewlines))
    }

    /// Returns whether it worked.
    public func accept(_ invite: Invite) async -> Bool {
        do {
            _ = try await engine.run(["unpair"], input: nil)
            _ = try await engine.run(["pair"], input: invite.secret)
        } catch {
            return false
        }
        host = invite.host
        defaults.set(invite.host, forKey: Key.host)
        await finishSetup()
        return true
    }

    public func setOn(_ isOn: Bool) {
        self.isOn = isOn
        defaults.set(isOn, forKey: Key.isOn)
        problem = nil
        restart()
    }

    public func move(to side: Side) {
        guard side != self.side else { return }
        self.side = side
        defaults.set(side.rawValue, forKey: Key.side)
        if isOn { restart() }
    }

    /// Forgets the other Mac and starts from the first screen.
    public func reset() async {
        setOn(false)
        _ = try? await engine.run(["unpair"], input: nil)
        isPaired = false
        host = nil
        defaults.removeObject(forKey: Key.host)
        goBack()
    }

    /// Whoever finishes the setup wants to use it, so it starts by itself.
    private func finishSetup() async {
        isOn = true
        defaults.set(true, forKey: Key.isOn)
        startsWhenReady = true
        await refresh()
    }

    private func restart() {
        generation += 1
        startsWhenReady = false
        let current = generation
        let (previous, earlier) = (session, stopping)
        session = nil
        let stop = Task {
            await earlier?.value
            await previous?.stop()
        }
        stopping = stop
        status = isOn ? .waiting : .off
        Task { [weak self] in
            await stop.value
            guard let self, current == generation, isOn, let arguments else { return }
            do {
                session = try engine.start(arguments) { [weak self] event in
                    guard let self, current == self.generation else { return }
                    self.handle(event)
                }
            } catch {
                handle(nil)
            }
        }
    }

    private var arguments: [String]? {
        switch role {
        case .server: ["serve", "--ui", "--side", side.rawValue]
        case .client: host.map { ["connect", "--ui", $0] }
        case nil: nil
        }
    }

    private func handle(_ event: EngineEvent?) {
        switch event {
        case .listening:
            status = .waiting
        case .connected:
            status = .connected(isRemote: false)
            problem = nil
        case .disconnected:
            status = .waiting
        case .focus(let isRemote):
            if case .connected = status { status = .connected(isRemote: isRemote) }
        case .problem(let problem):
            self.problem = problem
        case nil:
            engineEnded()
        }
    }

    private func engineEnded() {
        session = nil
        status = .off
        if problem == .permission {
            // It stays on, so that sharing starts as soon as the user allows it.
            problem = nil
            permissions = Permissions(canListen: false, canPost: false)
            startsWhenReady = true
            return
        }
        isOn = false
        if problem != .portInUse { problem = .stopped }
    }
}
