//! Many simulations at once, and the statistics on top. No hive is ever called better from one run.
use crate::{compile::{compile, Compiled, Profile}, db::{Db, Params}, hive::Hive, rng::Rng, sim::{self, SimOpts, SimResult}};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
/// Runs f(0..n) on worker threads and returns the results in order. Results do not depend on the thread count.
pub fn par<T: Send>(n: usize, threads: usize, stop: &AtomicBool, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0); let mut out: Vec<(usize, T)> = std::thread::scope(|s| { let hs: Vec<_> = (0..threads.clamp(1, 64).min(n.max(1))).map(|_| s.spawn(|| { let mut v = vec![]; loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= n || stop.load(Ordering::Relaxed) { break; } v.push((i, f(i))); } v })).collect(); hs.into_iter().flat_map(|h| match h.join() { Ok(v) => v, Err(e) => std::panic::resume_unwind(e) }).collect() });
    out.sort_by_key(|x| x.0); out.into_iter().map(|x| x.1).collect()
}
pub fn default_threads() -> usize { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).saturating_sub(2).max(1) }
/// Quantile of sorted values.
pub fn quant(v: &[f64], q: f64) -> f64 { if v.is_empty() { return f64::NAN; } let x = q * (v.len() - 1) as f64; let i = x.floor() as usize; let j = (i + 1).min(v.len() - 1); v[i] + (v[j] - v[i]) * (x - i as f64) }
#[derive(Clone, Debug, Serialize, Default)]
pub struct Stats { pub n: usize, pub mean: f64, pub sd: f64, pub median: f64, pub ci_low: f64, pub ci_high: f64, pub p10: f64, pub p90: f64, pub min: f64, pub max: f64, pub cv: f64 }
/// Student t 97.5% points, so small samples get honestly wide intervals.
pub fn t975(df: usize) -> f64 { const T: [f64; 30] = [12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056, 2.052, 2.048, 2.045, 2.042]; if df == 0 { f64::INFINITY } else if df <= 30 { T[df - 1] } else { 1.96 + 2.4 / df as f64 } }
pub fn stats(x: &[f64]) -> Stats { let n = x.len(); if n == 0 { return Stats::default(); } let mean = x.iter().sum::<f64>() / n as f64; let sd = if n > 1 { (x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt() } else { 0.0 }; let mut v = x.to_vec(); v.sort_by(f64::total_cmp); let e = if n > 1 { t975(n - 1) * sd / (n as f64).sqrt() } else { 0.0 }; Stats { n, mean, sd, median: quant(&v, 0.5), ci_low: mean - e, ci_high: mean + e, p10: quant(&v, 0.1), p90: quant(&v, 0.9), min: v[0], max: v[n - 1], cv: if mean != 0.0 { sd / mean } else { 0.0 } } }
/// Ratio of two hives over the same seeds and worlds, on a log scale. "win" is the share of worlds where a beats b.
#[derive(Clone, Debug, Serialize, Default)] pub struct Paired { pub ratio: f64, pub low: f64, pub high: f64, pub win: f64, pub n: usize, pub p10: f64, pub p90: f64 }
pub fn paired(a: &[f64], b: &[f64]) -> Paired { let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| (x.max(1.0) / y.max(1.0)).ln()).collect(); let s = stats(&d); Paired { ratio: s.mean.exp(), low: s.ci_low.exp(), high: s.ci_high.exp(), win: d.iter().filter(|x| **x > 0.0).count() as f64 / d.len().max(1) as f64, n: d.len(), p10: s.p10.exp(), p90: s.p90.exp() } }
/// Simulates one compiled hive for several seeds.
pub fn seeds(c: &Compiled, n: usize, o: &SimOpts, threads: usize, stop: &AtomicBool) -> Vec<SimResult> { par(n, threads, stop, |i| sim::run(c, &SimOpts { seed: o.seed + i as u64, trace: o.trace && i == 0, frames_s: if i == 0 { o.frames_s } else { 0.0 }, ..o.clone() })) }
/// Honey per hour for every hive (row) in every world (column). Every hive meets the same worlds and seeds.
pub fn matrix(db: &Db, hives: &[Hive], prof: &Profile, worlds: &[Params], per: usize, hours: f64, seed: u64, threads: usize, prog: &AtomicUsize, stop: &AtomicBool) -> Vec<Vec<f64>> {
    let (nh, nw) = (hives.len(), worlds.len()); let r = par(nh * nw, threads, stop, |i| { let c = compile(db, &hives[i / nw], prof, &worlds[i % nw]).expect("hive was checked before"); let w = i % nw; let v = (0..per).map(|s| sim::run(&c, &SimOpts { seed: Rng::stream(seed, (w * 1009 + s) as u64).next() >> 1, hours, ..Default::default() }).honey_per_hour).sum::<f64>() / per as f64; prog.fetch_add(1, Ordering::Relaxed); v });
    if r.len() < nh * nw { return vec![]; } r.chunks(nw).map(|c| c.to_vec()).collect()
}
