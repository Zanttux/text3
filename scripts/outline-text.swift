// Prints SVG path data for a line of text set in a font file, using Core Text
// (macOS only). Used once by scripts/make-brand-next.py to outline the
// wordmark so the lockup needs no font at run time.
// Usage: swift scripts/outline-text.swift <font file> <size> <text>
import CoreText
import Foundation

let args = CommandLine.arguments
guard args.count == 4, let size = Double(args[2]) else {
    FileHandle.standardError.write("usage: outline-text.swift <font> <size> <text>\n".data(using: .utf8)!)
    exit(2)
}
let url = URL(fileURLWithPath: args[1]) as CFURL
guard let descs = CTFontManagerCreateFontDescriptorsFromURL(url) as? [CTFontDescriptor], let desc = descs.first else {
    FileHandle.standardError.write("cannot read font\n".data(using: .utf8)!)
    exit(1)
}
let font = CTFontCreateWithFontDescriptor(desc, CGFloat(size), nil)
let attr = NSAttributedString(string: args[3], attributes: [kCTFontAttributeName as NSAttributedString.Key: font])
let line = CTLineCreateWithAttributedString(attr)
var out = ""
func f(_ v: CGFloat) -> String { String(format: "%.2f", Double(v)) }
for run in CTLineGetGlyphRuns(line) as! [CTRun] {
    let n = CTRunGetGlyphCount(run)
    var glyphs = [CGGlyph](repeating: 0, count: n)
    var pos = [CGPoint](repeating: .zero, count: n)
    CTRunGetGlyphs(run, CFRange(location: 0, length: n), &glyphs)
    CTRunGetPositions(run, CFRange(location: 0, length: n), &pos)
    for i in 0..<n {
        guard let path = CTFontCreatePathForGlyph(font, glyphs[i], nil) else { continue }
        let dx = pos[i].x
        // Flip y: font space is y-up, SVG is y-down; baseline at y = 0.
        path.applyWithBlock { el in
            let p = el.pointee.points
            switch el.pointee.type {
            case .moveToPoint: out += "M\(f(p[0].x + dx)),\(f(-p[0].y))"
            case .addLineToPoint: out += "L\(f(p[0].x + dx)),\(f(-p[0].y))"
            case .addQuadCurveToPoint: out += "Q\(f(p[0].x + dx)),\(f(-p[0].y)) \(f(p[1].x + dx)),\(f(-p[1].y))"
            case .addCurveToPoint: out += "C\(f(p[0].x + dx)),\(f(-p[0].y)) \(f(p[1].x + dx)),\(f(-p[1].y)) \(f(p[2].x + dx)),\(f(-p[2].y))"
            case .closeSubpath: out += "Z"
            @unknown default: break
            }
        }
    }
}
let width = CTLineGetTypographicBounds(line, nil, nil, nil)
print(String(format: "%.2f", width))
print(out)
