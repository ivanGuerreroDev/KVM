import SwiftUI

/// Both Macs as they sit on the desk. On the server, a click on an empty place moves the other Mac there.
struct DeskView: View {
    let side: Side
    let status: AppModel.Status
    let thisMac: String
    let otherMac: String
    var onMove: ((Side) -> Void)?

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hovered: Side?

    private enum Metric {
        static let screen = CGSize(width: 116, height: 74)
        static let gap: CGFloat = 10
        static let corner: CGFloat = 10
        static let height: CGFloat = 256
        static let pointer: CGFloat = 20
    }

    private var isConnected: Bool {
        if case .connected = status { true } else { false }
    }

    private var isRemote: Bool { status == .connected(isRemote: true) }

    var body: some View {
        ZStack {
            if let onMove {
                ForEach(Side.allCases.filter { $0 != side }, id: \.self) { place in
                    emptyPlace(place, onMove: onMove)
                }
            }
            screen(name: otherMac, isActive: isRemote, isDimmed: !isConnected).offset(offset(of: side))
            screen(name: thisMac, isActive: !isRemote && status != .off, isDimmed: false)
            pointer
        }
        // With nothing to choose, the two screens are all there is to see, so they go in the middle.
        .offset(onMove == nil ? half(offset(of: side)) : .zero)
        .frame(maxWidth: .infinity)
        .frame(height: Metric.height)
        .animation(reduceMotion ? nil : .spring(duration: 0.4, bounce: 0.2), value: side)
        .animation(reduceMotion ? nil : .spring(duration: 0.35, bounce: 0.15), value: status)
        .animation(.easeOut(duration: 0.12), value: hovered)
    }

    private func screen(name: String, isActive: Bool, isDimmed: Bool) -> some View {
        let shape = RoundedRectangle(cornerRadius: Metric.corner, style: .continuous)
        return Text(name)
            .font(.callout.weight(.medium))
            .foregroundStyle(isActive ? AnyShapeStyle(.white) : AnyShapeStyle(.secondary))
            .frame(width: Metric.screen.width, height: Metric.screen.height)
            .background(isActive ? AnyShapeStyle(Color.accentColor.gradient) : AnyShapeStyle(.quaternary), in: shape)
            .overlay(shape.strokeBorder(.separator))
            .opacity(isDimmed ? 0.55 : 1)
            .accessibilityElement(children: .combine)
            .accessibilityValue(isActive ? "Tiene el puntero" : "")
    }

    private func emptyPlace(_ place: Side, onMove: @escaping (Side) -> Void) -> some View {
        let shape = RoundedRectangle(cornerRadius: Metric.corner, style: .continuous)
        let isHovered = hovered == place
        return Button {
            onMove(place)
        } label: {
            shape
                .strokeBorder(
                    isHovered ? AnyShapeStyle(Color.accentColor) : AnyShapeStyle(.tertiary),
                    style: StrokeStyle(lineWidth: 1.5, dash: [5, 4])
                )
                .background(Color.accentColor.opacity(isHovered ? 0.1 : 0), in: shape)
                .frame(width: Metric.screen.width, height: Metric.screen.height)
                .overlay {
                    Text("Mover aquí")
                        .font(.callout)
                        .foregroundStyle(Color.accentColor)
                        .opacity(isHovered ? 1 : 0)
                }
                .contentShape(shape)
        }
        .buttonStyle(.plain)
        .onHover { hovered = $0 ? place : nil }
        .help("Mover la otra Mac \(place.phrase)")
        .accessibilityLabel("Mover la otra Mac \(place.phrase)")
        .offset(offset(of: place))
    }

    private var pointer: some View {
        Image(systemName: "cursorarrow")
            .font(.system(size: Metric.pointer, weight: .semibold))
            .foregroundStyle(.white)
            .shadow(color: .black.opacity(0.4), radius: 2, y: 1)
            .offset(isRemote ? offset(of: side) : .zero)
            .offset(x: Metric.screen.width / 2 - 18, y: Metric.screen.height / 2 - 16)
            .opacity(isConnected ? 1 : 0)
            .accessibilityHidden(true)
    }

    private func half(_ offset: CGSize) -> CGSize {
        CGSize(width: -offset.width / 2, height: -offset.height / 2)
    }

    private func offset(of side: Side) -> CGSize {
        let (x, y) = (Metric.screen.width + Metric.gap, Metric.screen.height + Metric.gap)
        return switch side {
        case .left: CGSize(width: -x, height: 0)
        case .right: CGSize(width: x, height: 0)
        case .top: CGSize(width: 0, height: -y)
        case .bottom: CGSize(width: 0, height: y)
        }
    }
}

extension Side {
    var phrase: String {
        switch self {
        case .left: "a la izquierda"
        case .right: "a la derecha"
        case .top: "arriba"
        case .bottom: "abajo"
        }
    }

    var edge: String {
        switch self {
        case .left: "izquierdo"
        case .right: "derecho"
        case .top: "superior"
        case .bottom: "inferior"
        }
    }
}
