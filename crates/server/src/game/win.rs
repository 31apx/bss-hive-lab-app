//! The real thing: Roblox on Windows. Pictures come from the screen, texts from the recognition built into Windows 10 and 11, both only on this computer.
use super::{Hands, Line, Pic, Places, Reader, Rect};
use serde_json::{json, Value};
use std::{sync::{atomic::{AtomicBool, AtomicIsize, Ordering}, Arc, Mutex}, time::Duration};
use windows::{core::{w, PCWSTR, PWSTR}, Globalization::Language, Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapEncoder, BitmapPixelFormat, SoftwareBitmap}, Media::Ocr::OcrEngine, Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream}};
use windows::Win32::{Foundation::*, Graphics::Gdi::*, System::{LibraryLoader::GetModuleHandleW, Registry::*, SystemInformation::GetTickCount, Threading::*}, UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};
const PLACE: &str = "1537690962"; // Bee Swarm Simulator
const GAME: &str = "robloxplayerbeta.exe";
type R<T> = Result<T, String>;
fn sharp() { unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } } // real pixels, for this thread only: the size of the app's own window is worked out in scaled ones
fn sleep(s: f64) { std::thread::sleep(Duration::from_secs_f64(s)); }
/// English if it is there, because the game is in English; otherwise what the person uses.
fn engine() -> R<OcrEngine> { let f = || -> windows::core::Result<OcrEngine> { for l in OcrEngine::AvailableRecognizerLanguages()? { if l.LanguageTag()?.to_string().to_lowercase().starts_with("en") { return OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&l.LanguageTag()?)?); } } OcrEngine::TryCreateFromUserProfileLanguages() }; f().map_err(|_| "Windows has no text recognition installed. Open Windows Settings > Time & language > Language & region, add English (United States), and try again.".into()) }
/// Makes small letters larger, which the recognition needs. Smooth curves (Catmull-Rom) keep an 8 from looking like a 3.
fn grow(p: &Pic, f: f64) -> (usize, usize, Vec<u8>) {
    let (w, h) = ((p.w as f64 * f) as usize, (p.h as f64 * f) as usize); if f < 1.01 { return (p.w, p.h, p.px.clone()); }
    let taps = |n: usize, m: usize| -> Vec<([usize; 4], [f32; 4])> { (0..n).map(|x| { let a = (x as f64 + 0.5) / f - 0.5; let b = a.floor(); let t = (a - b) as f32; let c = |d: i64| (b as i64 + d).clamp(0, m as i64 - 1) as usize; ([c(-1), c(0), c(1), c(2)], [((-0.5 * t + 1.0) * t - 0.5) * t, (1.5 * t - 2.5) * t * t + 1.0, ((-1.5 * t + 2.0) * t + 0.5) * t, (0.5 * t - 0.5) * t * t]) }).collect() }; let (xs, ys) = (taps(w, p.w), taps(h, p.h));
    let mut wide = vec![0f32; w * p.h * 3]; for y in 0..p.h { let r = &p.px[y * p.w * 4..(y + 1) * p.w * 4]; for (x, (i, k)) in xs.iter().enumerate() { for c in 0..3 { wide[(y * w + x) * 3 + c] = (0..4).map(|j| r[i[j] * 4 + c] as f32 * k[j]).sum(); } } }
    let mut o = vec![255u8; w * h * 4]; for (y, (i, k)) in ys.iter().enumerate() { let row = &mut o[y * w * 4..(y + 1) * w * 4]; for x in 0..w { for c in 0..3 { row[x * 4 + c] = (0..4).map(|j| wide[(i[j] * w + x) * 3 + c] * k[j]).sum::<f32>().clamp(0.0, 255.0) as u8; } } } (w, h, o)
}
fn bitmap(w: usize, h: usize, px: &[u8]) -> windows::core::Result<SoftwareBitmap> { let d = DataWriter::new()?; d.WriteBytes(px)?; SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&d.DetachBuffer()?, BitmapPixelFormat::Bgra8, w as i32, h as i32, BitmapAlphaMode::Ignore) }
/// The texts in a picture, or its single words. Words far apart in one row become texts of their own, like the columns of a list.
fn ocr(e: &OcrEngine, p: &Pic, want: f64, single: bool) -> windows::core::Result<Vec<Line>> {
    let max = OcrEngine::MaxImageDimension()? as f64; let f = (want / p.scale()).clamp(1.0, 4.0).min(max / p.w.max(p.h) as f64); let (w, h, px) = grow(p, f); let k = p.scale() * f; let r = e.RecognizeAsync(&bitmap(w, h, &px)?)?.get()?; let mut out = vec![];
    for l in r.Lines()? { let mut cur: Option<Line> = None; for q in l.Words()? { let b = q.BoundingRect()?; let a = Line { t: q.Text()?.to_string().replace('×', "x"), x: p.at.x + b.X as f64 / k, y: p.at.y + b.Y as f64 / k, w: b.Width as f64 / k, h: b.Height as f64 / k, doubt: false };
            match cur.as_mut() { Some(c) if !single && a.x - c.x - c.w < c.h.max(a.h).max(8.0) * 1.3 => { let (x1, y0, y1) = ((c.x + c.w).max(a.x + a.w), c.y.min(a.y), (c.y + c.h).max(a.y + a.h)); c.t = format!("{} {}", c.t, a.t); c.w = x1 - c.x; c.y = y0; c.h = y1 - y0; } _ => { out.extend(cur.take()); cur = Some(a); } } } out.extend(cur); }
    Ok(out)
}
fn png(p: &Pic) -> windows::core::Result<Vec<u8>> { let s = InMemoryRandomAccessStream::new()?; let e = BitmapEncoder::CreateAsync(BitmapEncoder::PngEncoderId()?, &s)?.get()?; e.SetSoftwareBitmap(&bitmap(p.w, p.h, &p.px)?)?; e.FlushAsync()?.get()?; let n = s.Size()? as u32; let d = DataReader::CreateDataReader(&s.GetInputStreamAt(0)?)?; d.LoadAsync(n)?.get()?; let mut b = vec![0u8; n as usize]; d.ReadBytes(&mut b)?; Ok(b) }
/// Reads any picture file Windows can open.
fn open(b: &[u8]) -> windows::core::Result<Pic> { let s = InMemoryRandomAccessStream::new()?; let d = DataWriter::CreateDataWriter(&s.GetOutputStreamAt(0)?)?; d.WriteBytes(b)?; d.StoreAsync()?.get()?; d.FlushAsync()?.get()?; let i = SoftwareBitmap::ConvertWithAlpha(&BitmapDecoder::CreateAsync(&s)?.get()?.GetSoftwareBitmapAsync()?.get()?, BitmapPixelFormat::Bgra8, BitmapAlphaMode::Ignore)?; let (w, h) = (i.PixelWidth()? as usize, i.PixelHeight()? as usize); let buf = windows::Storage::Streams::Buffer::Create((w * h * 4) as u32)?; i.CopyToBuffer(&buf)?; let mut px = vec![0u8; w * h * 4]; DataReader::FromBuffer(&buf)?.ReadBytes(&mut px)?; Ok(Pic { w, h, px, at: Rect { x: 0.0, y: 0.0, w: w as f64, h: h as f64 } }) }
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn to64(b: &[u8]) -> String { let mut o = String::with_capacity(b.len() / 3 * 4 + 4); for c in b.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for i in 0..4 { o.push(if i <= c.len() { B64[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' }); } } o }
fn from64(s: &str) -> Option<Vec<u8>> { let mut o = Vec::with_capacity(s.len() / 4 * 3); let (mut n, mut k) = (0u32, 0); for c in s.bytes().filter(|c| *c != b'=') { n = n << 6 | B64.iter().position(|x| *x == c)? as u32; k += 6; if k >= 8 { k -= 8; o.push((n >> k) as u8); n &= (1 << k) - 1; } } Some(o) }
/// The largest window of the Roblox player, also when it is minimized.
fn window() -> Option<HWND> {
    unsafe extern "system" fn each(h: HWND, p: LPARAM) -> BOOL { let best = &mut *(p.0 as *mut (i64, HWND)); if !IsWindowVisible(h).as_bool() { return TRUE; } let mut id = 0; GetWindowThreadProcessId(h, Some(&mut id)); let Ok(q) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) else { return TRUE }; let mut b = [0u16; 1024]; let mut n = b.len() as u32; let ok = QueryFullProcessImageNameW(q, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok(); let _ = CloseHandle(q);
        if ok && String::from_utf16_lossy(&b[..n as usize]).to_lowercase().rsplit('\\').next() == Some(GAME) { let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); let a = if IsIconic(h).as_bool() { 1 } else { (r.right - r.left) as i64 * (r.bottom - r.top) as i64 }; if a > best.0 { *best = (a, h); } } TRUE }
    let mut best = (0i64, HWND::default()); unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut best as *mut _ as isize)); } (best.0 > 0).then_some(best.1)
}
fn installed() -> bool { window().is_some() || [w!("roblox\\shell\\open\\command"), w!("roblox-player\\shell\\open\\command")].iter().any(|k| unsafe { let mut h = HKEY::default(); let ok = RegOpenKeyExW(HKEY_CLASSES_ROOT, *k, 0, KEY_READ, &mut h).is_ok(); if ok { let _ = RegCloseKey(h); } ok }) }
/// Windows lets a program bring a window to the front only if it was the last one to give input. An empty mouse event, which does nothing, makes it that.
fn to_front(h: HWND) { unsafe { send(&[mouse(0, 0, 0, MOUSE_EVENT_FLAGS(0))]); let _ = SetForegroundWindow(h); } }
fn send(i: &[INPUT]) { unsafe { SendInput(i, std::mem::size_of::<INPUT>() as i32); } }
fn mouse(dx: i32, dy: i32, data: i32, f: MOUSE_EVENT_FLAGS) -> INPUT { INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: f, time: 0, dwExtraInfo: 0 } } } }
fn cursor() -> POINT { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } p }
struct Win { win: HWND, x: i32, y: i32, w: i32, h: i32, k: f64, ocr: OcrEngine, last: Option<(i32, i32)> }
impl Win { fn go(&mut self, x: i32, y: i32) { unsafe { let (l, t, w, h) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1), GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1)); let n = |v: i32, a: i32, s: i32| (((v - a) as f64 + 0.5) * 65536.0 / s as f64) as i32; send(&[mouse(n(x, l, w), n(y, t, h), 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK)]); } } }
impl Hands for Win {
    fn size(&self) -> (f64, f64) { (self.w as f64 / self.k, self.h as f64 / self.k) }
    fn full(&self) -> bool { unsafe { if IsZoomed(self.win).as_bool() { return true; } let mut m = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromWindow(self.win, MONITOR_DEFAULTTONEAREST), &mut m); self.w >= m.rcMonitor.right - m.rcMonitor.left && self.h >= m.rcMonitor.bottom - m.rcMonitor.top } }
    fn ready(&mut self) -> bool { let Some(h) = window() else { return false }; unsafe { if IsIconic(h).as_bool() { return false; } let mut r = RECT::default(); let mut p = POINT::default(); if GetClientRect(h, &mut r).is_err() || !ClientToScreen(h, &mut p).as_bool() || r.right < 400 || r.bottom < 300 { return false; } self.win = h; self.x = p.x; self.y = p.y; self.w = r.right; self.h = r.bottom; true } }
    fn raise(&mut self) { let Some(h) = window() else { return }; unsafe { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); sleep(0.8); } if GetForegroundWindow() != h { to_front(h); sleep(0.6); } } self.ready(); self.last = None; }
    fn front(&self) -> bool { unsafe { GetForegroundWindow() == self.win } }
    fn disturbed(&self) -> bool { if unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0 { return true; } let Some((x, y)) = self.last else { return false }; let c = cursor(); ((c.x - x) as f64).hypot((c.y - y) as f64) > 14.0 }
    fn rest(&mut self, s: f64) { sleep(s); }
    fn fill(&mut self, on: bool) -> bool { unsafe { let _ = ShowWindow(self.win, if on { SW_MAXIMIZE } else { SW_RESTORE }); } let mut was = (0, 0); for i in 0..20 { sleep(0.25); if self.ready() && self.full() == on && was == (self.w, self.h) && i >= 3 { return true; } was = (self.w, self.h); } self.full() == on }
    fn idle(&self) -> f64 { unsafe { let mut l = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 }; if !GetLastInputInfo(&mut l).as_bool() { return 99.0; } GetTickCount().wrapping_sub(l.dwTime) as f64 / 1000.0 } }
    fn scales(&self) -> (f64, Vec<f64>) { let d = unsafe { GetDpiForWindow(self.win) } as f64 / 96.0; (self.k, if d > 1.01 { vec![1.0, d] } else { vec![1.0] }) }
    fn set_scale(&mut self, k: f64) { self.k = k; }
    fn shot(&mut self, r: Rect) -> Option<Pic> {
        let (x, y) = ((r.x * self.k).round() as i32, (r.y * self.k).round() as i32); let (w, h) = (((r.w * self.k).round() as i32).min(self.w - x), ((r.h * self.k).round() as i32).min(self.h - y)); if w < 4 || h < 4 { return None; } let mut px = vec![0u8; (w * h * 4) as usize];
        let ok = unsafe { let s = GetDC(None); let d = CreateCompatibleDC(s); let b = CreateCompatibleBitmap(s, w, h); let old = SelectObject(d, b); let ok = BitBlt(d, 0, 0, w, h, s, self.x + x, self.y + y, SRCCOPY).is_ok(); SelectObject(d, old); let mut i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }; let n = GetDIBits(d, b, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut i, DIB_RGB_COLORS); let _ = DeleteObject(b); let _ = DeleteDC(d); ReleaseDC(None, s); ok && n == h };
        ok.then(|| Pic { w: w as usize, h: h as usize, px, at: Rect { x: x as f64 / self.k, y: y as f64 / self.k, w: w as f64 / self.k, h: h as f64 / self.k } })
    }
    fn text(&mut self, p: &Pic) -> Vec<Line> { ocr(&self.ocr, p, if p.at.w > 1000.0 { 2.0 } else { 3.0 }, false).unwrap_or_default() }
    /// On plain ground in its own color, at several sizes. A short text stands there several times, close together and further apart, because the recognition passes over lonely ones.
    fn read(&mut self, p: &Pic, hard: bool) -> Vec<String> {
        let g = [p.px[0], p.px[1], p.px[2], 255]; let k = p.scale(); let ink = |x: usize| (0..p.h).any(|y| { let i = (y * p.w + x) * 4; (0..3).any(|c| p.px[i + c].abs_diff(g[c]) > 60) }); let Some(a) = (0..p.w).find(|x| ink(*x)) else { return vec![] }; let b = (0..p.w).rev().find(|x| ink(*x)).unwrap_or(a); let side = (3.0 * k) as usize; let (a, b) = (a.saturating_sub(side), (b + side + 1).min(p.w)); let wide = b - a; let pad = (12.0 * k) as usize; let mut out = vec![];
        let plans: &[(usize, f64, &[f64])] = if wide as f64 / k < 110.0 { &[(5, 3.0, &[2.0, 3.0, 4.0]), (3, 28.0, &[2.5, 3.5])] } else { &[(1, 0.0, &[2.0, 2.5, 3.0, 4.0])] };
        let more: &[(usize, f64, &[f64])] = if hard { &[(3, 12.0, &[2.0, 3.0, 4.0]), (3, 45.0, &[2.0, 3.0, 4.0]), (8, 6.0, &[2.0, 2.5, 3.0]), (2, 80.0, &[2.0, 3.0])] } else { &[] };
        for (q, (n, gap, sizes)) in plans.iter().chain(more).enumerate() { if q >= plans.len() && out.len() >= 8 { break; } let step = wide + (gap * k) as usize; let (w, h) = (2 * pad + step * (n - 1) + wide, p.h + 2 * pad); let mut c = Pic { w, h, px: g.repeat(w * h), at: Rect { x: 0.0, y: 0.0, w: w as f64 / k, h: h as f64 / k } }; for i in 0..*n { for y in 0..p.h { let o = ((y + pad) * w + pad + i * step) * 4; c.px[o..o + wide * 4].copy_from_slice(&p.px[(y * p.w + a) * 4..(y * p.w + b) * 4]); } }
            for z in *sizes { let Ok(l) = ocr(&self.ocr, &c, *z, true) else { continue }; let mut s = vec![Vec::<&Line>::new(); *n]; for q in &l { let i = (((q.mid() * k) - pad as f64) / step as f64).max(0.0) as usize; if let Some(v) = s.get_mut(i) { v.push(q); } } for v in s { let t = v.iter().map(|q| q.t.as_str()).collect::<Vec<_>>().join(" "); if !t.is_empty() { out.push(t); } } } }
        out
    }
    fn point(&mut self, x: f64, y: f64) { let (a, b) = (self.x + (x * self.k).round() as i32, self.y + (y * self.k).round() as i32); self.go(a - 2, b); sleep(0.04); self.go(a, b); self.last = Some((a, b)); sleep(0.04); } // the game notices the pointer only when it moves
    fn click(&mut self, x: f64, y: f64) { self.point(x, y); sleep(0.08); let (d, u) = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) }; send(&[mouse(0, 0, 0, d)]); sleep(0.06); send(&[mouse(0, 0, 0, u)]); }
    fn wheel(&mut self, n: i32) { for _ in 0..n.abs() { send(&[mouse(0, 0, 120 * n.signum(), MOUSEEVENTF_WHEEL)]); } }
    fn view_key(&mut self) { for f in [KEYEVENTF_SCANCODE, KEYEVENTF_SCANCODE | KEYEVENTF_KEYUP] { send(&[INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: 0x13, dwFlags: f, time: 0, dwExtraInfo: 0 } } }]); sleep(0.07); } } // the key at the place of R
}
/// A small sign over the game that says what is happening and how to stop it. It is left out of all pictures; where Windows cannot do that, it is not shown.
struct Sign(Arc<AtomicIsize>);
static WORDS: Mutex<String> = Mutex::new(String::new());
unsafe extern "system" fn paint(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m { WM_PAINT => { let mut p = PAINTSTRUCT::default(); let d = BeginPaint(h, &mut p); let k = GetDpiForWindow(h) as i32; let s = |v: i32| v * k / 96; SetBkMode(d, TRANSPARENT);
            for (t, y, z, w, c) in [(WORDS.lock().map(|w| w.clone()).unwrap_or_default(), 12, 18, 700, 0xffffff), ("Press Esc to stop. While it reads, moving the mouse stops it too.".to_string(), 36, 15, 400, 0xc0c0c0)] { let f = CreateFontW(-s(z), 0, 0, 0, w, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI")); let o = SelectObject(d, f); SetTextColor(d, COLORREF(c)); let mut v: Vec<u16> = t.encode_utf16().collect(); if v.is_empty() { v.push(32); } /* Windows crashes on an empty text */ let mut r = RECT { left: s(16), top: s(y), right: s(444), bottom: s(y + 24) }; DrawTextW(d, &mut v, &mut r, DT_SINGLELINE | DT_NOPREFIX); SelectObject(d, o); let _ = DeleteObject(f); } let _ = EndPaint(h, &p); LRESULT(0) }
        WM_CLOSE => { let _ = DestroyWindow(h); LRESULT(0) } WM_DESTROY => { PostQuitMessage(0); LRESULT(0) } _ => DefWindowProcW(h, m, a, b) }
}
impl Sign {
    fn new() -> Sign { let s = Arc::new(AtomicIsize::new(0)); let o = s.clone(); let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || unsafe { sharp(); let i: HINSTANCE = GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default(); let c = WNDCLASSW { lpfnWndProc: Some(paint), hInstance: i, lpszClassName: w!("HiveLabSign"), hbrBackground: CreateSolidBrush(COLORREF(0x19120e)), ..Default::default() }; RegisterClassW(&c); let k = GetDpiForSystem() as i32; let (w, h) = (460 * k / 96, 70 * k / 96);
            let made = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT, w!("HiveLabSign"), PCWSTR::null(), WS_POPUP, GetSystemMetrics(SM_CXSCREEN) - w - 20, 150 * k / 96, w, h, None, None, i, None); let Ok(n) = made else { let _ = tx.send(()); return }; let _ = SetLayeredWindowAttributes(n, COLORREF(0), 240, LWA_ALPHA); if SetWindowDisplayAffinity(n, WDA_EXCLUDEFROMCAPTURE).is_ok() { let _ = ShowWindow(n, SW_SHOWNOACTIVATE); } o.store(n.0 as isize, Ordering::SeqCst); let _ = tx.send(()); let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).0 > 0 { DispatchMessageW(&m); } }); let _ = rx.recv_timeout(Duration::from_secs(3)); Sign(s) }
    fn show(&self, t: &str) { if let Ok(mut w) = WORDS.lock() { if *w == t { return; } *w = t.into(); } let h = self.0.load(Ordering::SeqCst); if h != 0 { unsafe { let _ = InvalidateRect(HWND(h as *mut _), None, TRUE); } } }
}
impl Drop for Sign { fn drop(&mut self) { let h = self.0.load(Ordering::SeqCst); if h != 0 { unsafe { let _ = PostMessageW(HWND(h as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0)); } } } }
#[derive(Default)] struct Now { busy: bool, text: String, done: f64, out: Option<Value> }
static NOW: Mutex<Option<Now>> = Mutex::new(None);
static STOP: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
fn now<T>(f: impl FnOnce(&mut Now) -> T) -> T { let mut n = NOW.lock().unwrap_or_else(|e| e.into_inner()); f(n.get_or_insert_with(Default::default)) }
fn work(places: Value, words: Vec<String>, stop: Arc<AtomicBool>) -> R<Value> {
    sharp(); let ocr = engine()?; let back = unsafe { GetForegroundWindow() }; let was = cursor(); let sign = Sign::new(); let mut h = Win { win: HWND::default(), x: 0, y: 0, w: 0, h: 0, k: 1.0, ocr, last: None };
    let mut r = Reader::new(&mut h, Places::new(&places), &words, stop, |t, d| { sign.show(t); now(|n| { n.text = t.into(); n.done = d; }); }); let mut join = || { let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &format!("roblox://placeId={PLACE}")]).spawn(); };
    let e = r.run(Some(&mut join)); let mut o = json!({"pages": r.pages, "notes": r.notes}); if let Some(p) = r.hive.take() { if let Ok(b) = png(&p) { o["hive"] = json!(to64(&b)); } } drop(r);
    match e { Err(e) => o["stopped"] = json!(e), Ok(()) => unsafe { let _ = SetCursorPos(was.x, was.y); } } if !back.is_invalid() { to_front(back); } Ok(o)
}
/// What the page can ask for. A reading runs on its own; the page asks for its state until it is done.
pub fn ask(q: &Value) -> R<Value> {
    match q["game"].as_str().unwrap_or("") {
        "status" => { let on = installed(); Ok(now(|n| json!({"screen": true, "control": true, "installed": on, "busy": n.busy, "text": n.text, "done": n.done}))) }
        "stop" => { if let Some(s) = STOP.lock().unwrap_or_else(|e| e.into_inner()).as_ref() { s.store(true, Ordering::SeqCst); } Ok(json!({})) }
        "result" => Ok(now(|n| if n.busy { json!({"busy": true, "text": n.text, "done": n.done}) } else { n.out.take().unwrap_or(json!({"error": "There is no reading. Press Read again."})) })),
        "read" => { if !now(|n| { if n.busy { return false; } *n = Now { busy: true, text: "Starting".into(), ..Default::default() }; true }) { return Err("It is already reading.".into()); } let s = Arc::new(AtomicBool::new(false)); *STOP.lock().unwrap_or_else(|e| e.into_inner()) = Some(s.clone()); let p = q["places"].clone(); let w: Vec<String> = q["words"].as_array().into_iter().flatten().take(2000).filter_map(|x| Some(x.as_str()?.chars().take(60).collect())).collect();
            std::thread::spawn(move || { let o = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(p, w, s))).unwrap_or_else(|_| Err("Reading failed because of an error in the app.".into())).unwrap_or_else(|e| json!({"error": e})); now(|n| { n.busy = false; n.out = Some(o); }); }); Ok(json!({})) }
        "text" => { let b = q["png"].as_str().and_then(from64).ok_or("no picture")?; let p = open(&b).map_err(|_| "This file is not a picture the app can open. Use a PNG or JPG.")?; let l = ocr(&engine()?, &p, 2.0, false).map_err(|e| format!("The text could not be read: {}", e.message()))?; Ok(json!({"lines": l.iter().map(Line::json).collect::<Vec<_>>()})) }
        _ => Err("unknown request".into()),
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn base64_goes_both_ways() { for n in 0..9u8 { let b: Vec<u8> = (0..n).map(|x| x.wrapping_mul(37).wrapping_add(200)).collect(); assert_eq!(from64(&to64(&b)).unwrap(), b); } assert_eq!(to64(b"Man"), "TWFu"); assert_eq!(to64(b"M"), "TQ=="); assert!(from64("*").is_none()); }
}
