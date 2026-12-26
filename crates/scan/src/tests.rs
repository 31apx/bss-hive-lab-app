use super::*;
/// The networks and two hives drawn by tools/scan (python make.py sample 3 and 6): a full one and one with 26 slots. The pictures show the game's bee faces, so they are not in the public code, and their tests are skipped there.
fn scanner() -> Scanner { let d = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/scan/"); let r = |f: &str| std::fs::read(format!("{d}{f}")).unwrap(); Scanner::load(&r("slots.bin"), &r("grid.bin"), serde_json::from_slice(&r("bees.json")).unwrap()).unwrap() }
fn picture(n: &str) -> Option<(Image, Value)> { let d = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/"); let Ok(b) = std::fs::read(format!("{d}{n}.ppm")) else { eprintln!("skipped: no picture {n}.ppm"); return None; }; let (w, h) = (420, 620); Some((Image::new(w, h, b[b.len() - w * h * 3..].to_vec()).unwrap(), serde_json::from_slice(&std::fs::read(format!("{d}{n}.json")).unwrap()).unwrap())) }
/// How many slots have the right bee, the right gifted mark and the right level, out of how many bees.
fn score(hive: &Value, truth: &Value) -> [usize; 4] { let mut s = [0; 4]; for t in truth["slots"].as_array().unwrap() { let x = hive["slots"].as_array().unwrap().iter().find(|x| x["slot"] == t[0]).unwrap(); assert_eq!(x["there"], true, "slot {} was not found", t[0]); if t[1].is_null() { assert!(x["bee"].is_null(), "{} is empty", t[0]); continue; } s[3] += 1; for (k, f) in ["bee", "gifted", "level"].iter().enumerate() { s[k] += (x[*f] == t[k + 1]) as usize; } } s }
// The mapping is slightly damped on purpose, so a few bad points cannot bend it.
#[test] fn four_points_fix_a_mapping() {
    let to = [[10.0, 20.0], [210.0, 35.0], [0.0, 400.0], [190.0, 380.0]]; let from = [center(0, 0), center(4, 0), center(0, 9), center(4, 9)]; let m = homography(&[(from[0], to[0]), (from[1], to[1]), (from[2], to[2]), (from[3], to[3])]).unwrap();
    for k in 0..4 { let p = apply(&m, from[k]); assert!((p[0] - to[k][0]).abs() < 0.05 && (p[1] - to[k][1]).abs() < 0.05); }
    assert!(homography(&[(from[0], to[0]), (from[1], to[0]), (from[2], to[0]), (from[3], to[0])]).is_none());
}
#[test] fn a_full_hive_is_read() { let Some((p, t)) = picture("full") else { return; }; let v = scanner().scan(p, None); let h = &v["hives"][0]; let s = score(h, &t); assert_eq!((h["top"].as_u64(), s[3]), (Some(0), 49)); assert!(s[0] >= 46 && s[1] >= 45 && s[2] >= 46, "{s:?}"); }
#[test] fn a_hive_with_missing_rows_sits_at_the_bottom() { let Some((p, t)) = picture("part") else { return; }; let v = scanner().scan(p, None); let h = &v["hives"][0]; let s = score(h, &t); assert!(s[0] + 2 >= s[3] && s[1] + 3 >= s[3] && s[2] + 2 >= s[3], "{s:?}"); let n = h["slots"].as_array().unwrap().iter().filter(|x| x["there"] == true).count(); assert_eq!(n, t["slots"].as_array().unwrap().len()); }
#[test] fn given_corners_are_used_as_they_are() { let Some((p, t)) = picture("full") else { return; }; let c: Vec<P> = serde_json::from_value(t["corners"].clone()).unwrap(); let v = scanner().scan(p, Some(([c[0], c[1], c[2], c[3]], 0))); let h = &v["hives"][0]; let s = score(h, &t); assert!(s[0] >= 46 && s[1] >= 45 && s[2] >= 46, "{s:?}"); for k in 0..4 { for a in 0..2 { assert!((h["corners"][k][a].as_f64().unwrap() - c[k][a]).abs() < 1.0); } } }
#[test] fn nonsense_gives_no_hive_and_no_crash() {
    let e = scanner(); let flat = || Image::new(300, 200, vec![90; 300 * 200 * 3]).unwrap(); assert_eq!(e.scan(flat(), None)["hives"].as_array().unwrap().len(), 0);
    e.scan(flat(), Some(([[5.0, 5.0]; 4], 0))); e.scan(flat(), Some(([[-900.0, 5.0], [900.0, 5.0], [-900.0, 9000.0], [900.0, 9000.0]], 8)));
    assert!(Image::new(300, 200, vec![0; 10]).is_err() && Image::new(10, 10, vec![0; 300]).is_err() && Image::new(9000, 50, vec![]).is_err()); assert!(Scanner::load(b"BSSSLOT1", b"BSSGRID1", vec!["a".into(); 46]).is_err() && Scanner::load(b"nope", b"nope", vec!["a".into(); 46]).is_err());
}
