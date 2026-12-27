// Reads an account from the Bee Swarm window the way a person does: it looks at pictures of the window, points at icons, and scrolls lists.
// It never reads or changes the game's memory, files or network traffic. The rules for what it may press are here, not in the page:
//   click: only two of the menu buttons at the top left, the egg (inventory) and the gear (system menu, which lists the stats)
//   keys:  only R, and only while the game itself shows "View Hive"
//   window: Roblox is put in full screen before reading, and back into its window afterwards. macOS does this when asked, without a key or click.
// Moving the mouse, pressing Esc or switching to another window stops it at once.
import Cocoa
import Vision
struct Line { var t: String, x: Double, y: Double, w: Double, h: Double, c = 1.0; var json: [String: Any] { ["t": t, "x": x, "y": y, "w": w, "h": h] } }
/// Everything the reader does to the computer. The test puts a drawn game behind it.
protocol Hands: AnyObject {
    var size: CGSize { get }; var top: Double { get }; var full: Bool { get } // the window, how much of its top is a title bar, and whether it is in full screen
    func ready() -> Bool; func raise(); func front() -> Bool; func disturbed() -> Bool; func rest(_ s: Double)
    func fill(_ on: Bool) -> Bool // full screen on or off; false when macOS did not do it
    func idle() -> Double // seconds since the person last touched the mouse or keyboard
    func shot(_ r: CGRect) -> CGImage?; func move(_ p: CGPoint); func click(_ p: CGPoint); func wheel(_ n: Int); func viewKey()
}
struct Halt: Error { let why: String }
/// Where things are in the game, in points from the top left of the game, below a title bar. The page sends these so they can be corrected without a new Mac program.
struct Places { var icon = 38.0, first = 18.0, buffY = 77.0, menuY = 127.0, panelW = 308.0, panelTop = 170.0, gearX = 277.0, gearY = 16.0, gearStep = 31.2, menus: [String: Double] = ["inventory": 28, "stats": 252]
    init(_ d: [String: Any]?) { func n(_ k: String, _ v: inout Double) { if let x = d?[k] as? Double { v = x } }; n("icon", &icon); n("first", &first); n("buff_y", &buffY); n("menu_y", &menuY); n("panel_w", &panelW); n("panel_top", &panelTop); n("gear_x", &gearX); n("gear_y", &gearY); n("gear_step", &gearStep); if let m = d?["menus"] as? [String: Double] { menus = m } } }
func norm(_ s: String) -> String { String(s.lowercased().unicodeScalars.filter { CharacterSet.alphanumerics.contains($0) }) }
func ocr(_ i: CGImage, _ scale: Double, _ off: CGPoint = .zero, words: [String] = []) -> [Line] {
    let q = VNRecognizeTextRequest(); q.recognitionLevel = .accurate; q.usesLanguageCorrection = false; q.recognitionLanguages = ["en-US"]; q.customWords = words; q.minimumTextHeight = 0
    try? VNImageRequestHandler(cgImage: i).perform([q]); let w = Double(i.width) / scale, h = Double(i.height) / scale
    return (q.results ?? []).compactMap { r in guard let c = r.topCandidates(1).first, c.confidence > 0.25 else { return nil }; let b = r.boundingBox; return Line(t: c.string, x: off.x + b.minX * w, y: off.y + (1 - b.maxY) * h, w: b.width * w, h: b.height * h, c: Double(c.confidence)) }.sorted { abs($0.y - $1.y) > 5 ? $0.y < $1.y : $0.x < $1.x }
}
/// Only what is really bright. The text boxes let numbers and signs behind them shine through a little, which would be read as part of a line.
func bright(_ i: CGImage) -> CGImage? {
    let n = i.width, m = i.height; guard let c = CGContext(data: nil, width: n, height: m, bitsPerComponent: 8, bytesPerRow: n * 4, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue), let d = c.data else { return nil }; c.draw(i, in: CGRect(x: 0, y: 0, width: n, height: m)); let p = d.bindMemory(to: UInt8.self, capacity: n * m * 4)
    for a in stride(from: 0, to: n * m * 4, by: 4) { let v = max(p[a], p[a + 1], p[a + 2]); let g = UInt8(max(0, min(255, (Int(v) - 110) * 255 / 120))); p[a] = g; p[a + 1] = g; p[a + 2] = g }; return c.makeImage()
}
/// How much of the top is a black strip. On a Mac with a camera notch, macOS can push a full-screen game down below it. The game always shows something in its first 20 points, so a taller strip is not the game.
func strip(_ i: CGImage, _ scale: Double) -> Double {
    let n = i.width, m = min(i.height, Int(64 * scale)); var px = [UInt8](repeating: 255, count: n * m); guard m > 0, let g = i.cropping(to: CGRect(x: 0, y: 0, width: n, height: m)), let c = CGContext(data: &px, width: n, height: m, bitsPerComponent: 8, bytesPerRow: n, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0) else { return 0 }
    c.draw(g, in: CGRect(x: 0, y: 0, width: n, height: m)); var y = 0; while y < m, !px[(y * n)..<(y * n + n)].contains(where: { $0 > 3 }) { y += 1 }; let v = Double(y) / scale; return (20...60).contains(v) ? v : 0
}
final class Reader {
    let h: Hands, at: Places, words: [String]; var stop = false, armed = false; let say: (String, Double) -> Void; var pages: [[String: Any]] = [], notes: [String] = [], hive: CGImage?, pad = 0.0, tries = 0, found: Bool? /* full screen when it was found */; var top: Double { h.top + pad }
    init(_ h: Hands, places: Places = Places(nil), words: [String] = [], say: @escaping (String, Double) -> Void) { self.h = h; at = places; self.words = words; self.say = say }
    func check() throws {
        if stop { throw Halt(why: "Stopped.") }; if !armed { return }
        if !h.front() { throw Halt(why: "Another window came to the front, so I stopped.") }; if h.disturbed() { throw Halt(why: "You moved the mouse or pressed Esc, so I stopped.") }
    }
    func rest(_ s: Double) throws { try check(); h.rest(s); try check() }
    func look(_ r: CGRect) throws -> [Line] { try check(); let r = r.intersection(CGRect(origin: .zero, size: h.size)); guard !r.isEmpty, let i = h.shot(r) else { throw Halt(why: "I could not see the Roblox window. Check that BSS Hive Lab may record the screen, and that Roblox is not minimized.") }; return ocr(i, Double(i.width) / r.width, r.origin, words: words) }
    /// The open menu. In a narrow window the hotbar covers its lowest rows, so those are left out.
    var panel: CGRect { let y = at.panelTop + top, low = h.size.width / 2 - 265 < at.panelW ? 125.0 : 85.0; return CGRect(x: 0, y: y, width: at.panelW, height: max(100, h.size.height - y - low)) }
    /// The only two things that may be clicked.
    func menu(_ name: String) throws { guard let x = at.menus[name], (10...290).contains(x), (95...150).contains(at.menuY) else { return }; try check(); h.click(CGPoint(x: x, y: at.menuY + top)); try rest(0.25); h.move(CGPoint(x: at.panelW / 2, y: panel.midY)); try rest(0.45) }
    /// Whether Bee Swarm is already open, so that nobody is moved to another server.
    func isOpen() -> Bool {
        say("Looking for Bee Swarm", 0.02); if !h.ready() { h.raise() }
        for _ in 0..<2 { if stop { return false }; if h.ready(), let l = try? look(CGRect(origin: .zero, size: h.size)), playing(l) { return true }; h.rest(0.8) }; return false
    }
    private func playing(_ l: [Line]) -> Bool { l.contains { let t = norm($0.t); return t.contains("viewhive") || t.contains("makehoney") || t.contains("claimhive") || ($0.y < 110 && (t.contains("honey") || t.contains("pollen"))) } }
    /// Everything at once. `join` is called when the game is not open yet.
    func run(join: (() -> Void)?) throws {
        let open = join != nil && isOpen(); if let j = join, !open, !stop { say("Opening Bee Swarm", 0.02); j() }; try waitForGame(join != nil ? 240 : 25, atHive: join == nil ? 4 : open ? 30 : 120)
        try handsOff(); h.raise(); enlarge(); if !h.full { notes.append("macOS did not put Roblox in full screen, so I read it in its window. You can press the green button of the Roblox window yourself.") }; h.rest(0.9)
        if h.full { h.move(CGPoint(x: 370, y: 10)); h.rest(0.2) } // a menu bar that is still open over the game closes when the pointer passes it
        h.move(CGPoint(x: h.size.width * 0.45, y: h.size.height * 0.62)); h.rest(0.3); armed = true; try check(); if h.full, let i = h.shot(CGRect(x: 0, y: 0, width: h.size.width, height: 64)) { pad = strip(i, Double(i.width) / h.size.width) }
        pages.append(["kind": "top", "lines": try look(CGRect(x: 0, y: 0, width: h.size.width, height: 60 + top)).map(\.json)])
        say("Reading your buffs", 0.12); try buffs()
        say("Reading your stats", 0.35); try list("stats")
        say("Reading your items", 0.55); try list("inventory")
        say("Looking at your hive", 0.92); try view(); armed = false
        if found == false && h.full { say("Putting the window back", 0.98); _ = h.fill(false) }
    }
    /// Full screen first: nothing covers the game then, and everything sits where it was measured. Roblox can open a new window while it loads, so this is asked again, but not forever.
    func enlarge() { if found == nil { found = h.full }; if h.full || tries >= 3 { return }; tries += 1; say("Putting Bee Swarm in full screen", 0.04); h.raise(); _ = h.fill(true) }
    /// Starts only when the person has let go, so that a hand still on the mouse does not stop it at once.
    func handsOff() throws { var t = 0.0; while h.idle() < 2.5 { if stop || h.disturbed() { throw Halt(why: "Stopped.") }; if t > 60 { throw Halt(why: "The mouse or keyboard was used the whole time, so I did not start.") }; say("Now let go of the mouse and keyboard", 0.09); h.rest(0.5); t += 0.5 } }
    /// Waits for the game, then a while longer until the player stands at their hive. Without a hive it goes on and skips the picture.
    func waitForGame(_ seconds: Double, atHive patience: Double) throws {
        var t = 0.0, seen = -1.0; while true { if stop || h.disturbed() { throw Halt(why: "Stopped.") }
            if !h.ready() && t.truncatingRemainder(dividingBy: 6) == 0 { h.raise() } // a full-screen game sits on its own desktop until it is brought to the front
            if h.ready() { enlarge() }
            if h.ready(), let l = try? look(CGRect(origin: .zero, size: h.size)) { if l.contains(where: { let t = norm($0.t); return t.contains("viewhive") || t.contains("makehoney") }) { return }
                if seen < 0 && playing(l) { seen = t } }
            if seen >= 0 { if t - seen >= patience { return }; say("Claim your hive and stand next to it", 0.07) } else { say("Waiting for Bee Swarm", 0.05); if t >= seconds { throw Halt(why: "I could not find Bee Swarm on the screen. Open it, claim your hive, and press Read my account again.") } }
            h.rest(2); t += 2 }
    }
    /// Points at every icon of the bar under the honey: buffs, nectar, worn gear and amulets. Each one opens a dark box with its name and bonuses.
    func buffs() throws {
        let y = at.buffY + top, all = CGRect(origin: .zero, size: h.size); let before = Set(try look(CGRect(x: 0, y: y, width: h.size.width, height: 300)).map { norm($0.t) }); var empty = 0, x = at.first
        while x < h.size.width - 10 && empty < 5 { h.move(CGPoint(x: x, y: y)); try rest(0.28); guard let i = h.shot(all) else { throw Halt(why: "I could not see the Roblox window any more.") }
            var l: [Line] = []; for b in boxes(i, CGPoint(x: x, y: y)) { let k = Double(i.width) / h.size.width; guard let c = i.cropping(to: CGRect(x: b.minX * k, y: b.minY * k, width: b.width * k, height: b.height * k).integral) else { continue }; l = ocr(c, k, b.origin, words: words).filter { abs($0.x + $0.w / 2 - b.midX) < 12 } /* every line of the box is centered; stack numbers of the icons behind it shine through at the side */; if let a = l.first, a.t.filter(\.isLetter).count > 3, !before.contains(norm(a.t)) { break }; l = [] }
            if l.isEmpty { empty += 1 } else { empty = 0; let s = l.map(\.t); if (pages.last?["lines"] as? [[String: Any]])?.compactMap({ $0["t"] as? String }) != s { pages.append(["kind": "buff", "lines": l.map(\.json)]) } }; x += at.icon }
        try gear(); h.move(CGPoint(x: h.size.width * 0.45, y: h.size.height * 0.62)); try rest(0.2); if !pages.contains(where: { $0["kind"] as? String == "buff" }) { notes.append("No buff showed a text when I pointed at the top left.") }
    }
    /// The game shows worn gear and amulets either in the top bar or right of the hotbar, and can change that while you play. There they stand in rows of four, filled from the bottom left. So both places are looked at. Gamepasses stand first and may show nothing that can be read, so it goes on until two rows in a row stay empty, or one row after the first gear.
    func gear() throws {
        h.move(CGPoint(x: h.size.width * 0.45, y: h.size.height * 0.62)); try rest(0.3); let all = CGRect(origin: .zero, size: h.size); func title(_ p: [String: Any]) -> String { norm((p["lines"] as? [[String: Any]])?.first?["t"] as? String ?? "") }
        func area(_ p: CGPoint) -> CGRect { CGRect(x: p.x - 420, y: p.y - 380, width: 840, height: h.size.height - p.y + 380).intersection(all) }
        let start = CGPoint(x: h.size.width / 2 + at.gearX, y: h.size.height - at.gearY), before = Set(try look(area(start)).map { norm($0.t) }); var empty = 0, any = false
        for n in 0..<24 where empty < (any ? 4 : 8) { let p = CGPoint(x: start.x + Double(n % 4) * at.gearStep, y: start.y - Double(n / 4) * at.gearStep); guard p.x < h.size.width - 4 else { continue }; h.move(p); try rest(0.32)
            var l = try text(near: p, area(p), before); if l.isEmpty { try rest(0.3); l = try text(near: p, area(p), before) }; if l.isEmpty { empty += 1; continue }; empty = 0; any = true
            let t = norm(l[0].t); if !pages.contains(where: { $0["kind"] as? String == "buff" && title($0) == t }) { pages.append(["kind": "buff", "lines": l.map(\.json)]) } }
        let worn = ["amulet", "guard", "mask", "belt", "boots", "clogs", "hat", "helmet"]; if !pages.contains(where: { p in p["kind"] as? String == "buff" && worn.contains { title(p).contains($0) } }) { notes.append("I found no gear or amulets, neither in the top bar nor next to the hotbar.") }
    }
    /// The text box of an icon at the bottom. It can open upward or be pushed up from the edge, and the floor behind it can be just as dark, so it is found by its text: new lines, one under the other, all with the same middle, on a dark ground.
    func text(near p: CGPoint, _ r: CGRect, _ before: Set<String>) throws -> [Line] {
        try check(); guard let i = h.shot(r) else { throw Halt(why: "I could not see the Roblox window any more.") }; let k = Double(i.width) / r.width, n = i.width, m = i.height; var px = [UInt8](repeating: 0, count: n * m)
        guard let c = CGContext(data: &px, width: n, height: m, bitsPerComponent: 8, bytesPerRow: n, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0) else { return [] }; c.draw(i, in: CGRect(x: 0, y: 0, width: n, height: m))
        func dark(_ x: Double, _ y: Double) -> Bool { let a = Int((x - r.minX) * k), b = Int((y - r.minY) * k); return a >= 0 && a < n && b >= 0 && b < m && px[b * n + a] < 110 }
        let l = ocr(bright(i) ?? i, k, r.origin, words: words).filter { !before.contains(norm($0.t)) && dark($0.x - 4, $0.y + $0.h / 2) && dark($0.x + $0.w + 4, $0.y + $0.h / 2) }.sorted { $0.y < $1.y }; var best: [Line] = []
        for a in l { var g = [a]; for b in l where b.y > g.last!.y + 6 && b.y - g.last!.y < 26 && abs(b.x + b.w / 2 - a.x - a.w / 2) < 8 { g.append(b) }
            let x0 = g.map(\.x).min()!, x1 = g.map { $0.x + $0.w }.max()!; if g.count > max(1, best.count), a.t.filter(\.isLetter).count > 3, x0 < p.x + 60, x1 > p.x - 60 { best = g } }
        return best
    }
    /// Where the dark box can be: right of the pointer, or left of it in the right half of the window. Its corner is at the pointer.
    func boxes(_ i: CGImage, _ p: CGPoint) -> [CGRect] {
        let k = Double(i.width) / h.size.width, n = i.width, m = i.height; var px = [UInt8](repeating: 0, count: n * m); guard let c = CGContext(data: &px, width: n, height: m, bitsPerComponent: 8, bytesPerRow: n, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0) else { return [] }; c.draw(i, in: CGRect(x: 0, y: 0, width: n, height: m))
        func dark(_ x: Double, _ y: Double) -> Bool { let a = Int(x * k), b = Int(y * k); return a >= 0 && a < n && b >= 0 && b < m && px[b * n + a] < 100 }
        return [1.0, -1.0].compactMap { d in let x0 = d > 0 ? p.x + 16 : p.x - 4, y0 = p.y + 3; var w = 0.0, t = 0.0; while w < 420 && dark(x0 + d * w, y0) { w += 0.5 }; while t < 420 && dark(x0 + d * 1.5, y0 + t) { t += 0.5 }; guard w > 45, t > 12 else { return nil }; return CGRect(x: d > 0 ? x0 : x0 - w, y: p.y, width: w, height: t + 2) }
    }
    /// Opens one menu and reads it from top to bottom. Every row is seen in several pictures, and the reading that came up most often counts.
    func list(_ kind: String) throws {
        let before = try look(panel); try menu(kind); var now = try look(panel); if now.count < 3 || now.map(\.t) == before.map(\.t) { try menu(kind); now = try look(panel) }
        if now.count < 3 { notes.append("The \(kind) menu did not open."); return }
        for _ in 0..<12 { h.wheel(60); try rest(0.05) }; try rest(0.35); var page = try look(panel), off = 0.0, same = 0, step = 4, n = 0, end = false; let top = panel.minY, low = panel.maxY
        var rows: [(x: Double, y: Double, all: [Line])] = []
        // rows cut in half at the edges of the picture are not used
        func take(_ p: [Line]) { for a in p where a.y > top + 3 && a.y + a.h < low - 6 { if let i = rows.lastIndex(where: { abs($0.y - a.y - off) < 7 && abs($0.x - a.x) < 14 }) { rows[i].all.append(a) } else { rows.append((a.x, a.y + off, [a])) } } }
        take(page)
        while n < 200 { n += 1; h.wheel(-step); try rest(0.3); let next = try look(panel); let d = shift(page, next)
            guard let d = d else { if next.map({ norm($0.t) }) == page.map({ norm($0.t) }) || next.isEmpty { same += 1; if same >= 2 { end = !next.isEmpty; break } } else if step > 1 { h.wheel(step); try rest(0.3); step = max(1, step / 2) } else { off += panel.height; take(next); page = next }; continue }
            if d < 4 { same += 1; if same >= 2 { end = true; break }; continue }; same = 0; off += d; take(next); page = next
            if d < panel.height * 0.2 && step < 40 { step += max(1, step / 2) } else if d > panel.height * 0.42 && step > 1 { step = max(1, step * 2 / 3) }; say(kind == "stats" ? "Reading your stats" : "Reading your items", (kind == "stats" ? 0.35 : 0.55) + min(0.3, Double(n) * 0.006)) }
        let all: [Line] = rows.map { r in var c: [String: Double] = [:]; for a in r.all { c[a.t, default: 0] += a.c }; let t = c.max { ($0.value, $0.key) < ($1.value, $1.key) }!.key; var l = r.all.first { $0.t == t }!; l.x = r.x; l.y = r.y; return l }.sorted { abs($0.y - $1.y) > 5 ? $0.y < $1.y : $0.x < $1.x }
        pages.append(["kind": kind, "lines": all.map(\.json), "end": end]); try menu(kind) // the same button closes it
    }
    /// How far the list moved up between two pictures: what most texts seen in both agree on. nil when nothing matches.
    func shift(_ a: [Line], _ b: [Line]) -> Double? {
        var v: [Double] = []; for l in a { let k = norm(l.t); if k.count < 3 { continue }; let m = b.filter { norm($0.t) == k && abs($0.x - l.x) < 6 }; if m.count == 1 && a.filter({ norm($0.t) == k }).count == 1 { v.append(l.y - m[0].y) } }
        if v.isEmpty { return nil }; let moving = v.filter { $0 > 3 }; let u = moving.isEmpty ? v : moving; return u.sorted()[u.count / 2]
    }
    /// Uses the game's own View Hive, if the player stands at the hive.
    func view() throws {
        let all = CGRect(origin: .zero, size: h.size); func offered() throws -> Bool { try look(all).contains { norm($0.t).contains("viewhive") } }
        guard try offered() else { notes.append("You were not standing at your hive, so there is no picture of it. Scan one yourself under Hive Builder."); return }
        h.viewKey(); try rest(1.6); hive = h.shot(all); h.viewKey(); try rest(0.3)
    }
}
/// The real thing: Roblox on this Mac.
final class Mac: Hands {
    static var id = "com.roblox.RobloxPlayer"; var frame = CGRect.zero, win: CGWindowID = 0, last: CGPoint?, full = false
    static var app: NSRunningApplication? { NSRunningApplication.runningApplications(withBundleIdentifier: id).first }
    /// macOS tells a running program only what was allowed when it started. A new copy of the program gets today's answer, so a permission counts at once, without opening the app again.
    static var allowed = false
    static var sees: Bool {
        if allowed || CGPreflightScreenCaptureAccess() { return true }; guard Bundle.main.bundleIdentifier == "app.bss-hive-lab", let u = Bundle.main.executableURL else { return false }
        let p = Process(); p.executableURL = u; p.arguments = ["--may-see"]; do { try p.run() } catch { return false }; p.waitUntilExit(); allowed = p.terminationStatus == 0; return allowed }
    /// An old entry of this app that no longer fits stays switched on in System Settings, but does not count and blocks the question. So this app's own entry is cleared first.
    static func forget(_ what: [String]) { guard let id = Bundle.main.bundleIdentifier else { return }; for w in what { let p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/bin/tccutil"); p.arguments = ["reset", w, id]; p.standardOutput = FileHandle.nullDevice; p.standardError = FileHandle.nullDevice; if (try? p.run()) != nil { p.waitUntilExit() } } }
    static func askToSee() -> Bool { forget(["ScreenCapture"]); return CGRequestScreenCaptureAccess() }
    static func askToMove() { forget(["Accessibility", "PostEvent"]); AXIsProcessTrustedWithOptions([kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary) }
    static var moves: Bool { AXIsProcessTrusted() && CGPreflightPostEventAccess() }
    var size: CGSize { frame.size }
    var top: Double { if full { return 0 }; if #available(macOS 26, *) { return 32 }; return 28 }
    /// The Roblox windows as macOS's accessibility service knows them, and whether one is in full screen. nil when macOS does not say.
    private var windows: [AXUIElement] { guard let p = Mac.app?.processIdentifier else { return [] }; let a = AXUIElementCreateApplication(p); AXUIElementSetMessagingTimeout(a, 2); var v: CFTypeRef?; guard AXUIElementCopyAttributeValue(a, kAXWindowsAttribute as CFString, &v) == .success else { return [] }; return v as? [AXUIElement] ?? [] }
    private func flag(_ w: AXUIElement, _ k: String) -> Bool? { var v: CFTypeRef?; guard AXUIElementCopyAttributeValue(w, k as CFString, &v) == .success else { return nil }; return v as? Bool }
    private func box(_ w: AXUIElement) -> CGRect {
        var p = CGPoint.zero, z = CGSize.zero, v: CFTypeRef?; if AXUIElementCopyAttributeValue(w, kAXPositionAttribute as CFString, &v) == .success, let x = v, CFGetTypeID(x) == AXValueGetTypeID() { AXValueGetValue(x as! AXValue, .cgPoint, &p) }
        if AXUIElementCopyAttributeValue(w, kAXSizeAttribute as CFString, &v) == .success, let x = v, CFGetTypeID(x) == AXValueGetTypeID() { AXValueGetValue(x as! AXValue, .cgSize, &z) }; return CGRect(origin: p, size: z) }
    /// The real window. In full screen macOS lays an empty window of its own behind it, which is not a standard window and always says it is not in full screen.
    private func main(_ l: [AXUIElement]) -> AXUIElement? { l.filter { w in var v: CFTypeRef?; return AXUIElementCopyAttributeValue(w, kAXSubroleAttribute as CFString, &v) == .success && v as? String == kAXStandardWindowSubrole && flag(w, "AXFullScreen") != nil }.max { box($0).width < box($1).width } }
    func fill(_ on: Bool) -> Bool {
        guard let w = main(windows) else { return false }; if flag(w, "AXFullScreen") == on { return ready() && full == on }
        guard AXUIElementSetAttributeValue(w, "AXFullScreen" as CFString, on ? kCFBooleanTrue : kCFBooleanFalse) == .success else { return false }
        var t = 0.0, was = CGRect.null; while t < 6 { rest(0.25); t += 0.25; let ok = ready() && main(windows) != nil; if ok && full == on && frame == was && t >= 1.5 { return true }; was = ok ? frame : .null }; return full == on // the animation takes about a second
    }
    func ready() -> Bool {
        guard let p = Mac.app?.processIdentifier, let l = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else { return false }
        let ax = windows, m = main(ax), at = m.map(box); var best: (CGRect, CGWindowID)?, same = false
        for w in l where (w[kCGWindowOwnerPID as String] as? pid_t) == p && (w[kCGWindowLayer as String] as? Int) == 0 { if let b = w[kCGWindowBounds as String] as? NSDictionary, let r = CGRect(dictionaryRepresentation: b), let n = w[kCGWindowNumber as String] as? CGWindowID, r.width > 400, r.height > 300 {
            let this = at.map { abs($0.minX - r.minX) < 2 && abs($0.minY - r.minY) < 2 && abs($0.width - r.width) < 2 && abs($0.height - r.height) < 2 } ?? false; if (this && !same) || (this == same && r.width * r.height > (best?.0.width ?? 0) * (best?.0.height ?? 0)) { best = (r, n); same = this } } }
        guard let b = best else { return false }; frame = b.0; win = b.1
        full = ax.isEmpty ? NSScreen.screens.contains { abs($0.frame.width - frame.width) < 0.6 && abs($0.frame.height - frame.height) < 0.6 } : m.flatMap { flag($0, "AXFullScreen") } ?? false; return true
    }
    /// Newer macOS versions only let the app in front hand the front over, so this hands it over first and asks the second way if that failed.
    func raise() {
        guard Mac.app != nil else { return }
        if !front() { DispatchQueue.main.sync { if #available(macOS 14, *) { NSApp.yieldActivation(toApplicationWithBundleIdentifier: Mac.id) }; _ = Mac.app?.activate(options: [.activateIgnoringOtherApps]) }; rest(0.6)
            if !front(), let p = Mac.app?.processIdentifier { AXUIElementSetAttributeValue(AXUIElementCreateApplication(p), kAXFrontmostAttribute as CFString, kCFBooleanTrue); rest(0.6) } }
        if !ready() { for w in windows where flag(w, kAXMinimizedAttribute) == true { AXUIElementSetAttributeValue(w, kAXMinimizedAttribute as CFString, kCFBooleanFalse); rest(0.8); break } }; _ = ready(); last = nil
    }
    func idle() -> Double { CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!) }
    func front() -> Bool { NSWorkspace.shared.frontmostApplication?.bundleIdentifier == Mac.id }
    func disturbed() -> Bool { if CGEventSource.keyState(.combinedSessionState, key: 53) { return true }; guard let l = last, let c = CGEvent(source: nil)?.location else { return false }; return hypot(c.x - l.x, c.y - l.y) > 14 }
    func rest(_ s: Double) { Thread.sleep(forTimeInterval: s) }
    func shot(_ r: CGRect) -> CGImage? {
        let f = FileManager.default.temporaryDirectory.appendingPathComponent("look-\(UUID().uuidString).png"), p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); p.arguments = ["-x", "-o", "-l\(win)", f.path]; defer { try? FileManager.default.removeItem(at: f) }
        do { try p.run() } catch { return nil }; p.waitUntilExit(); guard let s = CGImageSourceCreateWithURL(f as CFURL, nil), let i = CGImageSourceCreateImageAtIndex(s, 0, [kCGImageSourceShouldCacheImmediately: true] as CFDictionary) else { return nil }
        let k = Double(i.width) / frame.width; return i.cropping(to: CGRect(x: r.minX * k, y: r.minY * k, width: r.width * k, height: r.height * k).integral)
    }
    private func send(_ t: CGEventType, _ p: CGPoint) { CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap) }
    func move(_ p: CGPoint) { let q = CGPoint(x: frame.minX + p.x, y: frame.minY + p.y); send(.mouseMoved, CGPoint(x: q.x - 2, y: q.y)); rest(0.04); send(.mouseMoved, q); last = q; rest(0.04) } // the game notices the pointer only when it moves
    func click(_ p: CGPoint) { move(p); let q = last ?? .zero; rest(0.08); send(.leftMouseDown, q); rest(0.06); send(.leftMouseUp, q) }
    func wheel(_ n: Int) { CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: Int32(n), wheel2: 0, wheel3: 0)?.post(tap: .cghidEventTap) }
    func viewKey() { for d in [true, false] { CGEvent(keyboardEventSource: nil, virtualKey: 15, keyDown: d)?.post(tap: .cghidEventTap); rest(0.07) } }
}
/// A small sign over the game that says what is happening and how to stop it.
final class Sign {
    let p = NSPanel(contentRect: NSRect(x: 0, y: 0, width: 420, height: 64), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false), a = NSTextField(labelWithString: ""), b = NSTextField(labelWithString: "Press Esc to stop. While it reads, moving the mouse stops it too.")
    init() { p.level = .statusBar; p.isOpaque = false; p.backgroundColor = .clear; p.ignoresMouseEvents = true; p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary]; p.hidesOnDeactivate = false
        let v = NSView(frame: p.contentLayoutRect); v.wantsLayer = true; v.layer?.backgroundColor = NSColor(red: 0.055, green: 0.07, blue: 0.098, alpha: 0.94).cgColor; v.layer?.cornerRadius = 12; a.font = .boldSystemFont(ofSize: 14); a.textColor = .white; b.font = .systemFont(ofSize: 12); b.textColor = NSColor(white: 0.75, alpha: 1); a.frame = NSRect(x: 16, y: 32, width: 390, height: 20); b.frame = NSRect(x: 16, y: 12, width: 390, height: 17); v.addSubview(a); v.addSubview(b); p.contentView = v }
    func show(_ t: String) { a.stringValue = t; if let s = NSScreen.main?.frame { p.setFrameOrigin(NSPoint(x: s.maxX - 440, y: s.maxY - 170)) }; p.orderFrontRegardless() }
    func hide() { p.orderOut(nil) }
}
/// What the page can ask for.
final class Game {
    var now: Reader?; let sign = Sign(); let place = "1537690962" // Bee Swarm Simulator
    var status: [String: Any] { ["screen": Mac.sees, "control": Mac.moves, "installed": NSWorkspace.shared.urlForApplication(withBundleIdentifier: Mac.id) != nil, "running": Mac.app != nil, "busy": now != nil] }
    /// Asks for the next permission that is missing, and for nothing when none is.
    func allow() { if !Mac.sees { _ = Mac.askToSee() } else if !Mac.moves { Mac.askToMove() } }
    func settings() { if let u = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_" + (Mac.sees ? "Accessibility" : "ScreenCapture")) { NSWorkspace.shared.open(u) } }
    func read(_ q: [String: Any], progress: @escaping (String, Double) -> Void, done: @escaping ([String: Any]) -> Void) {
        guard now == nil else { return done(["error": "It is already reading."]) }; guard Mac.sees, Mac.moves else { return done(["error": "macOS has not allowed this yet."]) }
        let hands = Mac(); let r = Reader(hands, places: Places(q["places"] as? [String: Any]), words: q["words"] as? [String] ?? []) { t, f in DispatchQueue.main.async { self.sign.show(t); progress(t, f) } }; now = r
        let link = URL(string: "roblox://placeID=\(place)")!; let join = { DispatchQueue.main.async { NSWorkspace.shared.open(link) } }
        DispatchQueue.global(qos: .userInitiated).async { var out: [String: Any] = [:]; let was = CGEvent(source: nil)?.location
            do { try r.run(join: join) } catch let e as Halt { out["stopped"] = e.why } catch { out["stopped"] = error.localizedDescription }
            out["pages"] = r.pages; out["notes"] = r.notes; if let i = r.hive, let d = NSBitmapImageRep(cgImage: i).representation(using: .png, properties: [:]) { out["hive"] = d.base64EncodedString() }
            DispatchQueue.main.async { if out["stopped"] == nil, let w = was { CGWarpMouseCursorPosition(w) }; self.now = nil; self.sign.hide(); NSApp.activate(ignoringOtherApps: true); done(out) } }
    }
    func text(_ png: Data, words: [String]) -> [[String: Any]] { guard let s = CGImageSourceCreateWithData(png as CFData, nil), let i = CGImageSourceCreateImageAtIndex(s, 0, nil) else { return [] }; return ocr(i, 1, words: words).map(\.json) }
}
