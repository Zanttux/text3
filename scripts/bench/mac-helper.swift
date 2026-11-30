// macOS side of scripts/bench/editors.py: what Python cannot do quickly
// through ctypes. Runs as a server: one command per line on stdin, one
// JSON line per answer on stdout.
//
//   windows                      on-screen windows: id, pid, name, bounds
//   procs <bundle path>          processes whose executable is inside it
//   usage <pid> [<pid>...]       CPU seconds and memory of those processes
//   prepare <pid> <title part>   move/resize that window to 1000 × 700 at
//                                the top left, bring its app to the front
//   key <m|pagedown|cmdup>       post a key press to the front app
//   keys <wid> <key> <count>     Typometer-style latency, as on X11 and
//                                Win32: key press to the first frame of the
//                                window that differs from before the key by
//                                more than the caret-blink noise floor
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
    var cpu: UInt64 = 0, rss: UInt64 = 0, foot: UInt64 = 0
    for p in pids {
        var ri = rusage_info_v2()
        let ok = withUnsafeMutablePointer(to: &ri) {
            $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
                proc_pid_rusage(Int32(p), RUSAGE_INFO_V2, $0)
            }
        }
        if ok == 0 {
            cpu += ri.ri_user_time + ri.ri_system_time
            rss += ri.ri_resident_size
            foot += ri.ri_phys_footprint
        }
    }
    // ri_*_time are mach ticks on Apple silicon.
    return ["cpu_s": ms(cpu) / 1000, "rss": rss, "footprint": foot]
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
        Thread.sleep(forTimeInterval: 0.5)
        if let cg = windows().first(where: { ($0["pid"] as! Int) == pid && ($0["name"] as! String).contains(part) }) {
            return cg
        }
    }
    return ["error": "no window"]
}

func post(_ key: String) {
    let codes: [String: (CGKeyCode, CGEventFlags)] = [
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
    var count = 0
    // Armed: report the first frame that differs from base by more than limit.
    var base: [UInt8]? = nil
    var limit = 0
    var hit: UInt64? = nil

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
        latest = img; latestTime = when; count += 1
        if let b = base, hit == nil, diff(b, img) > limit { hit = when }
        lock.unlock()
    }
}

func diff(_ a: [UInt8], _ b: [UInt8]) -> Int {
    if a.count != b.count { return Int.max }
    var n = 0
    a.withUnsafeBufferPointer { x in b.withUnsafeBufferPointer { y in
        for i in 0..<x.count where x[i] != y[i] { n += 1 }
    } }
    return n
}

func keys(_ wid: Int, _ key: String, _ count: Int) -> [String: Any] {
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

    func snapshot() -> ([UInt8], UInt64, Int) {
        frames.lock.lock(); defer { frames.lock.unlock() }
        return (frames.latest, frames.latestTime, frames.count)
    }
    // Noise floor: until the window shows at most two images over 0.7 s.
    var noise = 0
    let settleEnd = Date().addingTimeInterval(6)
    while true {
        var imgs: [[UInt8]] = []
        let stop = Date().addingTimeInterval(0.7)
        while Date() < stop {
            let (img, _, _) = snapshot()
            if !img.isEmpty, !imgs.contains(img) { imgs.append(img) }
            Thread.sleep(forTimeInterval: 0.02)
        }
        if imgs.count <= 2 || Date() > settleEnd {
            noise = imgs.count > 1 ? imgs.dropFirst().map { diff(imgs[0], $0) }.max()! : 0
            break
        }
    }
    let limit = noise + max(48, noise / 2)
    var lat: [Double] = [], missed = 0
    for i in 0..<count {
        Thread.sleep(forTimeInterval: 0.12 + Double(i % 5) * 0.017)
        // Still: no new frame for 30 ms (at most 1 s).
        let stillEnd = Date().addingTimeInterval(1)
        var (_, _, n) = snapshot()
        while Date() < stillEnd {
            Thread.sleep(forTimeInterval: 0.03)
            let (_, _, m) = snapshot()
            if m == n { break }
            n = m
        }
        frames.lock.lock()
        frames.base = frames.latest; frames.limit = limit; frames.hit = nil
        frames.lock.unlock()
        let t0 = mach_absolute_time()
        post(key)
        let end = Date().addingTimeInterval(2)
        var got: UInt64? = nil
        while Date() < end {
            frames.lock.lock(); got = frames.hit; frames.lock.unlock()
            if got != nil { break }
            Thread.sleep(forTimeInterval: 0.0005)
        }
        frames.lock.lock(); frames.base = nil; frames.lock.unlock()
        if let g = got, g > t0 { lat.append((ms(g - t0) * 100).rounded() / 100) } else { missed += 1 }
    }
    return ["latency_ms": lat, "missed": missed, "noise": noise]
}

while let line = readLine() {
    let a = line.split(separator: " ", maxSplits: 3).map(String.init)
    guard let cmd = a.first else { continue }
    switch cmd {
    case "windows": print(json(windows()))
    case "procs": print(json(procs(a.dropFirst().joined(separator: " "))))
    case "usage": print(json(usage(line.split(separator: " ").dropFirst().compactMap { Int($0) })))
    case "prepare": print(json(prepare(Int(a[1]) ?? 0, a.dropFirst(2).joined(separator: " "))))
    case "key": post(a[1]); print("{}")
    case "keys": print(json(keys(Int(a[1]) ?? 0, a[2], Int(a[3]) ?? 0)))
    default: print(json(["error": "unknown command"]))
    }
}
