import SwiftUI

public struct ContentView: View {
    private let model: AppModel
    private let system: any SystemServices

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public static let size = CGSize(width: 440, height: 580)
    /// Permissions change in System Settings, which doesn't tell us.
    private static let checkInterval = Duration.seconds(1)

    public init(model: AppModel, system: any SystemServices) {
        self.model = model
        self.system = system
    }

    public var body: some View {
        ZStack {
            step
                .id(model.step)
                .transition(
                    reduceMotion
                        ? .opacity
                        : .asymmetric(
                            insertion: .offset(x: 40).combined(with: .opacity),
                            removal: .offset(x: -40).combined(with: .opacity)))
        }
        .padding(.horizontal, 28)
        .padding(.top, 36)
        .padding(.bottom, 24)
        .frame(width: Self.size.width, height: Self.size.height)
        .animation(.spring(duration: 0.35, bounce: 0), value: model.step)
        .task(id: model.step) {
            while model.step == .permissions, !Task.isCancelled {
                await model.refresh()
                try? await Task.sleep(for: Self.checkInterval)
            }
        }
    }

    @ViewBuilder private var step: some View {
        switch (model.step, model.role) {
        case (.pairing, _):
            PairingView(onAccept: model.accept, onBack: model.goBack)
        case (.broken, _):
            BrokenView { Task { await model.reset() } }
        case (.permissions, let role?):
            PermissionsView(role: role, permissions: model.permissions, onAllow: system.request, onBack: model.goBack)
        case (.home, let role?):
            HomeView(model: model, role: role, system: system)
        default:
            WelcomeView { role in Task { await model.choose(role) } }
        }
    }
}
