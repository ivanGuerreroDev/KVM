import AppKit
import ApplicationServices
import ServiceManagement

public enum SystemPermission: Sendable {
    case accessibility, inputMonitoring
}

/// What the screens need from macOS.
@MainActor
public protocol SystemServices {
    var opensAtLogin: Bool { get }
    /// Returns the setting as it is after trying.
    func setOpensAtLogin(_ opens: Bool) -> Bool
    func request(_ permission: SystemPermission)
    func copySecretly(_ text: String)
}

public struct MacServices: SystemServices {
    public init() {}

    public var opensAtLogin: Bool { SMAppService.mainApp.status == .enabled }

    public func setOpensAtLogin(_ opens: Bool) -> Bool {
        do {
            if opens { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch {
            // The user may have to approve it there, and otherwise it shows why it isn't allowed.
            SMAppService.openSystemSettingsLoginItems()
        }
        return opensAtLogin
    }

    /// Adds this app to the system's list, and shows the list.
    public func request(_ permission: SystemPermission) {
        let pane: String
        switch permission {
        case .accessibility:
            _ = CGRequestPostEventAccess()
            pane = "Privacy_Accessibility"
        case .inputMonitoring:
            _ = CGRequestListenEventAccess()
            pane = "Privacy_ListenEvent"
        }
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?\(pane)") {
            NSWorkspace.shared.open(url)
        }
    }

    /// Marks the text as private, so that clipboard managers don't keep it. See nspasteboard.org.
    public func copySecretly(_ text: String) {
        let pasteboard = NSPasteboard.general
        pasteboard.clearContents()
        pasteboard.setString(text, forType: .string)
        pasteboard.setString("", forType: NSPasteboard.PasteboardType("org.nspasteboard.ConcealedType"))
    }
}
