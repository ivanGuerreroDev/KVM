import AppKit
import SidehopKit
import Observation
import SwiftUI

/// The window and the menu bar. The app lives in the menu bar, and it is in the Dock only while its window is open.
@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate, NSWindowDelegate {
    private let model = AppModel(engine: ProcessEngine(executable: AppDelegate.engine))
    private let statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    private let stateItem = NSMenuItem(title: "", action: nil, keyEquivalent: "")
    private let toggleItem = NSMenuItem(title: "", action: #selector(toggle), keyEquivalent: "")
    private lazy var window = makeWindow()

    private static var engine: URL {
        Bundle.main.bundleURL.appending(path: "Contents/Helpers/sidehop-engine")
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.mainMenu = makeMainMenu()
        statusItem.menu = makeStatusMenu()
        updateStatusItem()
        // macOS only tells us this now, and not once the task below runs.
        let isAtLogin = Self.wasOpenedAtLogin()
        Task {
            await model.refresh()
            // Once it works by itself, opening at login shouldn't put a window in the way.
            let isSilent = model.step == .home && model.isOn && isAtLogin
            if !isSilent { showWindow() }
        }
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        showWindow()
        return false
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    func windowWillClose(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)
    }

    private static func wasOpenedAtLogin() -> Bool {
        let event = NSAppleEventManager.shared().currentAppleEvent
        return event?.eventID == kAEOpenApplication
            && event?.paramDescriptor(forKeyword: keyAEPropData)?.enumCodeValue == keyAELaunchedAsLogInItem
    }

    @objc private func showWindow() {
        NSApp.setActivationPolicy(.regular)
        window.makeKeyAndOrderFront(nil)
        NSApp.activate()
    }

    @objc private func toggle() {
        model.setOn(!model.isOn)
    }

    private func makeWindow() -> NSWindow {
        let window = NSWindow(
            contentRect: NSRect(origin: .zero, size: ContentView.size),
            styleMask: [.titled, .closable, .miniaturizable, .fullSizeContentView], backing: .buffered, defer: false)
        window.title = "Sidehop"
        window.titlebarAppearsTransparent = true
        window.titleVisibility = .hidden
        window.isMovableByWindowBackground = true
        window.isReleasedWhenClosed = false
        let content = NSHostingView(rootView: ContentView(model: model, system: MacServices()).ignoresSafeArea())
        // The content goes below the title bar, so it mustn't make the window taller to avoid it.
        content.sizingOptions = []
        window.contentView = content
        window.setContentSize(ContentView.size)
        window.delegate = self
        window.center()
        return window
    }

    private func makeStatusMenu() -> NSMenu {
        let menu = NSMenu()
        menu.autoenablesItems = false
        stateItem.isEnabled = false
        toggleItem.target = self
        let open = NSMenuItem(title: "Abrir Sidehop…", action: #selector(showWindow), keyEquivalent: "")
        open.target = self
        let quit = NSMenuItem(title: "Salir de Sidehop", action: #selector(NSApplication.terminate), keyEquivalent: "q")
        menu.items = [stateItem, toggleItem, .separator(), open, .separator(), quit]
        return menu
    }

    /// Without this menu, the usual shortcuts wouldn't work in the window.
    private func makeMainMenu() -> NSMenu {
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "Ocultar Sidehop", action: #selector(NSApplication.hide), keyEquivalent: "h")
        appMenu.addItem(.separator())
        appMenu.addItem(withTitle: "Salir de Sidehop", action: #selector(NSApplication.terminate), keyEquivalent: "q")
        let windowMenu = NSMenu(title: "Ventana")
        windowMenu.addItem(withTitle: "Cerrar", action: #selector(NSWindow.performClose), keyEquivalent: "w")
        windowMenu.addItem(withTitle: "Minimizar", action: #selector(NSWindow.performMiniaturize), keyEquivalent: "m")
        let menu = NSMenu()
        for submenu in [appMenu, windowMenu] {
            let item = NSMenuItem()
            item.submenu = submenu
            menu.addItem(item)
        }
        return menu
    }

    /// Runs again after each change of what it reads.
    private func updateStatusItem() {
        withObservationTracking {
            let (symbol, description) = switch model.status {
            case .off: ("keyboard", "Sidehop en pausa")
            case .waiting: ("keyboard.badge.ellipsis", "Esperando a la otra Mac")
            case .connected(isRemote: false): ("keyboard.fill", "Conectadas")
            case .connected(isRemote: true): ("cursorarrow.rays", "Estás en la otra Mac")
            }
            let isReady = model.step == .home
            statusItem.button?.image = NSImage(systemSymbolName: symbol, accessibilityDescription: description)
            statusItem.button?.appearsDisabled = model.status == .off
            stateItem.title = isReady ? description : "Falta terminar la configuración"
            toggleItem.title = model.isOn ? "Pausar" : "Reanudar"
            toggleItem.isHidden = !isReady
        } onChange: { [weak self] in
            Task { @MainActor in self?.updateStatusItem() }
        }
    }
}
