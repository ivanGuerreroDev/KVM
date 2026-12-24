import SwiftUI

/// The screen for every day: what is happening, and one button.
struct HomeView: View {
    let model: AppModel
    let role: Role
    let system: any SystemServices

    @State private var isCopied = false
    @State private var opensAtLogin = false
    @State private var isConfirmingReset = false

    var body: some View {
        VStack(spacing: 0) {
            DeskView(
                side: role == .server ? model.side : .left,
                status: shownStatus,
                thisMac: "Esta Mac",
                otherMac: "La otra Mac",
                onMove: role == .server ? { model.move(to: $0) } : nil
            )
            statusText.padding(.top, 8)
            Spacer(minLength: 12)
            actions.controlSize(.large)
            options.padding(.top, 14)
        }
        .onAppear { opensAtLogin = system.opensAtLogin }
        .confirmationDialog("¿Empezar de nuevo?", isPresented: $isConfirmingReset) {
            Button("Empezar de nuevo", role: .destructive) { Task { await model.reset() } }
            Button("Cancelar", role: .cancel) {}
        } message: {
            Text("Esta Mac olvidará a la otra, y tendrás que conectarlas otra vez.")
        }
    }

    /// The first button is what the user most likely wants next.
    private var actions: some View {
        HStack(spacing: 10) {
            if role == .server, model.status == .waiting {
                Button(action: copyCode) {
                    Label(isCopied ? "Copiado" : "Copiar código", systemImage: isCopied ? "checkmark" : "doc.on.doc")
                        .contentTransition(.symbolEffect(.replace))
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(.defaultAction)
            }
            if model.isOn {
                Button {
                    model.setOn(false)
                } label: {
                    Text("Pausar").frame(maxWidth: .infinity)
                }
                .buttonStyle(.bordered)
            } else {
                Button {
                    model.setOn(true)
                } label: {
                    Text(role == .server ? "Compartir teclado y mouse" : "Conectar").frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(.defaultAction)
            }
        }
    }

    /// On the client, the pointer is here when the server says that it is remote.
    private var shownStatus: AppModel.Status {
        guard role == .client, case .connected = model.status else { return model.status }
        return .connected(isRemote: false)
    }

    private var statusText: some View {
        let explanation = model.problem?.explanation(for: role)
        return VStack(spacing: 4) {
            Text(title).font(.title2.bold()).contentTransition(.opacity)
            Group {
                if let explanation {
                    Text("\(Image(systemName: "exclamationmark.triangle.fill")) ").foregroundStyle(.orange)
                        + Text(explanation)
                } else {
                    Text(hint).foregroundStyle(.secondary)
                }
            }
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .frame(minHeight: 36, alignment: .top)
        }
        .animation(.easeOut(duration: 0.15), value: model.status)
        .animation(.easeOut(duration: 0.15), value: model.problem)
        .accessibilityElement(children: .combine)
    }

    private var title: String {
        switch (model.status, role) {
        case (.off, _): "En pausa"
        case (.waiting, .server): "Esperando a la otra Mac"
        case (.waiting, .client): "Buscando la otra Mac"
        case (.connected(isRemote: true), .server): "Estás en la otra Mac"
        case (.connected, _): "Conectadas"
        }
    }

    private var hint: String {
        switch (model.status, role) {
        case (.off, .server): "Tu teclado y tu mouse solo funcionan en esta Mac."
        case (.off, .client): "La otra Mac no puede controlar esta."
        case (.waiting, .server): "Copia el código y pégalo en Sidehop en la otra Mac."
        case (.waiting, .client): "Abre Sidehop en la Mac que tiene el teclado."
        case (.connected(isRemote: true), .server): "Para volver, cruza el mismo borde o pulsa ⌃⌥⌘ Esc."
        case (.connected, .server): "Empuja el puntero contra el borde \(model.side.edge) para pasar a la otra."
        case (.connected, .client): "Esta Mac recibe el teclado, el mouse y el portapapeles."
        }
    }

    private var options: some View {
        VStack(spacing: 0) {
            Toggle(isOn: $opensAtLogin) {
                Text("Abrir al iniciar sesión").frame(maxWidth: .infinity, alignment: .leading)
            }
            .toggleStyle(.switch)
            .controlSize(.small)
            .padding(.vertical, 9)
            .onChange(of: opensAtLogin) { _, opens in
                if opens != system.opensAtLogin { opensAtLogin = system.setOpensAtLogin(opens) }
            }
            Divider()
            HStack {
                Text("Conectar con otra Mac")
                Spacer()
                Button("Empezar de nuevo…") { isConfirmingReset = true }
            }
            .padding(.vertical, 9)
        }
        .padding(.horizontal, 14)
        .cardBackground()
    }

    private func copyCode() {
        Task {
            guard let invite = await model.makeInvite() else { return }
            system.copySecretly(invite.code)
            isCopied = true
            try? await Task.sleep(for: .seconds(2))
            isCopied = false
        }
    }
}
