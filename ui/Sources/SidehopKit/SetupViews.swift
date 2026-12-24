import AppKit
import SwiftUI

/// The title of each step of the setup, with its content below.
struct StepLayout<Content: View>: View {
    let symbol: String
    let title: String
    let text: String
    @ViewBuilder let content: Content

    var body: some View {
        VStack(spacing: 0) {
            Spacer()
            Image(systemName: symbol)
                .font(.system(size: 44, weight: .medium))
                .foregroundStyle(Color.accentColor)
                .frame(height: 56)
                .accessibilityHidden(true)
            Text(title)
                .font(.title2.bold())
                .padding(.top, 14)
            Text(text)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 6)
            Spacer()
            content
            Spacer()
        }
        .multilineTextAlignment(.center)
    }
}

struct WelcomeView: View {
    let onChoose: (Role) -> Void

    var body: some View {
        StepLayout(
            symbol: "keyboard",
            title: "Un teclado para tus dos Mac",
            text: "Instala Sidehop en ambas. ¿Qué es esta Mac?"
        ) {
            VStack(spacing: 10) {
                ChoiceButton(
                    symbol: "keyboard.fill", title: "La que tiene el teclado y el mouse",
                    text: "Desde aquí controlarás la otra."
                ) { onChoose(.server) }
                ChoiceButton(
                    symbol: "display", title: "La otra Mac",
                    text: "Recibirá el teclado, el mouse y el portapapeles."
                ) { onChoose(.client) }
            }
        }
    }
}

private struct ChoiceButton: View {
    let symbol: String
    let title: String
    let text: String
    let action: () -> Void

    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 14) {
                Image(systemName: symbol)
                    .font(.title2)
                    .foregroundStyle(Color.accentColor)
                    .frame(width: 34)
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).font(.headline)
                    Text(text).font(.callout).foregroundStyle(.secondary)
                }
                Spacer(minLength: 0)
                Image(systemName: "chevron.right").foregroundStyle(.tertiary)
            }
            .multilineTextAlignment(.leading)
            .padding(14)
            .cardBackground(isHighlighted: isHovered)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { isHovered = $0 }
        .animation(.easeOut(duration: 0.12), value: isHovered)
    }
}

struct PairingView: View {
    let onAccept: (Invite) async -> Bool
    let onBack: () -> Void

    @State private var error: String?
    @State private var isWorking = false

    var body: some View {
        StepLayout(
            symbol: "link",
            title: "Conecta con la otra Mac",
            text: "En la Mac que tiene el teclado, abre Sidehop y pulsa «Copiar código». Luego pégalo aquí."
        ) {
            VStack(spacing: 12) {
                Button {
                    paste()
                } label: {
                    Label("Pegar código", systemImage: "doc.on.clipboard").frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.large)
                .keyboardShortcut("v")
                .disabled(isWorking)

                Text(error ?? "Si ambas Mac usan la misma cuenta de Apple, lo que copias en una se puede pegar en la otra.")
                    .font(.callout)
                    .foregroundStyle(error == nil ? AnyShapeStyle(.secondary) : AnyShapeStyle(.red))
                    .frame(minHeight: 48, alignment: .top)

                Button("Atrás", action: onBack).buttonStyle(.link)
            }
        }
        .animation(.easeOut(duration: 0.15), value: error)
    }

    private func paste() {
        guard let invite = Invite(code: NSPasteboard.general.string(forType: .string) ?? "") else {
            error = "Lo que copiaste no es un código de Sidehop. Cópialo otra vez en la Mac del teclado."
            return
        }
        isWorking = true
        error = nil
        Task {
            if await !onAccept(invite) { error = "No se pudo guardar el código. Vuelve a intentarlo." }
            isWorking = false
        }
    }
}

struct PermissionsView: View {
    let role: Role
    let permissions: Permissions?
    let onAllow: (SystemPermission) -> Void
    let onBack: () -> Void

    var body: some View {
        StepLayout(
            symbol: "lock.shield",
            title: role == .server ? "Dos permisos y listo" : "Un permiso y listo",
            text: "macOS los pide para que ninguna app use tu teclado sin que lo sepas. Activa Sidehop en la lista que se abre."
        ) {
            VStack(spacing: 10) {
                PermissionRow(
                    title: "Accesibilidad",
                    text: role == .server ? "Para pasar el teclado y el mouse a la otra Mac" : "Para mover el puntero y escribir aquí",
                    isAllowed: permissions?.canPost == true
                ) { onAllow(.accessibility) }
                if role == .server {
                    PermissionRow(
                        title: "Monitoreo de entrada", text: "Para saber qué tecla presionas",
                        isAllowed: permissions?.canListen == true
                    ) { onAllow(.inputMonitoring) }
                }
                Text("Esta pantalla avanza sola. Si Sidehop ya aparece activado y no avanza, quítalo de la lista con «−» y permítelo otra vez.")
                    .font(.callout)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 6)
                Button("Atrás", action: onBack).buttonStyle(.link)
            }
        }
    }
}

struct BrokenView: View {
    let onReset: () -> Void

    var body: some View {
        StepLayout(
            symbol: "exclamationmark.triangle",
            title: "No se pudo crear el código",
            text: "El archivo que lo guarda está dañado o no se puede leer. Al empezar de nuevo se crea otro."
        ) {
            Button(action: onReset) { Text("Empezar de nuevo").frame(maxWidth: .infinity) }
                .buttonStyle(.borderedProminent)
                .controlSize(.large)
                .keyboardShortcut(.defaultAction)
        }
    }
}

private struct PermissionRow: View {
    let title: String
    let text: String
    let isAllowed: Bool
    let onAllow: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.headline)
                Text(text).font(.callout).foregroundStyle(.secondary)
            }
            .multilineTextAlignment(.leading)
            Spacer(minLength: 8)
            if isAllowed {
                Image(systemName: "checkmark.circle.fill")
                    .font(.title2)
                    .foregroundStyle(.green)
                    .transition(.scale.combined(with: .opacity))
                    .accessibilityLabel("Permitido")
            } else {
                Button("Permitir…", action: onAllow)
            }
        }
        .padding(14)
        .cardBackground()
        .animation(.spring(duration: 0.3), value: isAllowed)
    }
}

extension View {
    func cardBackground(isHighlighted: Bool = false) -> some View {
        let shape = RoundedRectangle(cornerRadius: 12, style: .continuous)
        return background(isHighlighted ? AnyShapeStyle(.quaternary) : AnyShapeStyle(.quinary), in: shape)
            .overlay(shape.strokeBorder(.separator.opacity(0.6)))
    }
}
