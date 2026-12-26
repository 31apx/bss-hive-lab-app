//! Reads a hive from a picture: finds the slots, then names the bee, gifted lining and level in each.
//! Works only on the pixels it is given. Nothing leaves this computer and nothing talks to Roblox.
//! Hive units: 1.0 is one column step, rows are Q apart, columns B and D sit half a row higher.
pub mod net;
use net::{Grid, Map, Slots};
use serde_json::{json, Value};
pub const Q: f64 = 0.933;
const W: usize = 72; const H: usize = 60; const EMPTY: usize = 46; const NONE: usize = 47;
pub type P = [f64; 2]; pub type M3 = [[f64; 3]; 3];
pub struct Image { pub w: usize, pub h: usize, pub rgb: Vec<u8> }
pub struct Scanner { slots: Slots, grid: Grid, bees: Vec<String> }
/// Where a slot sits in hive units. Column 0-4 is A-E, row 0-9 is 1-10.
pub fn center(c: usize, r: usize) -> P { [c as f64, r as f64 * Q + if c % 2 == 0 { Q / 2.0 } else { 0.0 }] }
pub fn apply(m: &M3, p: P) -> P { let f = |r: usize| m[r][0] * p[0] + m[r][1] * p[1] + m[r][2]; let z = f(2); [f(0) / z, f(1) / z] }
fn mul(a: &M3, b: &M3) -> M3 { let mut o = [[0.0; 3]; 3]; for i in 0..3 { for j in 0..3 { o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum(); } } o }
/// Best flat-to-picture mapping through point pairs (least squares), or none if they do not fix one.
pub fn homography(q: &[(P, P)]) -> Option<M3> {
    if q.len() < 4 { return None; } let n = q.len() as f64; let norm = |k: usize| { let g = |p: &(P, P)| if k == 0 { p.0 } else { p.1 }; let (mx, my) = (q.iter().map(|p| g(p)[0]).sum::<f64>() / n, q.iter().map(|p| g(p)[1]).sum::<f64>() / n); let s = q.iter().map(|p| (g(p)[0] - mx).hypot(g(p)[1] - my)).sum::<f64>() / n; (mx, my, if s > 1e-9 { 1.0 / s } else { 0.0 }) }; let (a, b) = (norm(0), norm(1)); if a.2 == 0.0 || b.2 == 0.0 { return None; }
    let mut m = [[0f64; 9]; 8]; for (p, t) in q { let (x, y, u, v) = ((p[0] - a.0) * a.2, (p[1] - a.1) * a.2, (t[0] - b.0) * b.2, (t[1] - b.1) * b.2); for r in [[x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u], [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v]] { for i in 0..8 { for j in 0..9 { m[i][j] += r[i] * r[j]; } } } } for (i, r) in m.iter_mut().enumerate() { r[i] += if i > 5 { 1e-5 * n } else { 1e-9 * n }; }
    for i in 0..8 { let p = (i..8).max_by(|&x, &y| m[x][i].abs().total_cmp(&m[y][i].abs()))?; m.swap(i, p); if m[i][i].abs() < 1e-12 { return None; } for r in 0..8 { if r != i { let f = m[r][i] / m[i][i]; for c in i..9 { m[r][c] -= f * m[i][c]; } } } }
    let h: Vec<f64> = (0..8).map(|i| m[i][8] / m[i][i]).collect(); let inner = [[h[0], h[1], h[2]], [h[3], h[4], h[5]], [h[6], h[7], 1.0]]; let o = mul(&mul(&[[1.0 / b.2, 0.0, b.0], [0.0, 1.0 / b.2, b.1], [0.0, 0.0, 1.0]], &inner), &[[a.2, 0.0, -a.0 * a.2], [0.0, a.2, -a.1 * a.2], [0.0, 0.0, 1.0]]); if o.iter().flatten().all(|v| v.is_finite()) { Some(o) } else { None }
}
impl Image {
    pub fn new(w: usize, h: usize, rgb: Vec<u8>) -> Result<Image, String> { if w < 40 || h < 40 { return Err("this picture is too small".into()); } if w > 6000 || h > 6000 || rgb.len() != w * h * 3 { return Err("the picture data does not match its size".into()); } Ok(Image { w, h, rgb }) }
    fn halve(&self) -> Image { let (w, h) = (self.w / 2, self.h / 2); let mut o = Vec::with_capacity(w * h * 3); for y in 0..h { for x in 0..w { for c in 0..3 { let g = |a: usize, b: usize| self.rgb[((y * 2 + b) * self.w + x * 2 + a) * 3 + c] as u32; o.push(((g(0, 0) + g(1, 0) + g(0, 1) + g(1, 1) + 2) / 4) as u8); } } } Image { w, h, rgb: o } }
    fn at(&self, x: f64, y: f64) -> [f32; 3] { let (x, y) = (x.clamp(0.0, self.w as f64 - 1.001), y.clamp(0.0, self.h as f64 - 1.001)); let (a, b) = (x as usize, y as usize); let (fx, fy) = ((x - a as f64) as f32, (y - b as f64) as f32); let i = (b * self.w + a) * 3; let j = i + self.w * 3; std::array::from_fn(|c| { let g = |k: usize| self.rgb[k + c] as f32; (g(i) * (1.0 - fx) + g(i + 3) * fx) * (1.0 - fy) + (g(j) * (1.0 - fx) + g(j + 3) * fx) * fy }) }
    /// The picture at another size, each new pixel the average of what it covers, padded to sides the network accepts.
    fn sized(&self, k: f64) -> Map {
        let (w, h) = (((self.w as f64 * k).round() as usize).max(16), ((self.h as f64 * k).round() as usize).max(16)); let mut m = Map::new(3, h.div_ceil(16) * 16, w.div_ceil(16) * 16); let (fx, fy) = (self.w as f64 / w as f64, self.h as f64 / h as f64); let n = (fx.ceil() as usize).max(1); let (mh, mw) = (m.h, m.w);
        for y in 0..h { for x in 0..w { let mut s = [0f32; 3]; for a in 0..n { for b in 0..n { let p = self.at((x as f64 + (a as f64 + 0.5) / n as f64) * fx - 0.5, (y as f64 + (b as f64 + 0.5) / n as f64) * fy - 0.5); for c in 0..3 { s[c] += p[c]; } } } for c in 0..3 { m.v[(c * mh + y) * mw + x] = s[c] / (n * n) as f32 / 127.5 - 1.0; } } } m
    }
}
#[derive(Clone, Copy)] struct Peak { p: P, u: P, v: P, s: f64 }
struct Found { h: M3, score: f64, size: f64 }
fn soft(v: &[f32]) -> Vec<f32> { let m = v.iter().cloned().fold(f32::MIN, f32::max); let e: Vec<f32> = v.iter().map(|x| (x - m).exp()).collect(); let s: f32 = e.iter().sum(); e.into_iter().map(|x| x / s).collect() }
fn best(v: &[f32]) -> usize { v.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|x| x.0).unwrap_or(0) }
impl Scanner {
    pub fn load(slots: &[u8], grid: &[u8], bees: Vec<String>) -> Result<Scanner, String> { if bees.len() != EMPTY { return Err(format!("the scanner needs {EMPTY} bee names but got {}", bees.len())); } Ok(Scanner { slots: Slots::load(slots)?, grid: Grid::load(grid)?, bees }) }
    /// Slot centers the grid network sees at one picture size, in picture pixels.
    fn peaks(&self, img: &Image, k: f64) -> Vec<Peak> {
        let m = self.grid.run(img.sized(k)); let n = m.w * m.h; let p: Vec<f32> = m.v[..n].iter().map(|x| 1.0 / (1.0 + (-x).exp())).collect(); let mut o = vec![]; let g = |c: usize, i: usize| m.v[c * n + i] as f64 * 32.0 / k;
        for y in 1..m.h - 1 { for x in 1..m.w - 1 { let i = y * m.w + x; let s = p[i]; if s < 0.3 { continue; } let (mut a, mut b, mut t) = (0f64, 0f64, 0f64); let mut top = true; for dy in 0..3 { for dx in 0..3 { let j = (y + dy - 1) * m.w + x + dx - 1; if p[j] > s || (p[j] == s && j < i) { top = false; } let q = p[j] as f64; a += q * dx as f64; b += q * dy as f64; t += q; } } if !top { continue; }
            let f = |v: f64, d: f64| ((v + d - 1.0 + 0.5) * 4.0) / k - 0.5; o.push(Peak { p: [f(x as f64, a / t), f(y as f64, b / t)], u: [g(1, i), g(2, i)], v: [g(3, i), g(4, i)], s: s as f64 }); } } o
    }
    /// Walks from slot to slot to build whole hives out of the centers.
    fn hives(&self, pk: &[Peak]) -> Vec<Found> {
        let mut used = vec![false; pk.len()]; let mut ord: Vec<usize> = (0..pk.len()).collect(); ord.sort_by(|&a, &b| pk[b].s.total_cmp(&pk[a].s)); let mut out = vec![];
        for &s in &ord { if used[s] { continue; } used[s] = true; let mut g: Vec<(usize, i32, i32)> = vec![(s, 0, 0)]; let mut i = 0; let mut seen = std::collections::HashSet::from([(0, 0)]);
            while i < g.len() { let (a, c, h) = g[i]; i += 1; let q = pk[a]; for (dc, dh) in [(0, 2), (0, -2), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let k = (c + dc, h + dh); if seen.contains(&k) { continue; } let t = [q.p[0] + q.u[0] * dc as f64 + q.v[0] * dh as f64 / 2.0, q.p[1] + q.u[1] * dc as f64 + q.v[1] * dh as f64 / 2.0]; let near = q.v[0].hypot(q.v[1]).min(q.u[0].hypot(q.u[1])) * 0.3; if let Some(b) = (0..pk.len()).filter(|&b| !used[b]).map(|b| (b, (pk[b].p[0] - t[0]).hypot(pk[b].p[1] - t[1]))).filter(|x| x.1 < near).min_by(|x, y| x.1.total_cmp(&y.1)) { used[b.0] = true; seen.insert(k); g.push((b.0, k.0, k.1)); } } }
            if g.len() >= 8 { if let Some(f) = place(pk, &g) { out.push(f); } } }
        out
    }
    fn crop(&self, py: &[Image], h: &M3, at: P, j: [f64; 4]) -> Map {
        let (sx, sy) = (1.5 / W as f64 * j[2], 1.25 / H as f64 * j[2] * j[3]); let m = mul(h, &[[sx, 0.0, at[0] + j[0] - sx * W as f64 / 2.0], [0.0, sy, at[1] + j[1] - sy * H as f64 / 2.0], [0.0, 0.0, 1.0]]); let o = apply(&m, [36.0, 30.0]); let d = |x: f64, y: f64| { let p = apply(&m, [x, y]); (p[0] - o[0]).hypot(p[1] - o[1]) }; let mut step = d(37.0, 30.0).max(d(36.0, 31.0)); let mut lv = 0; while step > 1.5 && lv + 1 < py.len() { step /= 2.0; lv += 1; }
        let f = (1usize << lv) as f64; let img = &py[lv]; let mut t = Map::new(3, H, W); for y in 0..H { for x in 0..W { let p = apply(&m, [x as f64, y as f64]); let c = img.at((p[0] + 0.5) / f - 0.5, (p[1] + 0.5) / f - 0.5); for k in 0..3 { t.v[(k * H + y) * W + x] = c[k] / 127.5 - 1.0; } } } t
    }
    /// Epic bees sit on yellow. In bright light that turns as yellow as the gifted rim, and then nobody can see whether there is a rim.
    fn blinded(&self, py: &[Image], h: &M3, at: P) -> bool {
        let t = self.crop(py, h, at, [0.0, 0.0, 1.0, 1.0]); let (mut n, mut hit) = ([0f64; 2], [0f64; 2]);
        for y in 0..H { for x in 0..W { let (a, b) = (((x as f64 - 36.0) * 1.5 / W as f64).abs(), ((y as f64 - 30.0) * 1.25 / H as f64).abs()); let d = (2.0 * b / Q).max(1.5 * a + b / Q); let k = if d < 0.45 { 0 } else if (0.55..0.78).contains(&d) { 1 } else { continue }; let c = |i: usize| (t.v[(i * H + y) * W + x] + 1.0) * 127.5; n[k] += 1.0; if c(0) > 243.0 && c(1) > 243.0 && c(2) < 130.0 { hit[k] += 1.0; } } }
        hit[0] > 0.4 * n[0] && hit[1] > 0.5 * n[1]
    }
    /// Reads all 50 places of one hive. Each is looked at several times with small shifts and the answers are averaged.
    fn read(&self, py: &[Image], h: &M3) -> Vec<(Vec<f32>, f32, Vec<f32>)> {
        const LOOK: [[f64; 4]; 5] = [[0.0, 0.0, 1.0, 1.0], [0.03, 0.02, 1.03, 1.0], [-0.03, 0.02, 0.97, 1.02], [0.02, -0.04, 1.0, 0.98], [-0.02, -0.02, 1.05, 1.0]]; let mut out: Vec<(Vec<f32>, f32, Vec<f32>)> = vec![(vec![], 0.0, vec![]); 50]; let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 6);
        std::thread::scope(|s| { for (t, part) in out.chunks_mut(50usize.div_ceil(n)).enumerate() { let first = t * 50usize.div_ceil(n); s.spawn(move || for (i, o) in part.iter_mut().enumerate() { let k = first + i; let (mut a, mut b, mut c) = (vec![0f32; 48], 0f32, vec![0f32; 26]); for j in LOOK { let r = self.slots.run(self.crop(py, h, center(k % 5, k / 5), j)); for (x, y) in a.iter_mut().zip(soft(&r[..48])) { *x += y / 5.0; } b += 1.0 / (1.0 + (-r[48]).exp()) / 5.0; for (x, y) in c.iter_mut().zip(soft(&r[49..])) { *x += y / 5.0; } } *o = (a, b, c); }); } }); out
    }
    /// Reads a picture. With `corners` it skips the search and reads exactly there: the middles, in pixels, of the first
    /// and last slot in a row near the top and in row 10. Rows count from 0, so a full hive has 0 and one with 25 slots has 5.
    pub fn scan(&self, img: Image, corners: Option<([P; 4], usize)>) -> Value {
        let t = std::time::Instant::now(); let (w, h) = (img.w, img.h); let found: Vec<Found> = match corners {
            Some((c, top)) => homography(&[(center(0, top.min(8)), c[0]), (center(4, top.min(8)), c[1]), (center(0, 9), c[2]), (center(4, 9), c[3])]).map(|h| Found { h, score: 1.0, size: 1.0 }).into_iter().collect(),
            None => { let long = w.max(h) as f64; let top = (1408.0 / long).min(if long < 800.0 { 1.6 } else { 1.0 }); let ks: Vec<f64> = [1.0, 0.63, 0.4, 0.25, 0.16].iter().map(|x| top * x).filter(|k| k * long > 90.0).collect(); let mut f: Vec<Found> = std::thread::scope(|s| { let img = &img; let hs: Vec<_> = ks.iter().map(|&k| s.spawn(move || self.hives(&self.peaks(img, k)))).collect(); hs.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect() }); f.sort_by(|a, b| (b.score * b.size.sqrt()).total_cmp(&(a.score * a.size.sqrt()))); let mut keep: Vec<Found> = vec![]; for x in f { let m = apply(&x.h, [2.0, 5.0]); if keep.len() < 4 && keep.iter().all(|k| { let c = apply(&k.h, [2.0, 5.0]); (c[0] - m[0]).hypot(c[1] - m[1]) > 1.5 * k.size.max(x.size) }) { keep.push(x); } } keep }
        };
        let mut py = vec![img]; while py.last().unwrap().w.min(py.last().unwrap().h) > 60 { let n = py.last().unwrap().halve(); py.push(n); }
        let hives: Vec<Value> = found.iter().map(|f| { let mut v = self.view(&f.h, self.read(&py, &f.h), w, h); for i in 0..50 { let s = &mut v["slots"][i]; if !s["bee"].is_null() && self.blinded(&py, &f.h, center(i % 5, i / 5)) { s["sure"]["gifted"] = json!(0.5); } } v }).filter(|v| corners.is_some() || v["bees"].as_u64() >= Some(5)).collect(); json!({ "w": w, "h": h, "ms": t.elapsed().as_millis() as u64, "hives": hives })
    }
    fn view(&self, m: &M3, r: Vec<(Vec<f32>, f32, Vec<f32>)>, w: usize, h: usize) -> Value {
        // levels in one hive are usually close, so clear ones help with unclear ones. The odd one out still wins when it is readable
        let kind = |a: &[f32]| best(a); let mut near = vec![0.4f32; 26]; for (a, _, c) in &r { let l = best(c); if kind(a) < EMPTY && c[l] > 0.8 && l > 0 { for d in 0..3 { for x in [l.saturating_sub(d), l + d] { if (1..26).contains(&x) { near[x] += [1.0, 0.5, 0.2][d]; } } } } }
        let mut bees = 0; let mut sure = 0.0; let mut slots = vec![]; for (i, (a, g, c)) in r.iter().enumerate() { let (cx, cy) = (i % 5, i / 5); let id = format!("{}{}", ["A", "B", "C", "D", "E"][cx], cy + 1); let mut c: Vec<f32> = c.iter().zip(&near).map(|(p, n)| p * n).collect(); c[0] = 0.0; let s: f32 = c.iter().sum::<f32>().max(1e-9); let l = best(&c).max(1); let mut o: Vec<usize> = (0..48).collect(); o.sort_by(|x, y| a[*y].total_cmp(&a[*x])); let k = o[0]; let p = center(cx, cy); let mid = apply(m, p); let out = !(0.0..w as f64).contains(&mid[0]) || !(0.0..h as f64).contains(&mid[1]); let bee = if out || k >= EMPTY { None } else { Some(&self.bees[k]) }; if bee.is_some() { bees += 1; sure += a[k] as f64; }
            let hex: Vec<P> = [(-2.0 / 3.0, 0.0), (-1.0 / 3.0, -0.5), (1.0 / 3.0, -0.5), (2.0 / 3.0, 0.0), (1.0 / 3.0, 0.5), (-1.0 / 3.0, 0.5)].iter().map(|(x, y)| apply(m, [p[0] + x, p[1] + y * Q]).map(|v| (v * 10.0).round() / 10.0)).collect();
            slots.push(json!({ "slot": id, "bee": bee, "gifted": bee.is_some() && *g > 0.5, "level": if bee.is_some() { l } else { 1 }, "there": !out && k != NONE, "outside": out, "sure": { "bee": a[k], "gifted": g.max(1.0 - g), "level": c[l] / s }, "maybe": o[..4].iter().filter(|x| **x < EMPTY && a[**x] > 0.01).map(|x| json!([self.bees[*x], a[*x]])).collect::<Vec<_>>(), "at": mid, "hex": hex })); }
        // hives fill from the bottom up, so a place under a slot is a slot too, even when something covers it
        for i in 5..50 { if slots[i]["there"] == false && slots[i]["outside"] == false && (0..i / 5).any(|r| slots[r * 5 + i % 5]["there"] == true) { slots[i]["there"] = json!(true); slots[i]["sure"]["bee"] = json!(0.0); } }
        let on = |i: usize| slots[i]["there"] == true; let top = (0..9).find(|r| on(r * 5) && on(r * 5 + 4)).or_else(|| (0..9).find(|r| (0..5).any(|c| on(r * 5 + c)))).unwrap_or(0); // the highest row with both of its ends, so the corner dots sit on slots
        let corners: Vec<P> = [center(0, top), center(4, top), center(0, 9), center(4, 9)].iter().map(|p| apply(m, *p)).collect(); json!({ "bees": bees, "sure": if bees > 0 { sure / bees as f64 } else { 0.0 }, "corners": corners, "top": top, "slots": slots })
    }
}
/// Turns linked centers into an exact placement: which column is A, which row is 10, and the mapping to the picture.
fn place(pk: &[Peak], g: &[(usize, i32, i32)]) -> Option<Found> {
    let (lo, hi) = (g.iter().map(|x| x.1).min()?, g.iter().map(|x| x.1).max()?); let have = |c0: i32| g.iter().filter(|x| x.1 >= c0 && x.1 < c0 + 5).map(|x| pk[x.0].s).sum::<f64>(); let c0 = if hi - lo >= 4 { (lo..=hi - 4).max_by(|a, b| have(*a).total_cmp(&have(*b)))? } else { lo };
    let on: Vec<_> = g.iter().filter(|x| x.1 >= c0 && x.1 < c0 + 5).map(|x| (pk[x.0], (x.1 - c0) as usize, x.2)).collect(); let odd = on.iter().map(|x| (x.2 + x.1 as i32).rem_euclid(2)).next()?; // half-row numbers of columns A, C, E share one parity
    // bottom row: A, C and E end half a row lower than B and D, so score each possible bottom by how many centers it keeps
    let hs: Vec<i32> = on.iter().map(|x| x.2).collect(); let (a, b) = (*hs.iter().min()?, *hs.iter().max()?); let mut pick: Option<(f64, i32)> = None; for z in a..=b + 1 { if (z - odd).rem_euclid(2) != 0 { continue; } let mut s = 0.0; for x in &on { let r = x.2 - z + 19; if (0..=19).contains(&r) { s += x.0.s; } } if pick.map(|p| s >= p.0 - 1e-9).unwrap_or(true) && (z <= b || s > pick.map(|p| p.0).unwrap_or(0.0) + 0.2) { pick = Some((s, z)); } } let z = pick?.1;
    let mut q: Vec<(P, P)> = on.iter().filter(|x| (0..=19).contains(&(x.2 - z + 19))).map(|x| ([x.1 as f64, (x.2 - z + 19) as f64 * Q / 2.0], x.0.p)).collect(); let mut h = homography(&q)?; let size = |h: &M3| { let (a, b) = (apply(h, [1.0, 6.0]), apply(h, [3.0, 6.0])); (a[0] - b[0]).hypot(a[1] - b[1]) / 2.0 };
    for lim in [0.35, 0.2] { let s = size(&h) * lim; q.retain(|(a, b)| { let p = apply(&h, *a); (p[0] - b[0]).hypot(p[1] - b[1]) < s }); if q.len() < 8 { return None; } h = homography(&q)?; }
    let s = size(&h); if !(8.0..2000.0).contains(&s) { return None; } Some(Found { h, score: q.len() as f64, size: s })
}
#[cfg(test)] mod tests;
