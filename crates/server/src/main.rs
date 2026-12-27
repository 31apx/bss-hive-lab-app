//! BSS Hive Lab: local app server and command line. Listens on 127.0.0.1 only and never talks to Roblox.
#![cfg_attr(all(windows, feature = "packaged"), windows_subsystem = "windows")]
mod api;
mod experiment;
#[cfg(any(windows, test))] mod game;
mod reader;
mod update;
use std::path::PathBuf;
/// The folder with data/ and ui/dist/: next to the program in a packaged app, the source folder otherwise.
pub fn root() -> PathBuf {
    if let Ok(r) = std::env::var("HIVE_LAB_ROOT") { return r.into(); }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok()).and_then(|e| e.parent().map(|p| p.to_path_buf())) { for c in [d.clone(), d.join("../Resources"), d.join("resources")] { if c.join("data/bees.json").exists() { return c; } } }
    #[cfg(not(feature = "packaged"))] { let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."); return p.canonicalize().unwrap_or(p); }
    #[cfg(feature = "packaged")] PathBuf::from(".")
}
/// Where this person's hives, account and results are kept.
pub fn user_dir() -> PathBuf {
    if let Ok(u) = std::env::var("HIVE_LAB_USER") { return u.into(); } if !cfg!(feature = "packaged") { return root().join("userdata"); }
    let v = |k: &str| std::env::var(k).ok().map(PathBuf::from); if cfg!(windows) { v("APPDATA").unwrap_or_else(root).join("BSS Hive Lab") } else if cfg!(target_os = "macos") { v("HOME").unwrap_or_else(root).join("Library/Application Support/BSS Hive Lab") } else { v("HOME").unwrap_or_else(root).join(".local/share/bss-hive-lab") }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let opt = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned(); let has = |k: &str| a.iter().any(|x| x == k);
    let r = match a.first().map(|s| s.as_str()).unwrap_or(if cfg!(feature = "packaged") { "window" } else { "serve" }) {
        "serve" => api::serve(opt("--port").and_then(|p| p.parse().ok()).unwrap_or(4747), if has("--parent") { api::Life::Parent } else if has("--open") { api::Life::Open } else { api::Life::Forever }),
        "window" => api::serve(opt("--port").and_then(|p| p.parse().ok()).unwrap_or(4747), api::Life::Window),
        "experiment" => experiment::run(&a[1..]), "bench" => experiment::bench(opt("--threads").and_then(|p| p.parse().ok())),
        "finish-update" => update::finish(&a[1..], &user_dir()),
        #[cfg(not(feature = "packaged"))] "update-key" | "sign-update" => update::sign(&a[1..]),
        _ => { println!("hive-lab serve [--port 4747] [--open]\nhive-lab window\nhive-lab experiment <calibrate|rosters|search|compare|ablate|sensitivity|plan> [options]\nhive-lab bench [--threads N]"); Ok(()) }
    };
    if let Err(e) = r { eprintln!("Error: {e}"); std::process::exit(1); }
}
