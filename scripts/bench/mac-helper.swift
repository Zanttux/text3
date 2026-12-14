// macOS side of scripts/bench/editors.py: what Python cannot do quickly
// through ctypes. Runs as a server: one command per line on stdin, one
// JSON line per answer on stdout.
//
//   windows                      on-screen windows: id, pid, name, bounds
//   procs <bundle path>          processes whose executable is inside it
//   usage <pid> [<pid>...]       CPU seconds and memory of those processes
//   prepare <pid> <title part>   move/resize that window to 1000 × 700 at
//                                the top left, bring its app to the front
//   frontpid                     pid of the app in front (0: none)
//   front                        pid and name of the app in front
//   key <m|pagedown|cmdup>       post a key press to the front app
//   keys <wid> <key> <count> <top>
//                                Typometer-style latency, as on X11 and
//                                Win32: key press to the first frame of the
//                                window that differs from before the key by
//                                more than the caret-blink noise floor.
//                                Since #750 only the content area counts:
//                                the window without its top <top> rows (the
//                                title bar macOS draws; X11 and Win32 grab
//                                the client area) and without the pixels
//                                that changed while the window was idle for
//                                IDLE_S. The response is the first frame
//                                over noise + max(48, noise/2) (noise: the
//                                largest idle change of the content area).
//                                Frames are recorded until the window
//                                settles, for diagnostics (settled change
//                                and time, timeouts, half_latency_ms: not
//                                ranked; docs/BENCHMARKS.md). The comparison
//                                before #750 (whole window, old noise floor)
//                                is recorded on the same frames (full_*).
//   titlebar                     height of a titled window's title bar, pt
//   idle <wid> <seconds>         per row, the most bytes that changed
//                                between idle frames and the first one
//                                (by more than ROUNDING, #835)
//   selftest                     check the content-area comparison
//
// Frames come from ScreenCaptureKit, which delivers a window's frames as
// they are composited, each with the host time it reached the display;
// latency is that time minus the time the key event was posted.
// Needs the Screen Recording and Accessibility permissions.
import AppKit
import ApplicationServices
import CoreMedia
import Darwin
import Foundation
import ScreenCaptureKit

setvbuf(stdout, nil, _IOLBF, 0)
var timebase = mach_timebase_info_data_t()
mach_timebase_info(&timebase)
func ms(_ ticks: UInt64) -> Double { Double(ticks) * Double(timebase.numer) / Double(timebase.denom) / 1e6 }
func json(_ o: Any) -> String {
    String(data: try! JSONSerialization.data(withJSONObject: o), encoding: .utf8)!
}

func windows() -> [[String: Any]] {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]] ?? []
    return list.compactMap { w in
        guard (w[kCGWindowLayer as String] as? Int) == 0,
              let b = w[kCGWindowBounds as String] as? [String: Double] else { return nil }
        return ["id": w[kCGWindowNumber as String] as? Int ?? 0,
                "pid": w[kCGWindowOwnerPID as String] as? Int ?? 0,
                "name": w[kCGWindowName as String] as? String ?? "",
                "x": b["X"] ?? 0, "y": b["Y"] ?? 0, "w": b["Width"] ?? 0, "h": b["Height"] ?? 0]
    }
}

func procs(_ bundle: String) -> [Int] {
    let n = proc_listallpids(nil, 0)
    var pids = [pid_t](repeating: 0, count: Int(n) + 64)
    let got = proc_listallpids(&pids, Int32(pids.count * MemoryLayout<pid_t>.size))
    var out: [Int] = []
    var buf = [CChar](repeating: 0, count: 4096)
    for p in pids.prefix(Int(got)) where p > 0 {
        if proc_pidpath(p, &buf, UInt32(buf.count)) > 0,
           String(cString: buf).hasPrefix(bundle) { out.append(Int(p)) }
    }
    return out
}

func usage(_ pids: [Int]) -> [String: Any] {
    var readCount = 0
    var interruptWakeups: UInt64 = 0, startTicks: UInt64 = 0
    var cpu: UInt64 = 0, rss: UInt64 = 0, foot: UInt64 = 0
    for p in pids {
        var ri = rusage_info_v2()
        let ok = withUnsafeMutablePointer(to: &ri) {
            $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
                proc_pid_rusage(Int32(p), RUSAGE_INFO_V2, $0)
            }
        }
        if ok == 0 {
            readCount += 1
            interruptWakeups += ri.ri_interrupt_wkups
            startTicks = ri.ri_proc_start_abstime
            cpu += ri.ri_user_time + ri.ri_system_time
            rss += ri.ri_resident_size
            foot += ri.ri_phys_footprint
        }
    }
    // ri_*_time are mach ticks on Apple silicon.
    return ["read_count": readCount, "interrupt_wakeups": interruptWakeups,
            "start_ticks": startTicks, "cpu_s": ms(cpu) / 1000, "rss": rss, "footprint": foot]
}

/// The app in front now (#833). NSWorkspace updates frontmostApplication
/// from notifications handled on the main run loop, which this server,
/// blocked in readLine(), never runs on its own: without the short spin it
/// keeps answering with the app that was in front at the first question.
func frontApp() -> NSRunningApplication? {
    let ws = NSWorkspace.shared  // registers the notification sources first
    // Spin until two readings agree (at most about 50 ms), so a switch still
    // in flight under load is not read half-way.
    var last = ws.frontmostApplication?.processIdentifier
    for _ in 0..<10 {
        RunLoop.main.run(until: Date().addingTimeInterval(0.005))
        let now = ws.frontmostApplication?.processIdentifier
        if now == last { break }
        last = now
    }
    return ws.frontmostApplication
}

func prepare(_ pid: Int, _ part: String) -> [String: Any] {
    let app = AXUIElementCreateApplication(pid_t(pid))
    var value: CFTypeRef?
    AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &value)
    for w in value as? [AXUIElement] ?? [] {
        var t: CFTypeRef?
        AXUIElementCopyAttributeValue(w, kAXTitleAttribute as CFString, &t)
        guard let title = t as? String, title.contains(part) else { continue }
        var pos = CGPoint(x: 0, y: 40), size = CGSize(width: 1000, height: 700)
        AXUIElementSetAttributeValue(w, kAXPositionAttribute as CFString, AXValueCreate(.cgPoint, &pos)!)
        AXUIElementSetAttributeValue(w, kAXSizeAttribute as CFString, AXValueCreate(.cgSize, &size)!)
        AXUIElementPerformAction(w, kAXRaiseAction as CFString)
        NSRunningApplication(processIdentifier: pid_t(pid))?.activate()
        // A real 0.5 s settle (run(until:) returns at once while the loop has
        // no sources yet), then a spin so frontApp() sees the switch.
        Thread.sleep(forTimeInterval: 0.5)
        _ = frontApp()
        if let cg = windows().first(where: { ($0["pid"] as! Int) == pid && ($0["name"] as! String).contains(part) }) {
            return cg
        }
    }
    return ["error": "no window"]
}

func post(_ key: String) {
    let codes: [String: (CGKeyCode, CGEventFlags)] = [
        "t": (17, []), "i": (34, []), "e": (14, []), "o": (31, []), "u": (32, []),
        "cmda": (0, .maskCommand), "enter": (36, []), "cmdf": (3, .maskCommand), "cmddown": (125, .maskCommand), "pageup": (116, []),
        "m": (46, []), "pagedown": (121, []), "cmdup": (126, .maskCommand),
    ]
    guard let (code, flags) = codes[key] else { return }
    for down in [true, false] {
        let e = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)!
        e.flags = flags
        e.post(tap: .cghidEventTap)
    }
}

final class Frames: NSObject, SCStreamOutput {
    let lock = NSLock()
    var latest: [UInt8] = []
    var latestTime: UInt64 = 0
    var rowBytes = 0
    var count = 0
    // Which frames count as changes (#835): ScreenCaptureKit also delivers
    // frames of an unchanged window, up to the display rate, so a new frame
    // alone does not mean a change.
    var gate = ChangeGate()
    // Armed: every changed frame after the key, with how many bytes of its
    // content area (from `from` on, outside `mask`) and of the whole window
    // differ from base (#750).
    var base: [UInt8]? = nil
    var from = 0
    var mask: [UInt8] = []
    var seen: [(UInt64, Int, Int)] = []
    var maskSkipped = 0

    func stream(_ s: SCStream, didOutputSampleBuffer sb: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .screen,
              let info = (CMSampleBufferGetSampleAttachmentsArray(sb, createIfNecessary: false)
                as? [[SCStreamFrameInfo: Any]])?.first,
              let raw = info[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete,
              let px = CMSampleBufferGetImageBuffer(sb) else { return }
        let when = info[.displayTime] as? UInt64 ?? mach_absolute_time()
        CVPixelBufferLockBaseAddress(px, .readOnly)
        let h = CVPixelBufferGetHeight(px), row = CVPixelBufferGetBytesPerRow(px)
        let w4 = CVPixelBufferGetWidth(px) * 4
        var img = [UInt8](repeating: 0, count: w4 * h)
        let src = CVPixelBufferGetBaseAddress(px)!.assumingMemoryBound(to: UInt8.self)
        img.withUnsafeMutableBufferPointer { dst in
            for y in 0..<h { memcpy(dst.baseAddress! + y * w4, src + y * row, w4) }
        }
        CVPixelBufferUnlockBaseAddress(px, .readOnly)
        lock.lock()
        let changed = gate.feed(img)
        latest = img; latestTime = when; rowBytes = w4; count += 1
        if changed, let b = base {
            if mask.count != img.count { maskSkipped += 1 }
            seen.append((when, diff(b, img, from: from, mask: mask), diff(b, img)))
        }
        lock.unlock()
    }
}

/// How far a byte may move without counting as changed (#835). The
/// window server composites a window again about a second after its last
/// update, and those frames differ from the ones before by 1, at most 2,
/// in every byte that is neither 0 nor 255 (antialiased text, the window
/// corners): measured on macOS 27 with a bare Metal window and a bare
/// Core Animation one, no editor involved. A drawn change (a glyph, the
/// caret, a scrolled line) moves bytes by far more.
let ROUNDING = 3

/// Whether byte `x` and `y` differ by more than [`ROUNDING`].
@inline(__always) func differs(_ x: UInt8, _ y: UInt8) -> Bool {
    (x > y ? x - y : y - x) > ROUNDING
}

/// Differing bytes of two equal-size images, from byte `from` on (the
/// rows below the title bar: `top * width * 4`), not counting bytes set in
/// `mask` (same size, or empty for none).
func diff(_ a: [UInt8], _ b: [UInt8], from: Int = 0, mask: [UInt8] = []) -> Int {
    if a.count != b.count { return Int.max }
    if equalBytes(a, b) { return 0 }
    var n = 0
    let masked = mask.count == a.count
    a.withUnsafeBufferPointer { x in b.withUnsafeBufferPointer { y in mask.withUnsafeBufferPointer { m in
        for i in min(from, x.count)..<x.count where differs(x[i], y[i]) && (!masked || m[i] == 0) { n += 1 }
    } } }
    return n
}

/// Whether two images have exactly the same bytes (memcmp: cheap, the
/// common case for the repeated frames of an idle window).
func equalBytes(_ a: [UInt8], _ b: [UInt8]) -> Bool {
    a.count == b.count && a.withUnsafeBytes { x in b.withUnsafeBytes { y in
        a.isEmpty || memcmp(x.baseAddress!, y.baseAddress!, a.count) == 0
    } }
}

/// Whether two images show the same thing: equal size, no byte differs.
func same(_ a: [UInt8], _ b: [UInt8]) -> Bool {
    if a.count != b.count { return false }
    if equalBytes(a, b) { return true }
    return a.withUnsafeBufferPointer { x in b.withUnsafeBufferPointer { y in
        for i in 0..<x.count where differs(x[i], y[i]) { return false }
        return true
    } }
}

/// Which frames count as a change (#835). A frame counts when it differs
/// (`same`) from the last frame that counted, not from the frame just
/// before it: an animation that moves bytes by `ROUNDING` or less per
/// frame still counts once its total move is larger. The window server's
/// second composite only toggles between two looks within the rounding,
/// so it never counts. A frame with the very bytes of the one before it
/// is decided by memcmp alone, without the per-byte loop.
struct ChangeGate {
    /// The last frame that counted.
    private(set) var ref: [UInt8] = []
    /// The frame before this one.
    private var last: [UInt8] = []
    /// Frames that counted so far.
    private(set) var changes = 0

    /// Takes the next frame; true when it counts as a change.
    mutating func feed(_ img: [UInt8]) -> Bool {
        defer { last = img }
        // The same bytes as the frame before: decided then already (that
        // frame counted and is `ref`, or it was within the rounding of it).
        if !last.isEmpty && equalBytes(img, last) { return false }
        if same(ref, img) { return false }
        ref = img
        changes += 1
        return true
    }
}

/// Whether a key's response has settled: a change over `limit` has been
/// seen, and no frame has counted as a change (`ChangeGate`) for
/// `SETTLE_S` (`quiet`: seconds since the last one).
func settled(_ seen: [(UInt64, Int, Int)], limit: Int, quiet: Double) -> Bool {
    seen.contains { $0.1 > limit } && quiet >= SETTLE_S
}

/// Bytes that differ between `first` and `img` set in `mask` (#750).
func accumulate(_ mask: inout [UInt8], _ first: [UInt8], _ img: [UInt8]) {
    guard mask.count == first.count, img.count == first.count else { return }
    for i in 0..<first.count where differs(first[i], img[i]) { mask[i] = 1 }
}

/// Idle observation before the first key (#750): long enough for the
/// caret to blink and for the window buttons' flicker (about once a second).
let IDLE_S = 2.0

/// First byte of the content area: `top` title-bar rows of `rowBytes`
/// each (#750), at most the image.
func contentOffset(top: Int, rowBytes: Int, count: Int) -> Int {
    max(0, min(top * rowBytes, count))
}

/// The response to one key from the frames after it (#750, docs/
/// BENCHMARKS.md): the first frame whose content change is over `limit`
/// (Typometer's first change; this is what is ranked), its bytes, the
/// settled (last) frame's change and time, the first frame over `limit`
/// with at least half of the settled change (a diagnostic, not ranked),
/// and the first whole-window frame over `fullLimit` (the method before
/// #750).
func response(_ seen: [(UInt64, Int, Int)], limit: Int, fullLimit: Int)
    -> (hit: UInt64?, bytes: Int, final: Int, settled: UInt64?, half: UInt64?, full: UInt64?) {
    let final = seen.last?.1 ?? 0
    let first = seen.first { $0.1 > limit }
    return (first?.0, first?.1 ?? 0, final, seen.last?.0,
            seen.first { $0.1 > limit && 2 * $0.1 >= final }?.0,
            seen.first { $0.2 > fullLimit }?.0)
}

/// Settled: no changed frame for this long after a change over the limit.
let SETTLE_S = 0.15

func titlebar() -> Double {
    let r = NSRect(x: 0, y: 0, width: 400, height: 400)
    return Double(NSWindow.frameRect(forContentRect: r, styleMask: [.titled, .closable,
        .miniaturizable, .resizable]).height - r.height)
}

func selftest() -> [String: Any] {
    // 4 × 3 px images; a change in row 0 (the title bar when top = 1) is
    // left out of the content area but counts for the whole window.
    // A change in a byte that flickered while idle (the mask) does not count.
    var a = [UInt8](repeating: 0, count: 4 * 4 * 3), b = a
    b[0] = 9; b[3] = 9          // row 0: 2 bytes
    b[4 * 4 * 2 + 5] = 9        // row 2: 1 byte
    var mask = [UInt8](repeating: 0, count: a.count), c = a
    c[4 * 4 * 2 + 5] = 7        // flickered while idle
    accumulate(&mask, a, c)
    let ok = diff(a, b) == 3 && diff(a, b, from: 4 * 4) == 1 && diff(a, a, from: 16) == 0
        && diff(a, [0], from: 16) == Int.max && diff(a, b, from: 1000) == 0
        && diff(a, b, mask: mask) == 2 && diff(a, b, from: 16, mask: mask) == 0
        && mask.reduce(0, +) == 1
        // The window server's second composite of an unchanged window
        // (#835): every byte off by up to 3 is no change, by 4 is.
        && { var r = a; for i in r.indices { r[i] = UInt8(1 + i % 3) }
             var m = [UInt8](repeating: 0, count: a.count); accumulate(&m, a, r)
             var d = a; d[7] = 4
             var e = a; e[7] = 3
             return diff(a, r) == 0 && same(a, r) && m.reduce(0, +) == 0
                 && diff(a, e) == 0 && same(a, e)
                 && diff(a, d) == 1 && !same(a, d) && !same(a, [0]) }()
        // Only changes count (#835): repeated frames and the toggling
        // second composite do not, a slow fade does once its total move is
        // over the rounding, and a key settles on the changes alone.
        && { var g = ChangeGate()
             var counted: [Bool] = [g.feed(a), g.feed(a)]
             var r = a; for i in r.indices { r[i] = 2 }
             counted += [g.feed(r), g.feed(r), g.feed(a), g.feed(r)]
             var fade: [Bool] = []
             for step in 1...4 { var f = a; f[5] = UInt8(2 * step); fade.append(g.feed(f)) }
             return counted == [true, false, false, false, false, false]
                 && fade == [false, true, false, true] && g.changes == 3 && g.ref[5] == 8 }()
        && settled([(10, 300, 300)], limit: 100, quiet: SETTLE_S)
        && !settled([(10, 300, 300)], limit: 100, quiet: SETTLE_S / 2)
        && !settled([(10, 50, 60)], limit: 100, quiet: 1)
        && contentOffset(top: 32, rowBytes: 4000, count: 2_800_000) == 128_000
        && contentOffset(top: 32, rowBytes: 4000, count: 1000) == 1000
        && contentOffset(top: 0, rowBytes: 4000, count: 1000) == 0
        // A caret-sized frame first, then the full redraw: the first change
        // over the limit is the hit; the half rule (diagnostic) is the redraw.
        && { let r = response([(10, 300, 300), (20, 9000, 9000), (30, 9600, 9700)],
                              limit: 100, fullLimit: 1000)
             return r.hit == 10 && r.bytes == 300 && r.final == 9600 && r.settled == 30
                 && r.half == 20 && r.full == 20 }()
        && response([(10, 50, 60)], limit: 100, fullLimit: 100).hit == nil
    a = []
    return ["ok": ok]
}

func keys(_ wid: Int, _ key: String, _ count: Int, _ top: Int) -> [String: Any] {
    let sem = DispatchSemaphore(value: 0)
    var content: SCShareableContent?
    SCShareableContent.getExcludingDesktopWindows(true, onScreenWindowsOnly: true) { c, _ in
        content = c; sem.signal()
    }
    sem.wait()
    guard let win = content?.windows.first(where: { Int($0.windowID) == wid }) else {
        return ["error": "window not shareable"]
    }
    let cfg = SCStreamConfiguration()
    cfg.width = Int(win.frame.width); cfg.height = Int(win.frame.height)
    cfg.minimumFrameInterval = CMTime(value: 1, timescale: 240)
    cfg.queueDepth = 4
    cfg.showsCursor = false
    cfg.pixelFormat = kCVPixelFormatType_32BGRA
    let frames = Frames()
    let stream = SCStream(filter: SCContentFilter(desktopIndependentWindow: win), configuration: cfg, delegate: nil)
    try! stream.addStreamOutput(frames, type: .screen, sampleHandlerQueue: DispatchQueue(label: "frames"))
    stream.startCapture { _ in sem.signal() }
    sem.wait()
    defer { stream.stopCapture { _ in sem.signal() }; sem.wait() }

    /// The latest frame, how many frames counted as changes, and how many
    /// frames came (a poll that sees no new frame has nothing to compare).
    func snapshot() -> (img: [UInt8], changes: Int, count: Int) {
        frames.lock.lock(); defer { frames.lock.unlock() }
        return (frames.latest, frames.gate.changes, frames.count)
    }
    // Noise floor: until the window shows at most two images over 0.7 s
    // (the whole window: the method before #750, kept for comparison).
    var noise = 0, fullNoise = 0, from = 0, mask: [UInt8] = []
    let settleEnd = Date().addingTimeInterval(6)
    while true {
        var imgs: [[UInt8]] = []
        var looked = -1
        let stop = Date().addingTimeInterval(0.7)
        while Date() < stop {
            let (img, _, n) = snapshot()
            if n != looked, !img.isEmpty, !imgs.contains(where: { same($0, img) }) { imgs.append(img) }
            looked = n
            Thread.sleep(forTimeInterval: 0.02)
        }
        if imgs.count <= 2 || Date() > settleEnd {
            frames.lock.lock(); let rowBytes = frames.rowBytes; frames.lock.unlock()
            from = contentOffset(top: top, rowBytes: rowBytes, count: imgs.first?.count ?? 0)
            fullNoise = imgs.count > 1 ? imgs.dropFirst().map { diff(imgs[0], $0) }.max()! : 0
            // Content area (#750): every byte that changes while idle for
            // IDLE_S more is left out of the comparison, and the largest
            // idle change of the content area (the caret blink) is the
            // noise floor, so a blink at the caret's new place is no hit.
            let first = imgs.first ?? snapshot().img
            mask = [UInt8](repeating: 0, count: first.count)
            for img in imgs.dropFirst() {
                accumulate(&mask, first, img); noise = max(noise, diff(first, img, from: from))
            }
            let idleEnd = Date().addingTimeInterval(IDLE_S)
            var looked = -1
            while Date() < idleEnd {
                let (img, _, n) = snapshot()
                if n != looked {
                    accumulate(&mask, first, img)
                    if img.count == first.count { noise = max(noise, diff(first, img, from: from)) }
                }
                looked = n
                Thread.sleep(forTimeInterval: 0.02)
            }
            break
        }
    }
    let limit = noise + max(48, noise / 2)
    let fullLimit = fullNoise + max(48, fullNoise / 2)  // the method before #750
    var lat: [Double] = [], missed = 0, hitBytes: [Int] = [], finalBytes: [Int] = []
    var halfLat: [Any] = [], settledLat: [Any] = [], timeouts = 0
    var fullLat: [Double] = [], fullMissed = 0, fullLate = 0
    for i in 0..<count {
        Thread.sleep(forTimeInterval: 0.12 + Double(i % 5) * 0.017)
        // Still: no changed frame for 30 ms (at most 1 s).
        let stillEnd = Date().addingTimeInterval(1)
        var n = snapshot().changes
        while Date() < stillEnd {
            Thread.sleep(forTimeInterval: 0.03)
            let m = snapshot().changes
            if m == n { break }
            n = m
        }
        frames.lock.lock()
        frames.base = frames.latest; frames.from = from; frames.mask = mask; frames.seen = []
        frames.lock.unlock()
        guard let pid = win.owningApplication?.processID,
              frontApp()?.processIdentifier == pid else {
            return ["error": "focus lost"]
        }
        let t0 = mach_absolute_time()
        post(key)
        // Until the window has changed by more than the limit and then shown
        // no changed frame for SETTLE_S (at most 2 s): the settled change.
        // `seen` holds only frames that counted as changes (`ChangeGate`).
        let end = Date().addingTimeInterval(2)
        var lastCount = 0, lastChange = Date(), done = false
        while Date() < end {
            frames.lock.lock(); let seen = frames.seen; frames.lock.unlock()
            if seen.count != lastCount { lastCount = seen.count; lastChange = Date() }
            if settled(seen, limit: limit, quiet: Date().timeIntervalSince(lastChange)) {
                done = true; break
            }
            Thread.sleep(forTimeInterval: 0.002)
        }
        frames.lock.lock(); frames.base = nil; let seen = frames.seen; frames.lock.unlock()
        let r = response(seen, limit: limit, fullLimit: fullLimit)
        let after = { (t: UInt64?) -> Double? in
            guard let t, t > t0 else { return nil }
            return (ms(t - t0) * 100).rounded() / 100
        }
        if !done { timeouts += 1 }
        if let h = after(r.hit) {
            lat.append(h); hitBytes.append(r.bytes); finalBytes.append(r.final)
            halfLat.append(after(r.half) ?? NSNull()); settledLat.append(after(r.settled) ?? NSNull())
        } else { missed += 1 }
        if let f = after(r.full), r.hit == nil || r.full! <= r.hit! {
            fullLat.append(f)
        } else if r.hit != nil { fullLate += 1 } else { fullMissed += 1 }
    }
    let maskedBytes = mask.dropFirst(from).reduce(0) { $0 + Int($1) }
    frames.lock.lock(); let skipped = frames.maskSkipped; frames.lock.unlock()
    return ["latency_ms": lat, "missed": missed, "noise": noise, "top": top, "masked": maskedBytes,
            "content_bytes": max(0, mask.count - from), "hit_bytes": hitBytes,
            "final_bytes": finalBytes, "settled_ms": settledLat, "timeouts": timeouts,
            "half_latency_ms": halfLat, "limit_rule": "idle-content", "limit": limit,
            "mask_skipped": skipped, "rounding": ROUNDING,
            "full_latency_ms": fullLat, "full_missed": fullMissed, "full_late": fullLate,
            "full_noise": fullNoise]
}

/// Idle frames of a window for `seconds`: per row, the most bytes that
/// differed from the first frame (rows that never changed are left out).
/// Since #835 a byte that moved by `ROUNDING` or less does not count,
/// so the window server's second composite is not in these rows.
func idle(_ wid: Int, _ seconds: Double) -> [String: Any] {
    let sem = DispatchSemaphore(value: 0)
    var content: SCShareableContent?
    SCShareableContent.getExcludingDesktopWindows(true, onScreenWindowsOnly: true) { c, _ in
        content = c; sem.signal()
    }
    sem.wait()
    guard let win = content?.windows.first(where: { Int($0.windowID) == wid }) else {
        return ["error": "window not shareable"]
    }
    let cfg = SCStreamConfiguration()
    cfg.width = Int(win.frame.width); cfg.height = Int(win.frame.height)
    cfg.minimumFrameInterval = CMTime(value: 1, timescale: 240)
    cfg.showsCursor = false
    cfg.pixelFormat = kCVPixelFormatType_32BGRA
    let frames = Frames()
    let stream = SCStream(filter: SCContentFilter(desktopIndependentWindow: win), configuration: cfg, delegate: nil)
    try! stream.addStreamOutput(frames, type: .screen, sampleHandlerQueue: DispatchQueue(label: "frames"))
    stream.startCapture { _ in sem.signal() }
    sem.wait()
    defer { stream.stopCapture { _ in sem.signal() }; sem.wait() }
    var first: [UInt8] = []
    var rows: [Int: Int] = [:]
    let w4 = cfg.width * 4
    let end = Date().addingTimeInterval(seconds)
    while Date() < end {
        frames.lock.lock(); let img = frames.latest; frames.lock.unlock()
        if first.isEmpty { first = img } else if img.count == first.count {
            for y in 0..<cfg.height {
                let n = diff(Array(first[y * w4..<(y + 1) * w4]), Array(img[y * w4..<(y + 1) * w4]))
                if n > 0 { rows[y] = max(rows[y] ?? 0, n) }
            }
        }
        Thread.sleep(forTimeInterval: 0.05)
    }
    return ["height": cfg.height, "rows": Dictionary(uniqueKeysWithValues: rows.map { (String($0.key), $0.value) })]
}

while let line = readLine() {
    let a = line.split(separator: " ", maxSplits: 3).map(String.init)
    guard let cmd = a.first else { continue }
    switch cmd {
    case "windows": print(json(windows()))
    case "procs": print(json(procs(a.dropFirst().joined(separator: " "))))
    case "frontpid": print(frontApp()?.processIdentifier ?? 0)
    case "front":
        let app = frontApp()
        print(json(["pid": Int(app?.processIdentifier ?? 0),
                    "name": app?.localizedName ?? app?.executableURL?.lastPathComponent ?? ""]))
    case "usage": print(json(usage(line.split(separator: " ").dropFirst().compactMap { Int($0) })))
    case "prepare": print(json(prepare(Int(a[1]) ?? 0, a.dropFirst(2).joined(separator: " "))))
    case "key": post(a[1]); print("{}")
    case "keys":
        let k = line.split(separator: " ").map(String.init)
        print(json(keys(Int(k[1]) ?? 0, k[2], Int(k[3]) ?? 0, k.count > 4 ? Int(k[4]) ?? 0 : 0)))
    case "titlebar": print(json(["pt": titlebar()]))
    case "idle": print(json(idle(Int(a[1]) ?? 0, Double(a[2]) ?? 5)))
    case "selftest": print(json(selftest()))
    default: print(json(["error": "unknown command"]))
    }
}
