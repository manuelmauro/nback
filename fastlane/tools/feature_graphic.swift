// Draws the Google Play feature graphic (1024x500): the floating board, cropped
// from a 1206x2622 iPhone simulator frame of the "Spot the repeat" how-to-play
// step, next to the title in Rajdhani.
//
// Run from the repo root (macOS, Xcode command line tools):
//
//   swift fastlane/tools/feature_graphic.swift <frame.png> \
//       fastlane/metadata/android/en-US/images/featureGraphic.png assets/fonts
import AppKit
import CoreText

let args = CommandLine.arguments
guard args.count == 4 else {
    print("usage: swift feature_graphic.swift <frame.png> <out.png> <fonts dir>")
    exit(1)
}
let (framePath, out, fonts) = (args[1], args[2], args[3])
for f in ["Rajdhani-Bold.ttf", "Rajdhani-SemiBold.ttf"] {
    CTFontManagerRegisterFontsForURL(URL(fileURLWithPath: fonts + "/" + f) as CFURL, .process, nil)
}

let W = 1024.0, H = 500.0
let bg = NSColor(srgbRed: 0.055, green: 0.027, blue: 0.11, alpha: 1)
let purple = NSColor(srgbRed: 0.63, green: 0.52, blue: 1, alpha: 1)
let pink = NSColor(srgbRed: 1, green: 0.30, blue: 0.75, alpha: 1)

// The board with its rings: x 0..1206, y 420..1600 of the frame (origin top-left).
// The game's background colour is subtracted so that, drawn in screen mode, only
// the board, rings and stars add light and no edge of the crop shows.
let crop = (x: 0, y: 420, w: 1206, h: 1180)
let frameRep = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: framePath)))!
let board = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: crop.w, pixelsHigh: crop.h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
let gameBg = [0.15, 0.10, 0.23]
let px = board.bitmapData!
for y in 0..<crop.h {
    for x in 0..<crop.w {
        let c = frameRep.colorAt(x: crop.x + x, y: crop.y + y)!.usingColorSpace(.sRGB)!
        let v = zip([c.redComponent, c.greenComponent, c.blueComponent], gameBg).map { max(0, ($0 - $1) / (1 - $1)) }
        let i = y * board.bytesPerRow + x * 4
        for k in 0..<3 { px[i + k] = UInt8((v[k] * 255).rounded()) }
        px[i + 3] = 255
    }
}

let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(W), pixelsHigh: Int(H), bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let ctx = NSGraphicsContext.current!.cgContext

// Background: the game's deep purple, with a soft glow behind the board.
let boardH = 470.0, boardW = boardH * Double(crop.w) / Double(crop.h)
let boardRect = NSRect(x: 765 - boardW / 2, y: (H - boardH) / 2, width: boardW, height: boardH)
bg.setFill()
NSRect(x: 0, y: 0, width: W, height: H).fill()
let glow = NSGradient(colors: [NSColor(srgbRed: 0.20, green: 0.09, blue: 0.33, alpha: 1), bg])!
glow.draw(fromCenter: NSPoint(x: boardRect.midX, y: H / 2), radius: 0, toCenter: NSPoint(x: boardRect.midX, y: H / 2), radius: 330, options: [])

// Stars, deterministic.
var seed: UInt64 = 7
func rnd() -> Double { seed = seed &* 6364136223846793005 &+ 1442695040888963407; return Double(seed >> 33) / Double(1 << 31) }
let starColors = [NSColor(srgbRed: 0.75, green: 0.7, blue: 1, alpha: 0.7), NSColor(srgbRed: 1, green: 0.4, blue: 0.75, alpha: 0.6), NSColor(srgbRed: 0.5, green: 1, blue: 0.75, alpha: 0.6)]
for _ in 0..<70 {
    let r = 0.6 + rnd() * 1.6
    starColors[Int(rnd() * 3) % 3].setFill()
    NSBezierPath(ovalIn: NSRect(x: rnd() * W, y: rnd() * H, width: r, height: r)).fill()
}

// The board, feathered at the far edges of the crop.
ctx.saveGState()
let mask = CGContext(data: nil, width: Int(W), height: Int(H), bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0)!
let grad = CGGradient(colorsSpace: CGColorSpaceCreateDeviceGray(), colors: [CGColor(gray: 1, alpha: 1), CGColor(gray: 1, alpha: 1), CGColor(gray: 0, alpha: 1)] as CFArray, locations: [0, 0.72, 1])!
let center = CGPoint(x: boardRect.midX, y: boardRect.midY)
mask.drawRadialGradient(grad, startCenter: center, startRadius: 0, endCenter: center, endRadius: boardH * 0.6, options: [])
ctx.clip(to: CGRect(x: 0, y: 0, width: W, height: H), mask: mask.makeImage()!)
NSImage(cgImage: board.cgImage!, size: NSSize(width: crop.w, height: crop.h)).draw(in: boardRect, from: .zero, operation: .screen, fraction: 1)
ctx.restoreGState()

// Title, like the menu: purple with a pink N.
func font(_ name: String, _ size: Double) -> NSFont { NSFont(name: name, size: size)! }
NSAttributedString(string: "WORKING MEMORY TRAINER", attributes: [.font: font("Rajdhani-SemiBold", 24), .foregroundColor: NSColor(srgbRed: 0.72, green: 0.68, blue: 0.9, alpha: 1), .kern: 5]).draw(at: NSPoint(x: 60, y: 318))
let title = NSMutableAttributedString()
for (s, c) in [("DUAL ", purple), ("N", pink)] {
    title.append(NSAttributedString(string: s, attributes: [.font: font("Rajdhani-Bold", 112), .foregroundColor: c, .kern: 6]))
}
let shadow = NSShadow()
shadow.shadowBlurRadius = 18
shadow.shadowOffset = .zero
shadow.shadowColor = purple.withAlphaComponent(0.6)
shadow.set()
title.draw(at: NSPoint(x: 54, y: 190))
NSAttributedString(string: "BACK", attributes: [.font: font("Rajdhani-Bold", 112), .foregroundColor: purple, .kern: 6]).draw(at: NSPoint(x: 54, y: 82))
NSGraphicsContext.restoreGraphicsState()

// Play wants a 24-bit PNG (no alpha) for the feature graphic.
let opaque = CGContext(data: nil, width: Int(W), height: Int(H), bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
opaque.draw(rep.cgImage!, in: CGRect(x: 0, y: 0, width: W, height: H))
let dest = CGImageDestinationCreateWithURL(URL(fileURLWithPath: out) as CFURL, "public.png" as CFString, 1, nil)!
CGImageDestinationAddImage(dest, opaque.makeImage()!, nil)
guard CGImageDestinationFinalize(dest) else { fatalError("cannot write \(out)") }
