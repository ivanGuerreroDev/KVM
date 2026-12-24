// Draws the app's icon: two screens and a pointer that crosses between them. Usage: make-icon OUTPUT.iconset

import AppKit

let folder = URL(filePath: CommandLine.arguments[1])
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)

func color(_ red: CGFloat, _ green: CGFloat, _ blue: CGFloat, _ alpha: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: red, green: green, blue: blue, alpha: alpha)
}

/// All measures are for a canvas of 1024 points, whose origin is at the bottom left.
func drawIcon() {
    let plate = NSBezierPath(roundedRect: NSRect(x: 100, y: 100, width: 824, height: 824), xRadius: 186, yRadius: 186)
    NSGradient(starting: color(0.30, 0.62, 1), ending: color(0.05, 0.30, 0.90))!.draw(in: plate, angle: -90)

    let back = NSBezierPath(roundedRect: NSRect(x: 200, y: 500, width: 390, height: 260), xRadius: 38, yRadius: 38)
    color(1, 1, 1, 0.38).setFill()
    back.fill()

    let front = NSBezierPath(roundedRect: NSRect(x: 400, y: 290, width: 430, height: 290), xRadius: 42, yRadius: 42)
    NSGraphicsContext.saveGraphicsState()
    let shadow = NSShadow()
    shadow.shadowColor = color(0, 0.08, 0.35, 0.45)
    shadow.shadowBlurRadius = 36
    shadow.shadowOffset = NSSize(width: 0, height: -10)
    shadow.set()
    NSColor.white.setFill()
    front.fill()
    NSGraphicsContext.restoreGraphicsState()

    // The usual pointer, with its tip at the origin.
    let points = [(0, 0), (0, -200), (46, -158), (76, -226), (112, -210), (82, -144), (144, -144)]
    let pointer = NSBezierPath()
    pointer.move(to: .zero)
    for (x, y) in points.dropFirst() { pointer.line(to: NSPoint(x: x, y: y)) }
    pointer.close()
    pointer.transform(using: AffineTransform(translationByX: 548, byY: 546))
    pointer.lineJoinStyle = .round
    pointer.lineWidth = 14
    color(0.05, 0.30, 0.90).set()
    pointer.stroke()
    pointer.fill()
}

for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = points * scale
        let image = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels, bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)
        NSGraphicsContext.current?.cgContext.scaleBy(x: CGFloat(pixels) / 1024, y: CGFloat(pixels) / 1024)
        drawIcon()
        let suffix = scale == 2 ? "@2x" : ""
        let file = folder.appending(path: "icon_\(points)x\(points)\(suffix).png")
        try image.representation(using: .png, properties: [:])!.write(to: file)
    }
}
