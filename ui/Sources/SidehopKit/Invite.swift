import Foundation
import SystemConfiguration

/// The code that pairs another Mac: where this one is, and the secret.
public struct Invite: Equatable, Sendable {
    public let host: String
    public let secret: String

    private static let prefix = "sidehop"
    private static let secretLength = 64

    public init?(host: String, secret: String) {
        let isHost = !host.isEmpty && !host.hasPrefix("-")
            && host.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "-" || $0 == ".") }
        let isSecret = secret.count == Self.secretLength && secret.allSatisfy { $0.isASCII && $0.isHexDigit }
        guard isHost, isSecret else { return nil }
        self.host = host
        self.secret = secret
    }

    /// Reads a code, even if it comes with spaces or line breaks around it.
    public init?(code: String) {
        let fields = code.trimmingCharacters(in: .whitespacesAndNewlines).split(separator: ":")
        guard fields.count == 3, fields[0] == Self.prefix else { return nil }
        self.init(host: String(fields[1]), secret: String(fields[2]))
    }

    public var code: String { "\(Self.prefix):\(host):\(secret)" }

    /// The name that other Macs on the network find this one by.
    static func localHost() -> String? {
        (SCDynamicStoreCopyLocalHostName(nil) as String?).map { "\($0).local" }
    }
}
