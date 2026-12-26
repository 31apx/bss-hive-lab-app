// The Mac window around Hive Lab. It starts the local server that sits next to it, shows its page, and stops it again on quit.
import Cocoa
import WebKit
final class App: NSObject, NSApplicationDelegate, WKNavigationDelegate, WKUIDelegate, WKDownloadDelegate, WKScriptMessageHandlerWithReply {
    var win: NSWindow!, web: WKWebView!; let srv = Process(), inp = Pipe(), out = Pipe(); var base: URL?, quitting = false, text = ""; lazy var game = Game()
    func applicationDidFinishLaunching(_ n: Notification) {
        signal(SIGPIPE, SIG_IGN); menu()
        let c = WKWebViewConfiguration(); c.userContentController.addScriptMessageHandler(self, contentWorld: .page, name: "hive"); web = WKWebView(frame: .zero, configuration: c); web.navigationDelegate = self; web.uiDelegate = self; web.allowsMagnification = true; web.setValue(false, forKey: "drawsBackground")
        win = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1360, height: 880), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        win.title = "BSS Hive Lab"; win.minSize = NSSize(width: 480, height: 480); win.backgroundColor = NSColor(red: 0.055, green: 0.07, blue: 0.098, alpha: 1); win.appearance = NSAppearance(named: .darkAqua); win.isReleasedWhenClosed = false; win.contentView = web
        win.center(); win.setFrameAutosaveName("main"); win.makeKeyAndOrderFront(nil); NSApp.activate(ignoringOtherApps: true); startServer()
    }
    func startServer() {
        srv.executableURL = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/hive-lab"); srv.arguments = ["serve", "--parent"]; srv.standardInput = inp; srv.standardOutput = out
        out.fileHandleForReading.readabilityHandler = { [weak self] h in
            let d = h.availableData; guard !d.isEmpty, let s = String(data: d, encoding: .utf8) else { return }
            DispatchQueue.main.async { guard let me = self, me.base == nil else { return }; me.text += s; if let r = me.text.range(of: #"http://127\.0\.0\.1:\d+"#, options: .regularExpression), me.text[r.upperBound...].first != nil, let u = URL(string: String(me.text[r])) { me.base = u; me.web.load(URLRequest(url: u)) } }
        }
        srv.terminationHandler = { [weak self] p in DispatchQueue.main.async { if let me = self, !me.quitting { if p.terminationReason == .exit && p.terminationStatus == 7 { me.quitting = true; return NSApp.terminate(nil) } ; me.fail("The simulator stopped. Open the app again. Your saved hives are safe.") } } }
        do { try srv.run() } catch { fail("The simulator could not start: \(error.localizedDescription)") }
    }
    func fail(_ t: String) { let a = NSAlert(); a.messageText = "BSS Hive Lab"; a.informativeText = t; a.runModal(); NSApp.terminate(nil) }
    func applicationShouldTerminateAfterLastWindowClosed(_ s: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ n: Notification) { quitting = true; try? inp.fileHandleForWriting.close(); if srv.isRunning { srv.terminate() } }
    // links to sources open in the normal browser; this window only ever shows the app itself
    func webView(_ w: WKWebView, decidePolicyFor a: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard let u = a.request.url else { return decisionHandler(.cancel) }
        if a.shouldPerformDownload || u.scheme == "blob" { return decisionHandler(.download) }
        if u.scheme == "about" || (u.host == base?.host && u.port == base?.port) { return decisionHandler(.allow) }
        if u.scheme == "https" || u.scheme == "http" { NSWorkspace.shared.open(u) }; decisionHandler(.cancel)
    }
    func webView(_ w: WKWebView, createWebViewWith c: WKWebViewConfiguration, for a: WKNavigationAction, windowFeatures f: WKWindowFeatures) -> WKWebView? { if let u = a.request.url, u.scheme == "https" || u.scheme == "http" { NSWorkspace.shared.open(u) }; return nil }
    func webView(_ w: WKWebView, navigationAction a: WKNavigationAction, didBecome d: WKDownload) { d.delegate = self }
    func download(_ d: WKDownload, decideDestinationUsing r: URLResponse, suggestedFilename n: String, completionHandler: @escaping (URL?) -> Void) { let p = NSSavePanel(); p.nameFieldStringValue = n; p.beginSheetModal(for: win) { r in if r == .OK, let u = p.url { try? FileManager.default.removeItem(at: u); completionHandler(u) } else { completionHandler(nil) } } }
    func webView(_ w: WKWebView, runOpenPanelWith p: WKOpenPanelParameters, initiatedByFrame f: WKFrameInfo, completionHandler: @escaping ([URL]?) -> Void) { let o = NSOpenPanel(); o.allowsMultipleSelection = p.allowsMultipleSelection; o.beginSheetModal(for: win) { completionHandler($0 == .OK ? o.urls : nil) } }
    func webView(_ w: WKWebView, runJavaScriptAlertPanelWithMessage m: String, initiatedByFrame f: WKFrameInfo, completionHandler: @escaping () -> Void) { let a = NSAlert(); a.messageText = m; a.beginSheetModal(for: win) { _ in completionHandler() } }
    func webView(_ w: WKWebView, runJavaScriptConfirmPanelWithMessage m: String, initiatedByFrame f: WKFrameInfo, completionHandler: @escaping (Bool) -> Void) { let a = NSAlert(); a.messageText = m; a.addButton(withTitle: "OK"); a.addButton(withTitle: "Cancel"); a.beginSheetModal(for: win) { completionHandler($0 == .alertFirstButtonReturn) } }
    // the scan page asks for the picture on the clipboard, or for a new one of the part of the screen the person drags over
    func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage, replyHandler: @escaping (Any?, String?) -> Void) {
        guard m.frameInfo.isMainFrame, m.frameInfo.securityOrigin.host == base?.host, m.frameInfo.securityOrigin.port == base?.port else { return replyHandler(nil, "not allowed") }
        if let q = m.body as? [String: Any], let op = q["game"] as? String { // reading the account from the game, see game.swift
            switch op {
            case "status": return replyHandler(game.status, nil)
            case "allow": game.allow(); return replyHandler(game.status, nil)
            case "settings": game.settings(); return replyHandler([:], nil)
            case "stop": game.now?.stop = true; return replyHandler([:], nil)
            case "text": guard let b = (q["png"] as? String).flatMap({ Data(base64Encoded: $0) }) else { return replyHandler(nil, "no picture") }; let g = game, w = q["words"] as? [String] ?? []; DispatchQueue.global().async { let l = g.text(b, words: w); DispatchQueue.main.async { replyHandler(["lines": l], nil) } }; return
            case "read": return game.read(q, progress: { [weak self] t, f in self?.web.evaluateJavaScript("dispatchEvent(new CustomEvent('hive-read', { detail: { text: \(Self.quote(t)), done: \(f) } }))", completionHandler: nil) }, done: { [weak self] in self?.win.makeKeyAndOrderFront(nil); replyHandler($0, nil) })
            default: return replyHandler(nil, "unknown request")
            }
        }
        switch m.body as? String {
        case "paste": replyHandler(clip().map { ["png": $0.base64EncodedString()] } ?? [:], nil)
        case "capture": capture { replyHandler($0, nil) }
        default: replyHandler(nil, "unknown request")
        }
    }
    static func quote(_ t: String) -> String { (try? JSONEncoder().encode(t)).flatMap { String(data: $0, encoding: .utf8) } ?? "''" }
    func clip() -> Data? {
        let b = NSPasteboard.general; if let u = (b.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL])?.first, let i = NSImage(contentsOf: u) { return png(i) }
        if let d = b.data(forType: .png) { return d }; return NSImage(pasteboard: b).flatMap(png)
    }
    func png(_ i: NSImage) -> Data? { i.tiffRepresentation.flatMap(NSBitmapImageRep.init(data:))?.representation(using: .png, properties: [:]) }
    func capture(_ done: @escaping ([String: String]) -> Void) {
        guard Mac.sees || Mac.askToSee() else { return done(["error": "macOS has not allowed this yet. Turn on BSS Hive Lab under System Settings > Privacy & Security > Screen & System Audio Recording, then press this again. Or press Control+Shift+Command+4, drag a box around your hive, and press Paste here."]) }
        let f = FileManager.default.temporaryDirectory.appendingPathComponent("hive-\(UUID().uuidString).png"), p = Process(); p.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); p.arguments = ["-i", "-o", "-x", f.path]
        p.terminationHandler = { _ in DispatchQueue.main.async { NSApp.unhide(nil); NSApp.activate(ignoringOtherApps: true); self.win.makeKeyAndOrderFront(nil); let d = try? Data(contentsOf: f); try? FileManager.default.removeItem(at: f); done(d.map { ["png": $0.base64EncodedString()] } ?? [:]) } }
        NSApp.hide(nil); DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { do { try p.run() } catch { NSApp.unhide(nil); done(["error": "The picture could not be taken: \(error.localizedDescription)"]) } }
    }
    func menu() {
        let m = NSMenu(); func add(_ t: String, _ items: [NSMenuItem]) { let i = NSMenuItem(); let s = NSMenu(title: t); items.forEach(s.addItem); i.submenu = s; m.addItem(i) }
        func it(_ t: String, _ a: Selector, _ k: String, _ target: AnyObject? = nil) -> NSMenuItem { let i = NSMenuItem(title: t, action: a, keyEquivalent: k); i.target = target; return i }
        add("BSS Hive Lab", [it("About BSS Hive Lab", #selector(NSApplication.orderFrontStandardAboutPanel(_:)), ""), it("Check for Updates…", #selector(update), "", self), .separator(), it("Hide BSS Hive Lab", #selector(NSApplication.hide(_:)), "h"), .separator(), it("Quit BSS Hive Lab", #selector(NSApplication.terminate(_:)), "q")])
        add("Edit", [it("Undo", Selector(("undo:")), "z"), it("Redo", Selector(("redo:")), "Z"), .separator(), it("Cut", #selector(NSText.cut(_:)), "x"), it("Copy", #selector(NSText.copy(_:)), "c"), it("Paste", #selector(NSText.paste(_:)), "v"), it("Select All", #selector(NSText.selectAll(_:)), "a")])
        add("View", [it("Zoom In", #selector(zoomIn), "+", self), it("Zoom Out", #selector(zoomOut), "-", self), it("Actual Size", #selector(zoomReset), "0", self), .separator(), it("Enter Full Screen", #selector(NSWindow.toggleFullScreen(_:)), "f")])
        add("Window", [it("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m"), it("Close", #selector(NSWindow.performClose(_:)), "w")]); NSApp.mainMenu = m
    }
    @objc func update() { win.makeKeyAndOrderFront(nil); web.evaluateJavaScript("dispatchEvent(new Event('hive-update'))", completionHandler: nil) }
    @objc func zoomIn() { web.pageZoom = min(2, web.pageZoom + 0.1) }
    @objc func zoomOut() { web.pageZoom = max(0.5, web.pageZoom - 0.1) }
    @objc func zoomReset() { web.pageZoom = 1 }
}
if CommandLine.arguments.contains("--may-see") { exit(CGPreflightScreenCaptureAccess() ? 0 : 1) } // asked by Mac.sees
let app = NSApplication.shared; let d = App(); app.delegate = d; app.setActivationPolicy(.regular); app.run()
