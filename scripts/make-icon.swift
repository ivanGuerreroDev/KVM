// Draws the app's icon from the logo, at each size that macOS asks for. Usage: make-icon LOGO.svg OUTPUT.iconset

import AppKit

guard CommandLine.arguments.count == 3, let logo = NSImage(contentsOf: URL(filePath: CommandLine.arguments[1])) else {
    print("usage: make-icon LOGO.svg OUTPUT.iconset")
    exit(1)
}
let folder = URL(filePath: CommandLine.arguments[2])
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)

for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = points * scale
        let image = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels, bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)
        logo.draw(in: NSRect(x: 0, y: 0, width: pixels, height: pixels))
        let suffix = scale == 2 ? "@2x" : ""
        let file = folder.appending(path: "icon_\(points)x\(points)\(suffix).png")
        try image.representation(using: .png, properties: [:])!.write(to: file)
    }
}
