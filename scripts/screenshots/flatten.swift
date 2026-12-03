// Rewrite PNG screenshots as opaque 8-bit sRGB RGB, without an alpha
// channel, for the Mac App Store (#430; scripts/screenshots/shoot.py --mas).
// A window capture has transparent rounded corners: each pixel that is not
// opaque is laid over the nearest opaque pixel of its row, so the corners
// take the window's own edge colour. The display's colour profile is
// converted to sRGB (and its name, a monitor model, is not kept).
//
//     flatten <png> ...
import CoreGraphics
import Foundation
import ImageIO

func flatten(_ path: String) -> Bool {
    let url = URL(fileURLWithPath: path)
    guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
          let img = CGImageSourceCreateImageAtIndex(src, 0, nil),
          let srgb = CGColorSpace(name: CGColorSpace.sRGB)
    else { return false }
    let w = img.width, h = img.height
    guard let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                              space: srgb, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
    else { return false }
    ctx.draw(img, in: CGRect(x: 0, y: 0, width: w, height: h))
    guard let data = ctx.data else { return false }
    let p = data.assumingMemoryBound(to: UInt8.self)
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
    guard let opaque = CGContext(data: data, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                 space: srgb, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)?.makeImage(),
          let dst = CGImageDestinationCreateWithURL(url as CFURL, "public.png" as CFString, 1, nil)
    else { return false }
    let old = CGImageSourceCopyPropertiesAtIndex(src, 0, nil) as? [CFString: Any] ?? [:]
    var props: [CFString: Any] = [:]
    for k in [kCGImagePropertyDPIWidth, kCGImagePropertyDPIHeight] { props[k] = old[k] }
    CGImageDestinationAddImage(dst, opaque, props as CFDictionary)
    return CGImageDestinationFinalize(dst)
}

var ok = CommandLine.arguments.count > 1
for path in CommandLine.arguments.dropFirst() where !flatten(path) {
    FileHandle.standardError.write("\(path): could not flatten\n".data(using: .utf8)!)
    ok = false
}
exit(ok ? 0 : 1)
