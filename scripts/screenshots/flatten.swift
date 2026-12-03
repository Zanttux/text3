// Rewrite PNG screenshots in 8-bit sRGB (scripts/screenshots/shoot.py).
// The display's colour profile is converted to sRGB, and its name (a
// monitor model) is not kept.
//
// By default (Mac App Store, #430) the result is opaque RGB without an
// alpha channel: a window capture has transparent rounded corners, and
// each pixel that is not opaque is laid over the nearest opaque pixel of
// its row, so the corners take the window's own edge colour. With
// --keep-alpha (README and website images) the corners stay transparent.
//
//     flatten [--keep-alpha] <png> ...
import CoreGraphics
import Foundation
import ImageIO

func flatten(_ path: String, keepAlpha: Bool) -> Bool {
    let url = URL(fileURLWithPath: path)
    guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
          let img = CGImageSourceCreateImageAtIndex(src, 0, nil),
          let srgb = CGColorSpace(name: CGColorSpace.sRGB)
    else { return false }
    let w = img.width, h = img.height
    // Our own buffer, alive for the whole function (no pointer into a
    // context's storage that ARC could free early).
    var px = [UInt8](repeating: 0, count: w * h * 4)
    let out: CGImage? = px.withUnsafeMutableBytes { raw -> CGImage? in
        guard let base = raw.baseAddress,
              let ctx = CGContext(data: base, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                  space: srgb, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return nil }
        ctx.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
        if keepAlpha {
            return ctx.makeImage()
        }
        let p = raw.bindMemory(to: UInt8.self)
        for y in 0..<h {
            let row = y * w * 4
            guard let first = (0..<w).first(where: { p[row + $0 * 4 + 3] == 255 }),
                  let last = (0..<w).last(where: { p[row + $0 * 4 + 3] == 255 })
            else {
                // No opaque pixel in the row: lay it over black.
                for x in 0..<w { p[row + x * 4 + 3] = 255 }
                continue
            }
            for x in 0..<w where p[row + x * 4 + 3] != 255 {
                let near = x < first ? first : x > last ? last : (x - first < last - x ? first : last)
                let a = Int(p[row + x * 4 + 3])
                for c in 0..<3 {
                    // Premultiplied: colour + background × (1 − alpha).
                    let bg = Int(p[row + near * 4 + c])
                    p[row + x * 4 + c] = UInt8(min(255, Int(p[row + x * 4 + c]) + bg * (255 - a) / 255))
                }
                p[row + x * 4 + 3] = 255
            }
        }
        return CGContext(data: base, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                         space: srgb, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)?.makeImage()
    }
    // Written beside the original and renamed over it, so a failure never
    // leaves half an image.
    let tmp = URL(fileURLWithPath: path + ".tmp")
    guard let image = out,
          let dst = CGImageDestinationCreateWithURL(tmp as CFURL, "public.png" as CFString, 1, nil)
    else { return false }
    let old = CGImageSourceCopyPropertiesAtIndex(src, 0, nil) as? [CFString: Any] ?? [:]
    var props: [CFString: Any] = [:]
    for k in [kCGImagePropertyDPIWidth, kCGImagePropertyDPIHeight] { props[k] = old[k] }
    CGImageDestinationAddImage(dst, image, props as CFDictionary)
    guard CGImageDestinationFinalize(dst), rename(tmp.path, path) == 0 else {
        try? FileManager.default.removeItem(at: tmp)
        return false
    }
    return true
}

var args = Array(CommandLine.arguments.dropFirst())
let keepAlpha = args.first == "--keep-alpha"
if keepAlpha { args.removeFirst() }
var ok = !args.isEmpty
for path in args where !flatten(path, keepAlpha: keepAlpha) {
    FileHandle.standardError.write("\(path): could not convert\n".data(using: .utf8)!)
    ok = false
}
exit(ok ? 0 : 1)
