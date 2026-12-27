//! Updating in place, only when the person presses the button. It looks for a newer version on the app's public download page and in a few folders of
//! this computer, checks that it was signed by the maker of this app, and swaps it in after the app has quit. If anything fails, the old version comes back.
//! The download page is the only thing on the internet the app ever asks, and it is told nothing about the person.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{atomic::{AtomicBool, AtomicU16, Ordering}, Mutex}, time::Duration};
type R<T> = Result<T, String>;
/// Public half of the signing key. The secret half is outside this project; without it nobody can make an update this app accepts.
const KEY: &str = "713174b93f9940cb996e37e628ec588153246baa24ef86f6b96a56576fe4d46d";
const NAME: &str = "BSS Hive Lab"; const APP: &str = "BSS Hive Lab.app"; const EXE: &str = "BSS Hive Lab.exe"; const SYSTEM: &str = if cfg!(windows) { "windows" } else { "mac" };
/// What belongs to the app in its Windows folder. Anything else a person keeps there is left alone.
const PARTS: [&str; 6] = [EXE, "data", "ui", "LICENSES.txt", "Read me first.txt", "update.json"];
/// The exit code that tells the Mac window: quit quietly, an update is being put in.
pub const LEAVING: i32 = 7;
pub static PORT: AtomicU16 = AtomicU16::new(0); pub static LEAVE: AtomicBool = AtomicBool::new(false); static ONE: Mutex<()> = Mutex::new(());
type Version = (u32, u32, u32);
fn number(v: &str) -> Option<Version> { let p: Vec<u32> = v.split('.').map(|x| if !x.is_empty() && x.len() < 5 && x.bytes().all(|c| c.is_ascii_digit()) { x.parse().ok() } else { None }).collect::<Option<_>>()?; if p.len() == 3 { Some((p[0], p[1], p[2])) } else { None } }
fn mine() -> Version { number(env!("CARGO_PKG_VERSION")).unwrap() }
/// The version in a download's file name. Browsers add " (1)" to a second copy.
fn named(n: &str, system: &str) -> Option<Version> { let (kind, end) = if system == "mac" { ("Mac", ".dmg") } else { ("Windows", ".zip") }; let (v, rest) = n.strip_prefix("BSS-Hive-Lab-")?.split_once('-')?; let rest = rest.strip_suffix(end)?.strip_prefix(kind)?; if rest.is_empty() || (rest.starts_with(" (") && rest.ends_with(')')) { number(v) } else { None } }
/// Desktop and Downloads where Windows really keeps them: people move them to another drive, and OneDrive moves the Desktop.
#[cfg(windows)] fn known() -> Vec<PathBuf> {
    use std::os::windows::ffi::OsStringExt; #[repr(C)] struct Id(u32, u16, u16, [u8; 8]);
    #[link(name = "shell32")] extern "system" { fn SHGetKnownFolderPath(id: *const Id, flags: u32, token: *mut std::ffi::c_void, out: *mut *mut u16) -> i32; } #[link(name = "ole32")] extern "system" { fn CoTaskMemFree(p: *mut std::ffi::c_void); }
    [Id(0xB4BFCC3A, 0xDB2C, 0x424C, [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41]), Id(0x374DE290, 0x123F, 0x4565, [0x91, 0x64, 0x39, 0xC4, 0x92, 0x5E, 0x46, 0x7B])].iter().filter_map(|id| unsafe { let mut p = std::ptr::null_mut(); let ok = SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) == 0 && !p.is_null(); let r = ok.then(|| { let n = (0..).take_while(|i| *p.add(*i) != 0).count(); PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n))) }); CoTaskMemFree(p.cast()); r }).collect()
}
#[cfg(not(windows))] fn known() -> Vec<PathBuf> { vec![] }
fn folders() -> Vec<PathBuf> {
    if let Some(p) = std::env::var_os("HIVE_LAB_UPDATES") { return std::env::split_paths(&p).collect(); }
    let mut v = vec![]; for (k, d) in [(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, &["Desktop", "Downloads"][..]), ("OneDrive", &["Desktop"][..])] { if let Some(h) = std::env::var_os(k).filter(|h| !h.is_empty()) { for x in d { let p = PathBuf::from(&h).join(x); v.push(p.join(NAME)); v.push(p); } } } for p in known() { for x in [p.join(NAME), p] { if !v.contains(&x) { v.push(x); } } } v
}
/// The public download page. Tests put their own in its place, or none when they only name folders.
fn page() -> Option<String> { match std::env::var("HIVE_LAB_RELEASES") { Ok(p) => Some(p).filter(|p| !p.is_empty()), Err(_) if std::env::var_os("HIVE_LAB_UPDATES").is_some() => None, Err(_) => Some("https://github.com/31apx/bss-hive-lab-app/releases".into()) } }
/// The newest version the download page named when it was last asked.
static WEB: Mutex<Option<Version>> = Mutex::new(None);
/// Asks for one address with the curl that comes with macOS and Windows 10 or newer. Gives what it printed, or nothing when it failed.
fn curl(address: &str, seconds: &str, more: &[&std::ffi::OsStr]) -> Option<String> {
    let c = if cfg!(windows) { std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("System32\\curl.exe") } else { "/usr/bin/curl".into() }; let only = if address.starts_with("http://127.0.0.1:") { "=http" } else { "=https" };
    let go = |extra: &[&str]| hidden(Command::new(&c).args(["-q", "-s", "-f", "--proto", only, "--proto-redir", only, "--connect-timeout", "10", "--max-time", seconds]).args(extra).args(more).arg(address)).stdin(Stdio::null()).stderr(Stdio::null()).output().ok();
    let mut o = go(&[])?; if cfg!(windows) && o.status.code() == Some(35) { o = go(&["--ssl-revoke-best-effort"])?; } // some networks block the server that says which certificates were withdrawn; the download itself is still checked by its signature
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}
/// `<page>/latest` leads to `<page>/tag/v1.2.3`.
fn tagged(address: &str) -> Option<Version> { number(address.rsplit_once("/tag/v")?.1) }
/// The newest published version. An error when the page could not be reached.
fn online() -> R<Option<Version>> { let mut w = WEB.lock().unwrap(); *w = None; let Some(p) = page() else { return Ok(None) }; let o = |s: &'static str| std::ffi::OsStr::new(s); let r = curl(&format!("{p}/latest"), "20", &[o("-I"), o("-o"), o(if cfg!(windows) { "NUL" } else { "/dev/null" }), o("-w"), o("%{redirect_url}")]).ok_or("The download page could not be reached.")?; *w = tagged(&r); Ok(*w) }
fn fetch(v: Version, to: &Path) -> R<()> {
    let p = page().ok_or("There is no download page.")?; let v = text(v); let n = format!("BSS-Hive-Lab-{v}-{}", if cfg!(windows) { "Windows.zip" } else { "Mac.dmg" }); std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| format!("There is no room for the update: {e}"))?; let o = std::ffi::OsStr::new;
    curl(&format!("{p}/download/v{v}/{n}"), "600", &[o("-L"), o("--max-filesize"), o("104857600"), o("--speed-limit"), o("1000"), o("--speed-time"), o("30"), o("-o"), to.as_os_str()]).map(|_| ()).ok_or_else(|| "The new version could not be downloaded. Check your internet connection and try again.".into())
}
struct Found { version: Version, file: PathBuf }
/// The newest download in these folders, and the folders the system did not let the app read.
fn search(dirs: &[PathBuf], system: &str) -> (Option<Found>, Vec<String>) {
    let (mut best, mut blocked): (Option<Found>, Vec<String>) = (None, vec![]);
    for d in dirs { match std::fs::read_dir(d) { Ok(r) => for e in r.flatten() { if let Some(v) = named(&e.file_name().to_string_lossy(), system) { if best.as_ref().map(|b| v > b.version).unwrap_or(true) && e.path().is_file() { best = Some(Found { version: v, file: e.path() }); } } }, Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => blocked.push(d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()), Err(_) => {} } }
    (best, blocked)
}
/// The app on disk: the .app on a Mac, the unpacked folder on Windows. None when it runs from the source folder.
fn installed() -> Option<PathBuf> { if !cfg!(feature = "packaged") { return None; } let e = std::env::current_exe().ok()?; if cfg!(windows) { let d = e.parent()?.to_path_buf(); Some(d).filter(|d| d.join("data/bees.json").exists()) } else { let e = e.canonicalize().ok()?; e.ancestors().find(|p| p.extension().map(|x| x == "app").unwrap_or(false)).map(|p| p.to_path_buf()) } }
/// Why this copy cannot replace itself, or nothing.
fn obstacle() -> Option<String> {
    let Some(t) = installed() else { return Some("Only the finished app can update itself, not the source version.".into()) }; let s = t.to_string_lossy();
    if cfg!(target_os = "macos") && (s.starts_with("/Volumes/") || s.contains("/AppTranslocation/")) { return Some("Drag BSS Hive Lab into your Applications folder first, then open it from there.".into()); }
    let home = if cfg!(windows) { t.clone() } else { t.parent()?.to_path_buf() }; let probe = home.join(format!(".hive-lab-{}", std::process::id()));
    match std::fs::create_dir(&probe) { Ok(()) => { let _ = std::fs::remove_dir(&probe); None } Err(_) => Some(format!("The app may not change files in {}. Move it to a folder of your own, then try again.", home.display())) }
}
fn text(v: Version) -> String { format!("{}.{}.{}", v.0, v.1, v.2) }
pub fn look() -> Value {
    let (f, blocked) = search(&folders(), SYSTEM); let f = f.filter(|f| f.version > mine()); let problem = obstacle(); let web = if problem.is_none() { online() } else { Ok(None) }; let offline = web.is_err(); let web = web.ok().flatten().filter(|v| *v > mine() && f.as_ref().map(|f| *v > f.version).unwrap_or(true));
    let found = match (web, f) { (Some(v), _) => Some(json!({"version": text(v), "online": true})), (None, Some(f)) => Some(json!({"version": text(f.version), "folder": f.file.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string())})), _ => None };
    json!({"version": env!("CARGO_PKG_VERSION"), "problem": problem, "blocked": blocked, "offline": offline, "found": found})
}
#[derive(Debug)] struct Info { version: Version, notes: String, files: BTreeMap<String, String> }
fn unhex(s: &str) -> Option<Vec<u8>> { if s.len() % 2 != 0 || !s.is_ascii() { return None; } (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()).collect() }
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
/// Reads the signed list inside a download. Nothing in it is believed before the signature fits.
fn signed(raw: &[u8], key: &str, system: &str) -> R<Info> {
    let bad = || "This file has no valid update information, so it was not used.".to_string(); let b: Value = serde_json::from_slice(raw).map_err(|_| bad())?; let (d, s) = (b["data"].as_str().ok_or_else(bad)?, b["signature"].as_str().and_then(unhex).ok_or_else(bad)?);
    let k = ed25519_compact::PublicKey::from_slice(&unhex(key).ok_or_else(bad)?).map_err(|_| bad())?; let s = ed25519_compact::Signature::from_slice(&s).map_err(|_| bad())?; k.verify(d.as_bytes(), &s).map_err(|_| "This file was not made by the maker of BSS Hive Lab, so it was not used.".to_string())?;
    let v: Value = serde_json::from_str(d).map_err(|_| bad())?; if v["app"] != "bss-hive-lab" { return Err(bad()); } if v["system"] != system { return Err(format!("This download is for {}.", if v["system"] == "mac" { "Mac" } else { "Windows" })); }
    Ok(Info { version: v["version"].as_str().and_then(number).ok_or_else(bad)?, notes: v["notes"].as_str().unwrap_or("").chars().take(1500).collect(), files: serde_json::from_value(v["files"].clone()).map_err(|_| bad())? })
}
/// Every file below a folder with its fingerprint. Links are refused, so nothing can point outside.
fn prints(root: &Path) -> R<BTreeMap<String, String>> {
    fn walk(d: &Path, at: &str, out: &mut BTreeMap<String, String>) -> R<()> { for e in std::fs::read_dir(d).map_err(|e| e.to_string())? { let e = e.map_err(|e| e.to_string())?; let n = format!("{at}{}", e.file_name().to_string_lossy()); let t = e.file_type().map_err(|e| e.to_string())?; if t.is_dir() { walk(&e.path(), &format!("{n}/"), out)?; } else if t.is_file() { out.insert(n, hex(&Sha256::digest(std::fs::read(e.path()).map_err(|e| e.to_string())?))); } else { return Err(format!("unexpected link {n}")); } } Ok(()) }
    let mut m = BTreeMap::new(); walk(root, "", &mut m)?; Ok(m)
}
fn same(root: &Path, i: &Info) -> R<()> { let mut p = prints(root).map_err(|e| format!("The update could not be checked: {e}"))?; if SYSTEM == "windows" { p.remove("update.json"); } if !i.files.is_empty() && p == i.files { Ok(()) } else { Err("The update file is damaged or was changed, so it was not used. Get the download again.".into()) } }
fn run(c: &mut Command, what: &str) -> R<()> { let o = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map_err(|e| format!("{what}: {e}"))?; if o.success() { Ok(()) } else { Err(what.into()) } }
fn hidden(c: &mut Command) -> &mut Command { #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); } c }
/// Lays the new version out in the app's own folder and checks every file. Returns it with its description.
fn unpack(file: &Path, dir: &Path, key: &str) -> R<(PathBuf, Info)> {
    let new = dir.join("new"); let _ = std::fs::remove_dir_all(&new); std::fs::create_dir_all(&new).map_err(|e| format!("There is no room for the update: {e}"))?;
    let (app, raw) = if cfg!(windows) {
        let tar = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("System32\\tar.exe"); let zip = dir.join("take.zip"); std::fs::copy(file, &zip).map_err(|e| format!("The download could not be read: {e}"))?; run(hidden(Command::new(tar).args(["-xf", "..\\take.zip"]).current_dir(&new)), "The download could not be unzipped.")?; let _ = std::fs::remove_file(&zip); /* tar gets no folder names, because it cannot open some with letters of another language */ let a = new.join(NAME); let r = std::fs::read(a.join("update.json")); (a, r)
    } else {
        let (disk, a) = (dir.join("disk"), new.join(APP)); std::fs::create_dir_all(&disk).map_err(|e| e.to_string())?; run(Command::new("/usr/bin/hdiutil").args(["attach", "-quiet", "-nobrowse", "-noautoopen", "-readonly", "-mountpoint"]).arg(&disk).arg(file), "The download could not be opened.")?;
        let r = std::fs::read(disk.join(".update.json")); let c = if r.is_ok() { run(Command::new("/usr/bin/ditto").arg("--noqtn").arg(disk.join(APP)).arg(&a), "The new version could not be copied.") } else { Ok(()) }; let _ = run(Command::new("/usr/bin/hdiutil").args(["detach", "-quiet", "-force"]).arg(&disk), ""); c?; (a, r)
    };
    let i = signed(&raw.map_err(|_| "This download is too old or not from BSS Hive Lab, so the app cannot install it by itself.".to_string())?, key, SYSTEM)?; same(&app, &i)?; Ok((app, i))
}
/// Prepares the update and starts its helper, which waits for this app to quit. `chosen` uses the file the person picked.
pub fn install(user: &Path, chosen: bool) -> R<Value> {
    let Ok(_one) = ONE.try_lock() else { return Err("An update is already running.".into()) }; if LEAVE.load(Ordering::SeqCst) { return Err("An update is already running.".into()); }
    if let Some(p) = obstacle() { return Err(p); } let target = installed().unwrap(); let dir = user.join("update");
    let web = dir.join(if cfg!(windows) { "web.zip" } else { "web.dmg" }); let file = if chosen { picked(user) } else {
        let here = search(&folders(), SYSTEM).0.filter(|f| f.version > mine()); let v = WEB.lock().unwrap().filter(|v| *v > mine() && here.as_ref().map(|f| *v > f.version).unwrap_or(true));
        match (v.map(|v| fetch(v, &web)), here) { (Some(Ok(())), _) => web.clone(), (_, Some(f)) => f.file, (Some(Err(e)), None) => { let _ = std::fs::remove_dir_all(&dir); return Err(e); } (None, None) => return Err("The new version is no longer there.".into()) } };
    let (app, i) = unpack(&file, &dir, KEY).map_err(|e| { let _ = std::fs::remove_dir_all(&dir); e })?; let _ = std::fs::remove_file(picked(user)); let _ = std::fs::remove_file(&web); if i.version <= mine() { let _ = std::fs::remove_dir_all(&dir); return Err(format!("That file is version {}. You already have {}.", text(i.version), text(mine()))); }
    let _ = std::fs::remove_file(dir.join("result.json")); let mut c = Command::new(if cfg!(windows) { app.join(EXE) } else { app.join("Contents/MacOS/hive-lab") });
    #[cfg(unix)] let (shell, c) = { use std::os::unix::process::CommandExt; (std::os::unix::process::parent_id(), c.process_group(0)) }; #[cfg(not(unix))] let (shell, c) = (0u32, hidden(&mut c));
    c.arg("finish-update").arg(&target).arg(shell.to_string()).arg(PORT.load(Ordering::SeqCst).to_string()).current_dir(user).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("The update could not be started: {e}"))?;
    LEAVE.store(true, Ordering::SeqCst); Ok(json!({"version": text(i.version), "notes": i.notes}))
}
fn picked(user: &Path) -> PathBuf { user.join("update").join(if cfg!(windows) { "chosen.zip" } else { "chosen.dmg" }) }
pub fn choose(user: &Path, b: &[u8]) -> R<Value> { let f = picked(user); std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, b)).map_err(|e| format!("There is no room for the update: {e}"))?; Ok(json!({"size": b.len()})) }
/// Virus scanners and the closing app can hold files for a moment.
fn patiently(from: &Path, to: &Path) -> std::io::Result<()> { let mut n = 0; loop { match std::fs::rename(from, to) { Err(_) if n < 40 && from.exists() => { n += 1; std::thread::sleep(Duration::from_millis(250)); } r => return r } } }
fn remove(p: &Path) { let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }; }
fn copy(from: &Path, to: &Path) -> std::io::Result<()> { if from.is_dir() { std::fs::create_dir(to)?; for e in std::fs::read_dir(from)? { let e = e?; copy(&e.path(), &to.join(e.file_name()))?; } Ok(()) } else { std::fs::copy(from, to).map(|_| ()) } }
/// Puts new files in place of old ones, everything or nothing: after any error the old ones are back.
fn swap(pairs: &[(PathBuf, PathBuf)]) -> std::io::Result<()> {
    let by = |p: &Path, e: &str| p.with_file_name(format!(".{}.{e}", p.file_name().unwrap().to_string_lossy())); let (mut moved, mut placed) = (vec![], vec![]);
    let r = (|| { for (a, b) in pairs { remove(&by(b, "new")); remove(&by(b, "old")); copy(a, &by(b, "new"))?; } for (_, b) in pairs { if b.exists() { patiently(b, &by(b, "old"))?; moved.push(b); } patiently(&by(b, "new"), b)?; placed.push(b); } Ok(()) })();
    if r.is_err() { for b in placed { let _ = patiently(b, &by(b, "new")); } for b in moved { let _ = patiently(&by(b, "old"), b); } }
    for (_, b) in pairs { remove(&by(b, "new")); if r.is_ok() { remove(&by(b, "old")); } } r
}
fn alive(shell: &str, port: u16) -> bool { (port > 0 && std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300)).is_ok()) || (cfg!(unix) && shell != "0" && run(Command::new("/bin/kill").args(["-0", shell]), "").is_ok()) }
/// Runs inside the new version, from the folder it was unpacked to: wait for the old one to quit, swap, start the app again.
pub fn finish(a: &[String], user: &Path) -> R<()> {
    let (Some(target), Some(shell), Some(port)) = (a.first().map(PathBuf::from), a.get(1), a.get(2).and_then(|p| p.parse().ok())) else { return Err("finish-update <app> <process> <port>".into()) };
    let from = installed().ok_or("not the finished app")?; let mut n = 0; while alive(shell, port) { n += 1; if n > 150 { break; } std::thread::sleep(Duration::from_millis(200)); }
    let error = if n > 150 { Some("The old version did not close. Quit it and try again.".to_string()) } else {
        let pairs: Vec<_> = if cfg!(windows) { PARTS.iter().map(|p| (from.join(p), target.join(p))).filter(|p| p.0.exists()).collect() } else { vec![(from.clone(), target.clone())] };
        swap(&pairs).err().map(|e| if e.kind() == std::io::ErrorKind::PermissionDenied { "The system did not let the app replace itself. Install the new version by hand this time: open the download and drag it into Applications.".to_string() } else { format!("The new version could not be put in place: {e}") })
    };
    let d = user.join("update"); let _ = std::fs::create_dir_all(&d).and_then(|_| std::fs::write(d.join("result.json"), json!({"version": env!("CARGO_PKG_VERSION"), "error": error}).to_string())); if n > 150 { return Ok(()); }
    let r = if cfg!(windows) { hidden(&mut Command::new(target.join(EXE))).current_dir(&target).spawn().map(|_| ()) } else { let mut c = Command::new("/usr/bin/open"); for k in ["HIVE_LAB_USER", "HIVE_LAB_UPDATES", "HIVE_LAB_RELEASES"] { if let Ok(v) = std::env::var(k) { c.arg("--env").arg(format!("{k}={v}")); } } c.arg(&target).status().map(|_| ()) }; r.map_err(|e| e.to_string())
}
/// What the last update did, told once. Also clears its files away.
pub fn result(user: &Path) -> Value { let d = user.join("update"); let v = std::fs::read(d.join("result.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()); if v.is_some() { let _ = std::fs::remove_file(d.join("result.json")); std::thread::spawn(move || for _ in 0..20 { if std::fs::remove_dir_all(&d).is_ok() || !d.exists() { break; } std::thread::sleep(Duration::from_millis(500)); }); } v.unwrap_or(Value::Null) }
/// For making releases, not part of the finished app: `update-key` and `sign-update <app folder> <mac|windows> <version> <what's new file> <output>`.
#[cfg(not(feature = "packaged"))] pub fn sign(a: &[String]) -> R<()> {
    let e = |e: std::io::Error| e.to_string(); let f = PathBuf::from(std::env::var("HIVE_LAB_SIGN_KEY").unwrap_or_else(|_| format!("{}/.config/bss-hive-lab/update.key", std::env::var("HOME").unwrap_or_default())));
    #[cfg(unix)] if a.is_empty() && !f.exists() { use std::{io::{Read, Write}, os::unix::fs::OpenOptionsExt}; let mut s = [0u8; 32]; std::fs::File::open("/dev/urandom").and_then(|mut r| r.read_exact(&mut s)).map_err(e)?; std::fs::create_dir_all(f.parent().unwrap()).map_err(e)?; std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&f).and_then(|mut o| o.write_all(hex(&s).as_bytes())).map_err(e)?; }
    let s = unhex(std::fs::read_to_string(&f).map_err(|x| format!("{}: {x}", f.display()))?.trim()).and_then(|v| <[u8; 32]>::try_from(v).ok()).ok_or("the signing key is damaged")?; let k = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new(s)); let public = hex(&*k.pk); if a.is_empty() { println!("{public}"); return Ok(()); }
    let [app, system, version, notes, out] = a else { return Err("sign-update <app folder> <mac|windows> <version> <what's new file> <output>".into()) }; if public != KEY { return Err("this key does not fit the one inside the app".into()); } number(version).ok_or("bad version")?;
    let d = json!({"app": "bss-hive-lab", "system": system, "version": version, "notes": std::fs::read_to_string(notes).map_err(e)?.trim(), "files": prints(Path::new(app))?}).to_string(); let v = json!({"signature": hex(&*k.sk.sign(d.as_bytes(), None)), "data": d}).to_string(); signed(v.as_bytes(), KEY, system)?; std::fs::write(out, v).map_err(e)
}
#[cfg(test)] mod tests { use super::*; use std::fs;
    fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("hive-lab-update-{}-{n}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    fn put(d: &Path, n: &str, t: &str) { let p = d.join(n); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, t).unwrap(); }
    #[test] fn file_names_are_understood() { assert_eq!(named("BSS-Hive-Lab-1.10.2-Mac.dmg", "mac"), Some((1, 10, 2))); assert_eq!(named("BSS-Hive-Lab-1.2.0-Mac (1).dmg", "mac"), Some((1, 2, 0))); assert_eq!(named("BSS-Hive-Lab-1.2.0-Windows.zip", "windows"), Some((1, 2, 0))); for bad in ["BSS-Hive-Lab-1.2.0-Windows.zip", "BSS-Hive-Lab-1.2-Mac.dmg", "BSS-Hive-Lab-1.2.x-Mac.dmg", "BSS-Hive-Lab-1.2.0-Mac.dmg.crdownload", "BSS-Hive-Lab-1.2.0-Macaroni.dmg", "other.dmg", ""] { assert_eq!(named(bad, "mac"), None, "{bad}"); } }
    #[test] fn the_download_page_names_its_newest_version() { assert_eq!(tagged("https://github.com/x/y/releases/tag/v1.10.2"), Some((1, 10, 2))); for bad in ["", "https://github.com/x/y/releases", "https://github.com/x/y/releases/tag/v1.10", "https://github.com/x/y/releases/tag/v1.2.3/../x", "https://github.com/x/y/releases/tag/old-1.6.0"] { assert_eq!(tagged(bad), None, "{bad}"); } }
    #[test] fn a_page_that_is_not_there_is_no_disaster() { assert_eq!(curl("http://127.0.0.1:9/latest", "5", &[]), None); assert_eq!(curl("file:///etc/hosts", "5", &[]), None); }
    #[test] fn the_newest_download_wins() { let (a, b) = (dir("s1"), dir("s2")); put(&a, "BSS-Hive-Lab-1.9.0-Mac.dmg", ""); put(&b, "BSS-Hive-Lab-1.10.0-Mac.dmg", ""); put(&b, "BSS-Hive-Lab-9.0.0-Windows.zip", ""); fs::create_dir(b.join("BSS-Hive-Lab-8.0.0-Mac.dmg")).unwrap(); let (f, x) = search(&[a.clone(), b.clone(), a.join("missing")], "mac"); assert_eq!(f.unwrap().version, (1, 10, 0)); assert!(x.is_empty()); for d in [a, b] { fs::remove_dir_all(d).unwrap(); } }
    #[test] fn only_signed_and_unchanged_files_are_accepted() {
        let k = ed25519_compact::KeyPair::from_seed(ed25519_compact::Seed::new([7; 32])); let key = hex(&*k.pk); let a = dir("sig"); put(&a, "x/one", "1"); put(&a, "two", "2"); let d = json!({"app": "bss-hive-lab", "system": SYSTEM, "version": "3.0.1", "notes": "n", "files": prints(&a).unwrap()}).to_string();
        let pack = |d: &str| json!({"data": d, "signature": hex(&*k.sk.sign(d.as_bytes(), None))}).to_string(); let good = pack(&d); let i = signed(good.as_bytes(), &key, SYSTEM).unwrap(); assert_eq!(i.version, (3, 0, 1)); same(&a, &i).unwrap();
        assert!(signed(good.as_bytes(), KEY, SYSTEM).unwrap_err().contains("not made by")); assert!(signed(good.replace("3.0.1", "3.0.2").as_bytes(), &key, SYSTEM).is_err()); assert!(signed(good.as_bytes(), &key, "other").is_err()); assert!(signed(pack(&d.replace("bss-hive-lab", "eye")).as_bytes(), &key, SYSTEM).is_err()); for bad in ["", "{}", "{\"data\":\"x\",\"signature\":\"zz\"}", "{\"data\":\"x\",\"signature\":\"é\"}"] { assert!(signed(bad.as_bytes(), &key, SYSTEM).is_err()); }
        put(&a, "extra", "3"); assert!(same(&a, &i).is_err()); fs::remove_file(a.join("extra")).unwrap(); same(&a, &i).unwrap(); put(&a, "two", "changed"); assert!(same(&a, &i).is_err()); fs::remove_file(a.join("two")).unwrap(); assert!(same(&a, &i).is_err()); #[cfg(unix)] { std::os::unix::fs::symlink("/etc/hosts", a.join("two")).unwrap(); assert!(same(&a, &i).is_err()); } fs::remove_dir_all(a).unwrap();
    }
    #[test] fn a_swap_is_complete_or_undone() {
        let d = dir("swap"); let (n, o) = (d.join("n"), d.join("o")); for (r, t) in [(&n, "new"), (&o, "old")] { put(r, "app", t); put(r, "data/deep/x", t); } put(&o, "data/gone", "old"); put(&o, "mine.txt", "keep"); put(&n, "added", "new"); let p = |v: &[&str]| v.iter().map(|x| (n.join(x), o.join(x))).collect::<Vec<_>>(); let t = |x: &str| fs::read_to_string(o.join(x)).unwrap_or_default();
        assert!(swap(&p(&["app", "data", "missing"])).is_err()); assert_eq!((t("app"), t("data/deep/x"), t("data/gone")), ("old".into(), "old".into(), "old".into()));
        swap(&p(&["app", "data", "added"])).unwrap(); assert_eq!((t("app"), t("data/deep/x"), t("data/gone"), t("mine.txt"), t("added")), ("new".into(), "new".into(), "".into(), "keep".into(), "new".into())); assert_eq!(fs::read_dir(&o).unwrap().count(), 4, "nothing is left behind"); fs::remove_dir_all(d).unwrap();
    }
    #[test] fn the_source_version_does_not_replace_itself() { let d = dir("src"); assert!(install(&d, false).is_err()); assert!(look()["problem"].is_string()); assert_eq!(result(&d), Value::Null); put(&d, "update/result.json", "{\"version\":\"9.9.9\",\"error\":null}"); assert_eq!(result(&d)["version"], "9.9.9"); assert_eq!(result(&d), Value::Null); let _ = fs::remove_dir_all(d); }
}
