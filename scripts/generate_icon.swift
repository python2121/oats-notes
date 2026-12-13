// OatsNotes app icon generator — run from the repo root with: swift scripts/generate_icon.swift
// Draws the icon with CoreGraphics (reproducible, no image assets needed): a macOS-style
// rounded square in the app's warm charcoal, with the standard ~10% transparent margin, and
// the oat — the app's character — centred on it: a tilted honey grain with two eyes and the
// four-bar waveform as its voice. The grain's proportions are the ones `oat.rs` paints in the
// window (`crates/oats-ui/src/oat.rs`: BARS, ASPECT, TILT, the eyes, the voice line); keep
// the two in step. Writes assets/icon_1024.png.
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let size: CGFloat = 1024
let cs = CGColorSpace(name: CGColorSpace.sRGB)!
let ctx = CGContext(
    data: nil, width: Int(size), height: Int(size), bitsPerComponent: 8, bytesPerRow: 0,
    space: cs, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!

func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(
        srgbRed: CGFloat((hex >> 16) & 0xFF) / 255,
        green: CGFloat((hex >> 8) & 0xFF) / 255,
        blue: CGFloat(hex & 0xFF) / 255, alpha: alpha)
}

func gradient(_ colors: [CGColor]) -> CGGradient {
    CGGradient(colorsSpace: cs, colors: colors as CFArray, locations: nil)!
}

// ── Background: rounded square, 824 pt on the 1024 canvas (Apple's icon grid) ──
let inset: CGFloat = 100
let bg = CGRect(x: inset, y: inset, width: size - 2 * inset, height: size - 2 * inset)
let radius: CGFloat = bg.width * 0.225
let bgPath = CGPath(roundedRect: bg, cornerWidth: radius, cornerHeight: radius, transform: nil)

// soft drop shadow under the tile
ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -10), blur: 24, color: color(0x000000, 0.28))
ctx.addPath(bgPath)
ctx.setFillColor(color(0x252320))
ctx.fillPath()
ctx.restoreGState()

ctx.saveGState()
ctx.addPath(bgPath)
ctx.clip()
// the chrome colour at the top → the canvas colour at the bottom (the theme's warm ladder);
// CoreGraphics' y axis points up
ctx.drawLinearGradient(
    gradient([color(0x2d2b27), color(0x1b1a18)]),
    start: CGPoint(x: bg.midX, y: bg.maxY), end: CGPoint(x: bg.midX, y: bg.minY), options: [])
// a faint highlight along the top edge
ctx.drawLinearGradient(
    gradient([color(0xffffff, 0.10), color(0xffffff, 0)]),
    start: CGPoint(x: bg.midX, y: bg.maxY), end: CGPoint(x: bg.midX, y: bg.maxY - 220),
    options: [])
ctx.restoreGState()

// ── The oat (proportions shared with crates/oats-ui/src/oat.rs) ──────────────
let bars: [CGFloat] = [0.20, 0.38, 0.50, 0.28]  // oat::BARS
let aspect: CGFloat = 0.74                        // oat::ASPECT
let tilt: CGFloat = -0.22                         // oat::TILT (radians; y flipped below)
let eyeX: CGFloat = 0.13, eyeY: CGFloat = -0.17, eyeR: CGFloat = 0.045
let voiceY: CGFloat = 0.18
let height: CGFloat = 560
let center = CGPoint(x: size / 2, y: size / 2)
// `at` maps the oat's own (x right, y DOWN) coordinates, tilted, onto the canvas (y up)
func at(_ x: CGFloat, _ y: CGFloat) -> CGPoint {
    let c = cos(tilt), s = sin(tilt)
    return CGPoint(x: center.x + x * c - y * s, y: center.y - (x * s + y * c))
}
let rx = height * aspect / 2, ry = height / 2
let grain = CGMutablePath()
for i in 0..<120 {
    let a = CGFloat(i) / 120 * 2 * .pi
    let pinch = 1 - 0.08 * max(cos(2 * a), 0)  // a grain, not an egg: the ends pinched a touch
    let p = at(rx * cos(a) * pinch, ry * sin(a))
    if i == 0 { grain.move(to: p) } else { grain.addLine(to: p) }
}
grain.closeSubpath()
ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -8), blur: 18, color: color(0x000000, 0.35))
ctx.addPath(grain)
ctx.setFillColor(color(0xe6b450))  // Tokens::highlight
ctx.fillPath()
ctx.restoreGState()
// a soft top light on the grain
ctx.saveGState()
ctx.addPath(grain)
ctx.clip()
ctx.drawLinearGradient(
    gradient([color(0xffffff, 0.16), color(0xffffff, 0)]),
    start: CGPoint(x: center.x, y: center.y + ry), end: CGPoint(x: center.x, y: center.y), options: [])
ctx.restoreGState()

// eyes and the voice in the canvas ink
let ink = color(0x1b1a18)
ctx.setFillColor(ink)
for ex in [-eyeX, eyeX] {
    let e = at(ex * height, eyeY * height)
    let r = eyeR * height
    ctx.fillEllipse(in: CGRect(x: e.x - r, y: e.y - r, width: 2 * r, height: 2 * r))
}
let barW = height * 0.075
let gap = height * 0.09
let x0 = -1.5 * (barW + gap)
ctx.setStrokeColor(ink)
ctx.setLineWidth(barW)
ctx.setLineCap(.round)
for (i, h) in bars.enumerated() {
    let x = x0 + CGFloat(i) * (barW + gap)
    let half = h * height / 4
    ctx.move(to: at(x, voiceY * height - half))
    ctx.addLine(to: at(x, voiceY * height + half))
    ctx.strokePath()
}

// ── Write PNG ────────────────────────────────────────────────────────────────
let out = URL(fileURLWithPath: "assets/icon_1024.png")
try? FileManager.default.createDirectory(
    at: out.deletingLastPathComponent(), withIntermediateDirectories: true)
let image = ctx.makeImage()!
let dest = CGImageDestinationCreateWithURL(out as CFURL, UTType.png.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(dest, image, nil)
CGImageDestinationFinalize(dest)
print("wrote \(out.path)")
