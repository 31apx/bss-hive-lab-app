//! Fits uncertain numbers to your own macro logs. Draws many random settings inside their allowed ranges,
//! simulates your hive with each, and keeps the ones that look like your logs. The result is a set of plausible
//! worlds, not one answer: every later comparison is run across them.
use crate::{compile::{compile, Profile}, db::{Db, Params}, hive::Hive, mc, rng::Rng, sim::{self, SimOpts, SimResult}};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
/// What a set of logs says. Leave out what you did not measure.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Observed { #[serde(default)] pub label: String, #[serde(default)] pub use_for: String, #[serde(default)] pub hours: f64, pub honey_per_hour: Option<f64>, pub field_share: Option<f64>, pub convert_share: Option<f64>, pub bag_fill_max: Option<f64>, pub blessing: Option<f64>, pub bloat: Option<f64>, pub boost_uptime: Option<f64>, pub focus_uptime: Option<f64>, pub melody_uptime: Option<f64>, pub boost_uptime_min: Option<f64>, pub focus_uptime_min: Option<f64>, pub haste_uptime_min: Option<f64>, pub aura_uptime_min: Option<f64>, /** average stacks while the buff shows, in the field */ pub boost_stacks: Option<f64>, pub focus_stacks: Option<f64>, #[serde(default)] pub note: String }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct World { pub params: Params, pub weight: f64, pub loss: f64, pub honey: f64, pub convert_share: f64, pub bag_fill: f64, pub blessing: f64, pub bloat: f64, #[serde(default)] pub up: [f64; 3], #[serde(default)] pub stacks: [f64; 2] }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Shift { pub id: String, pub label: String, pub before: f64, pub after: f64, pub lo: f64, pub hi: f64, pub learned: f64 }
#[derive(Clone, Debug, Serialize, Deserialize, Default)] pub struct Calibration { pub worlds: Vec<World>, pub draws: usize, pub target: Observed, pub shifts: Vec<Shift>, pub holdout: Vec<Check>, pub fit: Vec<Check>, pub seconds: f64, pub note: String, /** the amulet and other bonus lines the account had when this was fitted; none in fits from before 1.3.1 */ #[serde(default)] pub bonuses: Option<Vec<crate::compile::ExtraMod>>, /** the version of the simulation it was fitted with */ #[serde(default)] pub rules: u32 }
/// Goes up when the simulation changes so much that an earlier fit should be made again. 2: settled runs, flower sizes and balloon rules of 1.7.0. 3: attack per level, normal and unique bomb conversion, and nectar attack of 1.8.0.
pub const RULES: u32 = 3;
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Check { pub label: String, pub observed: f64, pub low: f64, pub mid: f64, pub high: f64, pub inside: bool, pub note: String }
pub const FITTED: [(&str, f64, f64); 3] = [("scale.pollen", 0.5, 60.0), ("scale.capacity", 0.5, 4.0), ("scale.convert", 0.3, 20.0)];
/// Combines several sessions into one target, weighted by hours. Honey is averaged on a log scale.
pub fn combine(o: &[Observed]) -> Observed {
    let avg = |f: &dyn Fn(&Observed) -> Option<f64>, log: bool| { let (mut s, mut w) = (0.0, 0.0); for x in o { if let Some(v) = f(x) { let h = x.hours.max(0.5); s += h * if log { v.max(1.0).ln() } else { v }; w += h; } } if w > 0.0 { Some(if log { (s / w).exp() } else { s / w }) } else { None } };
    Observed { label: "combined".into(), hours: o.iter().map(|x| x.hours).sum(), honey_per_hour: avg(&|x| x.honey_per_hour, true), field_share: avg(&|x| x.field_share, false), convert_share: avg(&|x| x.convert_share, false), bag_fill_max: avg(&|x| x.bag_fill_max, false), blessing: avg(&|x| x.blessing, false), bloat: avg(&|x| x.bloat, false), boost_uptime: avg(&|x| x.boost_uptime, false), focus_uptime: avg(&|x| x.focus_uptime, false), melody_uptime: avg(&|x| x.melody_uptime, false), boost_uptime_min: avg(&|x| x.boost_uptime_min, false), focus_uptime_min: avg(&|x| x.focus_uptime_min, false), haste_uptime_min: avg(&|x| x.haste_uptime_min, false), aura_uptime_min: avg(&|x| x.aura_uptime_min, false), boost_stacks: avg(&|x| x.boost_stacks, false), focus_stacks: avg(&|x| x.focus_stacks, false), ..Default::default() }
}
impl Observed { fn stacks(&self) -> [Option<f64>; 2] { [self.boost_stacks, self.focus_stacks] } }
/// Average Blue Boost and Focus stacks while they are up.
fn on_stacks(r: &SimResult) -> [f64; 2] { [r.boost_stacks / r.uptime.blue_boost.max(1e-6), r.focus_stacks / r.uptime.focus.max(1e-6)] }
/// Mismatch in standard deviations squared. The spreads reflect how much your own sessions differ.
pub fn loss(o: &Observed, r: &SimResult) -> f64 {
    let sq = |x: f64| x * x; let mut l = 0.0;
    if let Some(v) = o.honey_per_hour { l += sq((r.honey_per_hour.max(1.0) / v).ln() / 0.30); } if let Some(v) = o.convert_share { l += sq((r.convert_share - v) / 0.04); } if let Some(v) = o.field_share { l += sq((r.field_share / (1.0 - r.other_share).max(0.1) - v / 0.92) / 0.10); }
    if let Some(v) = o.blessing { l += sq((r.blessing - v) / 9.0); } if let Some(v) = o.bloat { l += sq((r.bloat - v) / 0.8); } if let Some(v) = o.bag_fill_max { l += sq((r.bag_fill - v).max(0.0) / 0.06); }
    // A macro reads buff icons off the screen and often misses one that is there, so a logged uptime is a lower bound. How high the stacks are when the icon is read is the better sign of the tokens caught.
    for (a, b, sd) in [(o.boost_uptime, r.uptime.blue_boost, 0.60), (o.focus_uptime, r.uptime.focus, 0.60), (o.melody_uptime, r.uptime.melody, 0.60)] { if let Some(v) = a { l += sq((v - b) / if b < v { 0.10 } else { sd }); } }
    for (a, b) in o.stacks().into_iter().zip(on_stacks(r)) { if let Some(v) = a { l += sq((v - b) / 0.8); } }
    for (a, b) in [(o.boost_uptime_min, r.uptime.blue_boost), (o.focus_uptime_min, r.uptime.focus), (o.haste_uptime_min, r.uptime.haste), (o.aura_uptime_min, r.uptime.balloon_aura)] { if let Some(v) = a { l += sq((v - b).max(0.0) / 0.10); } }
    l
}
/// One random setting: uncertain mechanics uniform in their range, the three account factors uniform on a log scale.
pub fn draw(db: &Db, base: &Params, rng: &mut Rng) -> Params { let mut p = base.clone(); for (i, m) in db.mechanics.iter().enumerate() { if m.vary { p.0[i] = if m.unit == "0 or 1" { let q = if m.value >= 0.5 { 0.8 } else { 0.2 }; rng.chance(q) as u8 as f64 } else { rng.range(m.min, m.max) }; } } for (id, lo, hi) in FITTED { p.0[db.mech_ix[id]] = rng.range(lo.ln(), hi.ln()).exp(); } p }
pub fn fit(db: &Db, hive: &Hive, prof: &Profile, base: &Params, target: &Observed, draws: usize, keep: usize, seed: u64, threads: usize, prog: &AtomicUsize, stop: &AtomicBool) -> Result<Calibration, String> {
    let t0 = std::time::Instant::now(); let run = |p: &Params, s: u64, h: f64| -> SimResult { let c = compile(db, hive, prof, p).unwrap(); sim::run(&c, &SimOpts { seed: s, hours: h, warmup_min: 60.0, ..Default::default() }) }; compile(db, hive, prof, base)?;
    let world = |p: Params, r: &SimResult| World { loss: loss(target, r), params: p, weight: 0.0, honey: r.honey_per_hour, convert_share: r.convert_share, bag_fill: r.bag_fill, blessing: r.blessing, bloat: r.bloat, up: [r.uptime.blue_boost, r.uptime.focus, r.uptime.melody], stacks: on_stacks(r) };
    // round 1: wide search
    let mut a: Vec<World> = mc::par(draws, threads, stop, |i| { let mut r = Rng::stream(seed, i as u64); let p = draw(db, base, &mut r); let q = run(&p, seed + i as u64, 1.5); prog.fetch_add(1, Ordering::Relaxed); world(p, &q) }); if stop.load(Ordering::Relaxed) { return Err("stopped".into()); }
    a.sort_by(|x, y| x.loss.total_cmp(&y.loss)); a.truncate((draws / 20).max(keep));
    // rounds 2-4: move the good ones a little, keep what fits better (each stays inside its range)
    for round in 0..3u64 { let par = a.clone(); let n = draws / 2; let mut b: Vec<World> = mc::par(n, threads, stop, |i| { let mut r = Rng::stream(seed ^ 0x51ED, (round + 1) * 1_000_003 + i as u64); let x = &par[r.below(par.len())]; let y = &par[r.below(par.len())]; let mut p = x.params.clone();
            for (j, m) in db.mechanics.iter().enumerate() { if m.vary { if m.unit == "0 or 1" { if r.chance(0.3) { p.0[j] = y.params.0[j]; } } else { let w = 0.25 * (m.max - m.min); p.0[j] = (p.0[j] + w * r.normal() * 0.6 + if r.chance(0.3) { y.params.0[j] - p.0[j] } else { 0.0 }).clamp(m.min, m.max); } } }
            for (id, lo, hi) in FITTED { let j = db.mech_ix[id]; p.0[j] = (p.0[j].ln() + 0.25 * r.normal()).exp().clamp(lo, hi); }
            let q = run(&p, seed + 77 + round * 131 + i as u64, 2.0); prog.fetch_add(1, Ordering::Relaxed); world(p, &q) }); if stop.load(Ordering::Relaxed) { return Err("stopped".into()); }
        a.append(&mut b); a.sort_by(|x, y| x.loss.total_cmp(&y.loss)); a.truncate((draws / 10).max(keep)); }
    // final: score again on fresh, longer runs so lucky seeds do not survive, then sample by likelihood
    let mut f: Vec<World> = mc::par(a.len().min(keep * 6), threads, stop, |i| { let q = run(&a[i].params, seed + 9_000_000 + i as u64, 5.0); prog.fetch_add(1, Ordering::Relaxed); world(a[i].params.clone(), &q) }); if f.is_empty() { return Err("stopped".into()); }
    let best = f.iter().map(|w| w.loss).fold(f64::INFINITY, f64::min); let tot: f64 = f.iter().map(|w| (-0.5 * (w.loss - best)).exp()).sum(); for w in &mut f { w.weight = (-0.5 * (w.loss - best)).exp() / tot; }
    let mut r = Rng::stream(seed, 0xF17); let u0 = r.f(); let mut worlds = vec![]; let (mut cum, mut j) = (0.0, 0usize); for w in &f { cum += w.weight; while j < keep && (j as f64 + u0) / keep as f64 <= cum { worlds.push(World { weight: 1.0 / keep as f64, ..w.clone() }); j += 1; } }
    let q = |f: &dyn Fn(&World) -> f64| { let mut v: Vec<f64> = worlds.iter().map(f).collect(); v.sort_by(f64::total_cmp); (mc::quant(&v, 0.1), mc::quant(&v, 0.5), mc::quant(&v, 0.9)) };
    let mut fitc = vec![]; let mut chk = |l: &str, o: Option<f64>, sd: f64, log: bool, side: i8, f: &dyn Fn(&World) -> f64| if let Some(o) = o { let (a, b, c) = q(f); let z = if log { (b / o).ln() / sd } else { (b - o) / sd }; fitc.push(Check { label: l.into(), observed: o, low: a, mid: b, high: c, inside: match side { 1 => z <= 2.0, -1 => z >= -2.0, _ => z.abs() <= 2.0 }, note: format!("{:+.1} spreads from your logs", z) }); };
    chk("Honey per hour", target.honey_per_hour, 0.30, true, 0, &|w| w.honey); chk("Time converting", target.convert_share, 0.04, false, 0, &|w| w.convert_share); chk("Blue Boost uptime (at least)", target.boost_uptime, 0.10, false, -1, &|w| w.up[0]); chk("Focus uptime (at least)", target.focus_uptime, 0.10, false, -1, &|w| w.up[1]); chk("Melody uptime (at least)", target.melody_uptime, 0.10, false, -1, &|w| w.up[2]); chk("Balloon Blessing", target.blessing, 9.0, false, 0, &|w| w.blessing); chk("Bubble Bloat", target.bloat, 0.8, false, 0, &|w| w.bloat); chk("Bag fill (at most)", target.bag_fill_max, 0.06, false, 1, &|w| w.bag_fill); chk("Blue Boost stacks", target.boost_stacks, 0.8, false, 0, &|w| w.stacks[0]); chk("Focus stacks", target.focus_stacks, 0.8, false, 0, &|w| w.stacks[1]);
    let mut shifts = vec![]; for (i, m) in db.mechanics.iter().enumerate() { let fi = FITTED.iter().find(|x| x.0 == m.id); if !m.vary && fi.is_none() { continue; } let (a, b, c) = q(&|w| w.params.0[i]); let learned = match fi { Some((_, lo, hi)) => 1.0 - (c / a).ln() / ((hi / lo).ln() * 0.8), None => 1.0 - (c - a) / ((m.max - m.min) * 0.8).max(1e-9) }; shifts.push(Shift { id: m.id.clone(), label: m.label.clone(), before: m.value, after: b, lo: a, hi: c, learned: learned.clamp(0.0, 1.0) }); }
    shifts.sort_by(|a, b| b.learned.total_cmp(&a.learned));
    Ok(Calibration { worlds, draws: draws + 3 * (draws / 2) + keep * 6, target: target.clone(), shifts, holdout: vec![], fit: fitc, seconds: t0.elapsed().as_secs_f64(), note: "Calibrated estimates, not confirmed formulas.".into(), bonuses: Some(prof.bonuses()), rules: RULES })
}
/// Brings a fit from an older version up to today's rules: new mechanics get their value, what is known by now replaces what was still being guessed, and the rest stays inside its range.
impl Calibration { pub fn upgrade(&mut self, db: &Db) { let d = db.params(); for w in &mut self.worlds { let k = w.params.0.len().min(d.0.len()); w.params.0.truncate(k); w.params.0.extend_from_slice(&d.0[k..]); for (i, m) in db.mechanics.iter().enumerate() { if m.group == "scale" { continue; } w.params.0[i] = if m.vary { w.params.0[i].clamp(m.min, m.max) } else { m.value }; } } } }
/// The middle world: the kept draw closest to the medians. Mixing the median of each factor would give a setting that never matched the logs, because a high value of one factor goes with a low value of another.
pub fn middle(db: &Db, c: &Calibration, base: &Params) -> Params {
    let mut p = base.clone(); if c.worlds.is_empty() { return p; } let ix: Vec<(usize, bool)> = db.mechanics.iter().enumerate().filter_map(|(i, m)| { let f = FITTED.iter().any(|x| x.0 == m.id); (m.vary || f).then_some((i, f)) }).collect();
    let q = |g: &dyn Fn(&World) -> f64| { let mut v: Vec<f64> = c.worlds.iter().map(g).collect(); v.sort_by(f64::total_cmp); (mc::quant(&v, 0.5), (mc::quant(&v, 0.9) - mc::quant(&v, 0.1)).max(1e-9)) };
    let val = |w: &World, i: usize, f: bool| if f { w.params.0[i].max(1e-9).ln() } else { w.params.0[i] }; let (h, t) = (q(&|w| w.honey.max(1.0).ln()), q(&|w| w.convert_share)); let mids: Vec<(f64, f64)> = ix.iter().map(|&(i, f)| q(&|w| val(w, i, f))).collect();
    // honey and converting come first, then being ordinary in everything else
    let far = |w: &World| { let sq = |x: f64| x * x; sq((w.honey.max(1.0).ln() - h.0) / 0.05) + sq((w.convert_share - t.0) / 0.02) + ix.iter().zip(&mids).map(|(&(i, f), m)| sq((val(w, i, f) - m.0) / m.1)).sum::<f64>() / ix.len().max(1) as f64 * 4.0 };
    let w = c.worlds.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap(); for &(i, _) in &ix { p.0[i] = w.params.0[i]; } p
}
