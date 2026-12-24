/// What the engine reports, one line at a time. `docs/ARCHITECTURE.md` lists the lines.
public enum EngineEvent: Equatable, Sendable {
    case listening
    case connected
    case disconnected
    case focus(isRemote: Bool)
    case problem(Problem)

    /// Returns `nil` for a line that this version doesn't know.
    public init?(line: String) {
        let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
        switch (fields.first, fields.dropFirst().first) {
        case ("listening", _): self = .listening
        case ("connected", _): self = .connected
        case ("disconnected", _): self = .disconnected
        case ("focus", "remote"): self = .focus(isRemote: true)
        case ("focus", "local"): self = .focus(isRemote: false)
        case ("problem", let code?): self = .problem(Problem(rawValue: String(code)) ?? .other)
        default: return nil
        }
    }
}

public enum Problem: String, Sendable {
    case wrongSecret = "wrong-secret"
    case unreachable
    case portInUse = "port-in-use"
    case permission
    case version
    case other
    /// The engine stopped by itself or couldn't start.
    case stopped

    /// `nil` for what the engine solves by itself, such as a short loss of the network.
    func explanation(for role: Role) -> String? {
        switch (self, role) {
        case (.wrongSecret, .server): "Una Mac intentó conectarse con otro código. Cópialo de nuevo y pégalo en ella."
        case (.wrongSecret, .client): "El código ya no coincide. Empieza de nuevo y pega el código actual."
        case (.unreachable, _): "Comprueba que la otra Mac comparte y está en la misma red, y permite Sidehop en Ajustes > Privacidad y seguridad > Red local."
        case (.portInUse, _): "Sidehop ya se está ejecutando en esta Mac, quizás en una terminal."
        case (.permission, _): "Falta un permiso de macOS."
        case (.version, _): "Las dos Mac tienen versiones distintas de Sidehop. Actualiza ambas."
        case (.stopped, _): "Sidehop se detuvo. Vuelve a intentarlo."
        case (.other, _): nil
        }
    }
}
