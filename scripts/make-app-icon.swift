// Render the existing quill mark as a Rosewood macOS app icon.
// Run: swift -module-cache-path /tmp/verse-swift-cache scripts/make-app-icon.swift target/Verse.iconset
import AppKit
let destination = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "target/Verse.iconset"
try FileManager.default.createDirectory(atPath: destination, withIntermediateDirectories: true)
func color(_ hex: UInt32) -> NSColor {
    NSColor(srgbRed: CGFloat((hex >> 16) & 255) / 255, green: CGFloat((hex >> 8) & 255) / 255,
            blue: CGFloat(hex & 255) / 255, alpha: 1)
}
func render(_ size: Int, _ name: String) throws {
    let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size,
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
    let context = NSGraphicsContext.current!.cgContext
    context.scaleBy(x: CGFloat(size)/1024, y: CGFloat(size)/1024)
    color(0x292120).setFill()
    NSBezierPath(roundedRect: NSRect(x: 100, y: 100, width: 824, height: 824), xRadius: 184, yRadius: 184).fill()
    // Same paths as assets/icons/quill.svg, in its original 24-unit view box.
    context.translateBy(x: 176, y: 848)
    context.scaleBy(x: 28, y: -28)
    context.setStrokeColor(color(0xEDB4A1).cgColor)
    context.setLineWidth(size <= 32 ? 1.9 : 1.7)
    context.setLineCap(.round); context.setLineJoin(.round)
    context.move(to: CGPoint(x: 20.5, y: 3.5))
    context.addCurve(to: CGPoint(x: 7.5, y: 10.5), control1: CGPoint(x: 15, y: 2), control2: CGPoint(x: 9, y: 5))
    context.addLine(to: CGPoint(x: 6, y: 18))
    context.addLine(to: CGPoint(x: 13.5, y: 16.5))
    context.addCurve(to: CGPoint(x: 20.5, y: 3.5), control1: CGPoint(x: 19, y: 15), control2: CGPoint(x: 22, y: 9))
    context.closePath()
    context.move(to: CGPoint(x: 3, y: 21)); context.addLine(to: CGPoint(x: 17, y: 7))
    context.move(to: CGPoint(x: 10, y: 14)); context.addLine(to: CGPoint(x: 15, y: 14))
    context.move(to: CGPoint(x: 13, y: 11)); context.addLine(to: CGPoint(x: 13, y: 7))
    context.strokePath()
    NSGraphicsContext.restoreGraphicsState()
    let png = bitmap.representation(using: .png, properties: [:])!
    try png.write(to: URL(fileURLWithPath: destination).appendingPathComponent(name))
}
for base in [16, 32, 128, 256, 512] {
    try render(base, "icon_\(base)x\(base).png")
    try render(base * 2, "icon_\(base)x\(base)@2x.png")
}
