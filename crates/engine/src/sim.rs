//! The simulator. Everything happens as timed events in one queue: bees fly, gather, make tokens and tire;
//! you walk the macro pattern and pick up what you touch; flowers shrink and regrow; balloons fill, end and
//! deflate at the hive; then you travel, convert and go back. All pollen is counted event by event.
use crate::compile::{Bf, Compiled, On, A, BUFFS, K};
use crate::rng::Rng;
use crate::stats::{Mods, S};
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const SRC: [&str; 18] = ["Collector", "Bee gathering", "Bubbles", "Blue bombs", "Red bombs", "Buzz bombs", "Shooting stars", "Scratch", "Flames", "Marks", "Triangulate", "Pulse", "Fuzz bombs", "Beams and tornado", "Coconuts", "Other", "Targets", "Star Saw"];
#[derive(Clone, Copy, Debug, PartialEq)] #[repr(usize)]
pub enum Src { Tool, Gather, Bubble, BlueBomb, RedBomb, Buzz, Star, Scratch, Flame, Mark, Tri, Pulse, Fuzz, Beam, Coco, Other, Target, Saw }

#[derive(Clone, Debug)]
pub struct SimOpts { pub seed: u64, /// Hours to measure. The measuring stops at the end of a hive trip, so it runs up to one trip longer.
    pub hours: f64, /// Shortest run-in before measuring. It lasts until Bubble Bloat and the blessing have settled.
    pub warmup_min: f64, pub trace: bool, /// Record positions for this many field seconds (for the 2D view).
    pub frames_s: f64 }
impl Default for SimOpts { fn default() -> Self { SimOpts { seed: 1, hours: 2.0, warmup_min: 45.0, trace: false, frames_s: 0.0 } } }

/// One point of the time series.
#[derive(Clone, Debug, Serialize, Default)]
pub struct Sample { pub t: f64, pub honey: f64, pub phase: u8, pub bag: f64, pub hive_balloon: f64, pub capacity: f64, pub balloons: u32, pub inspire: f64, pub blue_boost: f64, pub focus: f64, pub haste: f64, pub melody: u8, pub baby: u8, pub pop_star: f64, pub bloat: f64, pub blessing: f64, pub bubbles: u32, pub pollen: f64 }
#[derive(Clone, Debug, Serialize)] pub struct Note { pub t: f64, pub kind: &'static str, pub text: String }
#[derive(Clone, Debug, Serialize, Default)]
pub struct Frame { pub t: f64, pub p: [f32; 2], pub bees: Vec<[f32; 3]>, pub tokens: Vec<(f32, f32, &'static str)>, pub bubbles: Vec<[f32; 3]>, pub balloons: Vec<[f32; 4]>, pub frogs: Vec<[f32; 3]>, pub stars: Vec<[f32; 2]>, pub marks: Vec<[f32; 3]>, pub inspire: f32, pub boost: f32, pub focus: f32, pub pop: u8, pub bag: f32, pub hive: f32, pub honey: f64 }
#[derive(Clone, Debug, Serialize, Default)]
pub struct Uptime { pub blue_boost: f64, pub focus: f64, pub haste: f64, pub melody: f64, pub baby_love: f64, pub bear: f64, pub inspire: f64, pub pop_star: f64, pub mark: f64, pub balloon_aura: f64, pub tabby: f64, pub puppy: f64, pub red_boost: f64, pub white_boost: f64, pub precision: f64, pub precise_mark: f64, pub scorch: f64, pub heat: f64 }
#[derive(Clone, Debug, Serialize, Default)]
pub struct SimResult {
    pub honey_per_hour: f64, pub honey_hive: f64, /// The part of honey_hive that came out of the hive balloon; the rest came out of the bag.
    pub honey_balloon: f64, pub honey_instant: f64, pub honey_tokens: f64, pub pollen_per_hour: f64, pub overflow_share: f64,
    pub field_share: f64, pub convert_share: f64, pub travel_share: f64, pub other_share: f64, pub cycles_per_hour: f64,
    pub uptime: Uptime, pub inspire_stacks: f64, pub inspire_mult: f64, pub inspire_peak: f64, pub inspires_per_hour: f64, pub boost_stacks: f64, pub focus_stacks: f64, pub haste_stacks: f64, pub pop_mult: f64, pub bloat: f64, pub blessing: f64, pub capacity: f64, pub balloons: f64, pub bag_fill: f64, pub hive_balloon_bags: f64, pub deflated_share: f64,
    pub bubbles_per_hour: f64, pub golden_per_hour: f64, pub frogs: f64, pub stars_per_hour: f64, pub stars_caught: f64, pub tokens_per_hour: f64, pub tokens_caught: f64, pub ability_per_hour: Vec<(String, f64, f64)>,
    pub pollen_by_source: Vec<f64>, pub pollen_by_slot: Vec<f64>, pub balloon_by_slot: Vec<f64>, pub combo_events: Vec<(usize, f64)>, pub crit_rate: f64, pub ledger: Ledger, /// Average Precision and Dark Heat stacks, the size of Scorching Star while it is out, and its starts per hour.
    pub precision_stacks: f64, pub dark_heat: f64, pub scorch_mult: f64, pub scorch_per_hour: f64, /// Extra honey from goo, Gummyballs and Gummy Stars, per hour.
    pub honey_goo: f64, /// How full the Gummyball Combo is on average, 0 to 1.
    pub gummy_combo: f64, pub gummyballs: f64, pub gummy_stars: f64,
    pub trace: Vec<Sample>, pub notes: Vec<Note>, pub frames: Vec<Frame>, pub hours: f64, pub events: u64 }

/// Where every unit of pollen went over the whole run, warm-up included. made + inflated must equal the rest.
#[derive(Clone, Copy, Debug, Serialize, Default)] pub struct Ledger { pub made: f64, pub inflated: f64, pub instant: f64, pub from_bag_early: f64, pub at_hive: f64, pub deflated: f64, pub lost_bag_full: f64, pub left: f64 }
/// Hive balloon after dt seconds. r is the size in bags.
pub fn deflate(pollen: f64, cap: f64, k: f64, p: f64, dt: f64) -> f64 { pollen * (-k * (pollen / cap).powf(p) * dt).exp() }
#[derive(Clone, Copy, Debug)]
enum Ev { BeeArrive(u8, u32), BeeGather(u8, u32), BeeGo(u8, u32), Swing(u32), Sec, Token(u16, u32), TokenEnd(u16, u32), Bubble(u16, u32), BubbleEnd(u16, u32), Frog(u16, u32), Balloon(u16, u32), Star(f32, f32, bool, bool), Lob(A, u8, bool, u8, u8, f32, f32), Delayed(A, u8, bool, u8, f32, f32), PopEnd, ScorchEnd, GummyEnd, Phase(u8, u32) }
struct Q { t: f64, n: u64, e: Ev }
impl PartialEq for Q { fn eq(&self, o: &Self) -> bool { self.t == o.t && self.n == o.n } } impl Eq for Q {}
impl PartialOrd for Q { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Q { fn cmp(&self, o: &Self) -> Ordering { o.t.total_cmp(&self.t).then(o.n.cmp(&self.n)) } }

#[derive(Clone, Copy)] struct Flower { h: f64, last: f64, until: f64, rate: f64, /** what it holds at its size */ full: f64, color: u8, base: u8, tier: u8 }
#[derive(Clone, Copy)] struct Token { kind: A, level: u8, gifted: bool, slot: u8, x: f64, y: f64, /** a duplicated token */ dupe: bool }
#[derive(Clone, Copy)] struct Bub { x: f64, y: f64, level: u8, gold: bool, slot: u8 }
#[derive(Clone, Copy)] struct Frog { x: f64, y: f64, level: u8, gifted: bool, slot: u8, end: f64 }
#[derive(Clone, Copy)] struct Bal { x: f64, y: f64, vx: f64, vy: f64, r: f64, cap: f64, pollen: f64, inflations: u32, slot: u8, gold: bool }
#[derive(Clone, Copy)] struct Mk { x: f64, y: f64, r: f64, end: f64, /** 0 pollen, 1 honey, 2 precise */ kind: u8, /** by hand: you stay in this one */ stay: bool, surges: u8, /** a Gummyball is over it */ under: bool }
#[derive(Clone, Copy)] struct Fire { x: f64, y: f64, from: f64, end: f64, dark: bool, slot: u8 }
#[derive(Clone, Copy)] struct Shots { at: [(f64, f64); 3], hit: [bool; 3], level: u8, gifted: bool, slot: u8 }
/// Slab with generations, so an event for something already gone is ignored.
struct Slab<T> { v: Vec<(u32, Option<T>)>, free: Vec<u16>, n: usize }
impl<T: Copy> Slab<T> {
    fn new() -> Self { Slab { v: vec![], free: vec![], n: 0 } }
    fn put(&mut self, t: T) -> (u16, u32) { self.n += 1; if let Some(i) = self.free.pop() { let s = &mut self.v[i as usize]; s.0 += 1; s.1 = Some(t); (i, s.0) } else { self.v.push((0, Some(t))); ((self.v.len() - 1) as u16, 0) } }
    fn take(&mut self, i: u16, g: u32) -> Option<T> { let s = &mut self.v[i as usize]; if s.0 != g { return None; } let r = s.1.take(); if r.is_some() { self.free.push(i); self.n -= 1; } r }
    fn get(&self, i: u16, g: u32) -> Option<&T> { let s = &self.v[i as usize]; if s.0 != g { None } else { s.1.as_ref() } }
    fn get_mut(&mut self, i: u16, g: u32) -> Option<&mut T> { let s = &mut self.v[i as usize]; if s.0 != g { None } else { s.1.as_mut() } }
    fn iter(&self) -> impl Iterator<Item = &T> { self.v.iter().filter_map(|s| s.1.as_ref()) }
    fn ids(&self) -> Vec<(u16, u32)> { self.v.iter().enumerate().filter(|(_, s)| s.1.is_some()).map(|(i, s)| (i as u16, s.0)).collect() }
    fn clear(&mut self) { for i in 0..self.v.len() { if self.v[i].1.take().is_some() { self.free.push(i as u16); } } self.n = 0; }
}
/// Everything that multiplies pollen right now. Rebuilt when a buff changes.
#[derive(Clone, Copy, Default)] struct Now { col: [f64; 3], inst: [f64; 3], uniq: f64, crit: f64, crit_m: f64, sup: f64, sup_m: f64, cap: f64, until: f64, /** instant conversion of red ability pollen from Dark Heat, and what Scorching Star does to converting */ dark: f64, sc: f64 }
#[derive(Clone, Copy, PartialEq)] enum Ph { Field, ToHive, Convert, Other, ToField }

struct Sim<'a> {
    /** measured hours */ hours: f64, c: &'a Compiled, r: Rng, t: f64, q: BinaryHeap<Q>, n: u64, epoch: u32, ph: Ph, ph_since: f64,
    fl: Vec<Flower>, area: Vec<(i32, i32)>, bx: Vec<f64>, by: Vec<f64>, en: Vec<f64>, ready: Vec<[f64; 7]>, asleep: Vec<bool>,
    ps: f64, pt: f64, pv: f64, tok: Slab<Token>, bub: Slab<Bub>, frog: Slab<Frog>, bal: Slab<Bal>, marks: Vec<Mk>,
    st: [f64; BUFFS], ex: [f64; BUFFS], bears: [f64; 6], now: Now, dirty: bool, aura: f64, mark_n: f64, hmark_n: f64, m2: Mods,
    pop_end: f64, pop_n: f64, pop_cd: f64, star_cd: f64, drain_cd: f64, storm_cd: f64, bomb_cd: f64, party_cd: f64, haze_cd: f64, haze_end: f64, cb: f64, cs: f64, cd: f64, cp: f64, cbo: f64, insp_ct: u32, /// Scorching Star: end, stacks, cooldown, Red Boost counter. Flame Heat in seconds. Flames burning now.
    sc_end: f64, sc_n: f64, sc_cd: f64, sc_ct: f64, heat: f64, fires: Vec<Fire>, dark_n: f64, shots: std::collections::VecDeque<Shots>, pmark_n: f64, xf_ct: f64, xf_cd: f64, ig_ct: f64, coin_ct: f64, coin_cd: f64, gm_ct: f64, saw_p: f64,
    goo: Vec<f64>, goo_n: f64, /** share of the last collected pollen that lay under goo */ goo_s: f64, gb_n: f64, gb_end: f64, gb_ball: (f64, f64, f64, f64, f64), gc_n: f64, gc_end: f64, gs_end: f64, gs_cd: f64, gs_t: f64, gs_got: f64, gs_ct: f64, gd_next: f64,
    /// The field is corrupted until then, the next Smile Token, and what the duplicated ability going off now gets: pollen, instant and unique instant conversion.
    glitch_end: f64, smile_next: f64, dup: (f64, f64, f64), /// Honey at each of the last seconds in the field, for deciding by hand whether to stay.
    seen: std::collections::VecDeque<f64>, bloat: f64, bless: f64, bless_end: f64, bag: f64, hive: f64, honey: [f64; 3], swings: u32, mark_time: f64, star_mult: f64, owed: f64, /** the hive balloon this conversion has counted so far, and the time it may still take */ conv_b: f64, conv_left: f64, cyc_start: f64, tornado_end: f64, conv: (f64, f64), stars: Vec<(f64, f64, f64)>,
    // measuring
    from: f64, until: f64, /// Running in: still going, checks done, when the last one was, bloat seconds earned since then, best blessing earned, and a run-in that takes too long.
    settle: bool, checks: u32, check_t: f64, bloat_got: f64, bless_got: f64, late: f64, /// How far into the boost cycle the run starts. Random, or every run would meet the boost at the same point of its hive trips.
    shift: f64, /// Length of a field boost cycle if it comes and goes, and the honey at the start of measuring.
    period: f64, base: Option<[f64; 3]>, res: SimResult, acc: [f64; 32], secs: f64, fsecs: f64, spawned: [f64; 56], caught: [f64; 56], combo_ev: Vec<f64>, crits: (f64, f64), over: f64, defl: (f64, f64), frames_left: f64, next_frame: f64, opts: SimOpts, star_ct: (f64, f64), l: Ledger,
}
const T_STUD: f64 = 4.0;

pub fn run(c: &Compiled, o: &SimOpts) -> SimResult { let mut s = Sim::new(c, o); s.go(); s.finish() }

impl<'a> Sim<'a> {
    fn new(c: &'a Compiled, o: &SimOpts) -> Self {
        let k = &c.k; let mut fr = Rng::new(c.field_seed); let r = Rng::stream(o.seed, 7);
        let sp = &c.prof.sprinkler; let ring = if sp.count > 1 { 0.8 * sp.radius * T_STUD } else { 0.0 }; // several sprinklers stand in a ring around the anchor (assumed)
        let at: Vec<(f64, f64)> = (0..sp.count.clamp(1, 4)).map(|i| { let a = i as f64 * std::f64::consts::TAU / sp.count.clamp(1, 4) as f64; (c.anchor.0 + ring * a.cos(), c.anchor.1 + ring * a.sin()) }).collect(); let mut fl = Vec::with_capacity(c.fw * c.fh);
        for y in 0..c.fh { for x in 0..c.fw {
            let u = fr.f(); let color = if u < c.fcol[0] { 0 } else if u < c.fcol[0] + c.fcol[1] { 1 } else { 2 }; let v = fr.f(); let base = if v < k.tier3 { 3 } else if v < k.tier3 + k.tier2 { 2 } else { 1 };
            let (fx, fy) = ((x as f64 + 0.5) * T_STUD, (y as f64 + 0.5) * T_STUD); let near = at.iter().filter(|a| ((fx - a.0).powi(2) + (fy - a.1).powi(2)).sqrt() <= sp.radius * T_STUD).count() as f64;
            let full = k.pool * (1.0 + k.pool_tier * (base - 1) as f64); fl.push(Flower { h: full, last: 0.0, until: f64::INFINITY, rate: k.regrow + near * sp.power * k.sprink / sp.interval.max(0.1), full, color, base, tier: base });
        } }
        let mut area: Vec<(i32, i32)> = (-8..=8).flat_map(|y| (-8..=8).map(move |x| (x, y))).collect(); area.sort_by_key(|(x, y)| (x * x + y * y, *y, *x));
        let nb = c.bees.len(); let start = &c.prof.start; let settle = !start.prepared && o.warmup_min > 0.0; let fb = &c.prof.field_boost; let every = fb.every_minutes.max(1.0); let period = if fb.stacks > 0.0 && fb.minutes < every && every <= 240.0 { every * 60.0 } else { 0.0 };
        Sim { hours: o.hours, c, r, t: 0.0, q: BinaryHeap::with_capacity(512), n: 0, epoch: 0, ph: Ph::ToField, ph_since: 0.0, fl, area, bx: vec![0.0; nb], by: vec![0.0; nb], en: vec![0.0; nb], ready: vec![[0.0; 7]; nb], asleep: vec![false; nb],
            ps: 0.0, pt: 0.0, pv: c.speed, tok: Slab::new(), bub: Slab::new(), frog: Slab::new(), bal: Slab::new(), marks: vec![], st: [0.0; BUFFS], ex: [0.0; BUFFS], bears: [0.0; 6], now: Now::default(), dirty: true, aura: 0.0, mark_n: 0.0, hmark_n: 0.0, m2: c.mods.clone(),
            pop_end: 0.0, pop_n: 0.0, pop_cd: 0.0, star_cd: 0.0, drain_cd: 0.0, storm_cd: 0.0, bomb_cd: 0.0, party_cd: 0.0, haze_cd: 0.0, haze_end: 0.0, cb: 0.0, cs: 0.0, cd: 0.0, cp: 0.0, cbo: 0.0, insp_ct: 0, sc_end: 0.0, sc_n: 0.0, sc_cd: 0.0, sc_ct: 0.0, heat: 0.0, fires: vec![], dark_n: 0.0, shots: Default::default(), pmark_n: 0.0, xf_ct: 0.0, xf_cd: 0.0, ig_ct: 0.0, coin_ct: 0.0, coin_cd: 0.0, gm_ct: 0.0, goo: vec![], goo_n: 0.0, goo_s: 0.0, gb_n: 0.0, gb_end: 0.0, gb_ball: (0.0, 0.0, 0.0, 0.0, 0.0), gc_n: 0.0, gc_end: 0.0, gs_end: 0.0, gs_cd: 0.0, gs_t: 0.0, gs_got: 0.0, gs_ct: 0.0, gd_next: 0.0, saw_p: k.saw + k.saw_att * c.bees.iter().map(|b| b.attack).sum::<f64>() * 1.5 / 100.0,
            glitch_end: 0.0, smile_next: f64::INFINITY, dup: (1.0, 0.0, 0.0), seen: Default::default(), bloat: if settle { 0.4 * k.bt_full } else { start.bloat_seconds }, bless: if settle { 0.0 } else { start.blessing }, bless_end: k.bl_dur, bag: 0.0, hive: 0.0, honey: [0.0; 3], swings: 0, mark_time: 0.0, star_mult: 1.0 + k.st_gift * c.gifted_types as f64, owed: 0.0, conv_b: 0.0, conv_left: 0.0, cyc_start: 0.0, tornado_end: 0.0, conv: (0.0, 0.0), stars: vec![],
            from: if settle { f64::INFINITY } else { 0.0 }, until: f64::INFINITY, settle, checks: 0, check_t: -1.0, bloat_got: 0.0, bless_got: 0.0, late: (o.warmup_min * 60.0).max(1800.0) * 2.5, shift: 0.0, period, base: None, res: SimResult { pollen_by_source: vec![0.0; SRC.len()], pollen_by_slot: vec![0.0; 50], balloon_by_slot: vec![0.0; 50], ..Default::default() }, acc: [0.0; 32], secs: 0.0, fsecs: 0.0, spawned: [0.0; 56], caught: [0.0; 56], combo_ev: vec![0.0; c.active.len().max(1) + 300], crits: (0.0, 0.0), over: 0.0, defl: (0.0, 0.0), frames_left: o.frames_s, next_frame: 0.0, opts: o.clone(), star_ct: (0.0, 0.0), l: Ledger::default() }
    }
    #[inline] fn at(&mut self, t: f64, e: Ev) { self.n += 1; self.q.push(Q { t, n: self.n, e }); }
    #[inline] fn on(&self) -> bool { self.t >= self.from }
    fn note(&mut self, kind: &'static str, text: impl FnOnce() -> String) { if self.opts.trace && self.res.notes.len() < 4000 { self.res.notes.push(Note { t: self.t, kind, text: text() }); } }
    fn go(&mut self) {
        self.at(0.0, Ev::Phase(0, 0)); self.at(1.0, Ev::Sec); if !self.settle { self.begin(); } else if self.period > 0.0 { self.shift = self.r.f() * self.period; }
        while let Some(q) = self.q.pop() { if q.t > self.until { self.t = self.until; break; } self.t = q.t; self.res.events += 1; if self.trip_done(q.e) { break; } self.step(q.e); }
        if self.period > 0.0 { let v = self.stock(); self.honey[0] += v; } // begin() took off what was in the bag and balloon then, so what is in them now counts
        let m = self.base.unwrap_or([0.0; 3]); self.hours = ((self.t - self.from) / 3600.0).max(1e-9); for i in 0..3 { self.honey[i] = (self.honey[i] - m[i]) / self.hours; }
    }
    /// Starts measuring. A hive trip is the natural unit, because honey is booked at the hive. With a field boost that comes and goes, whole boost cycles are measured instead.
    fn begin(&mut self) { self.settle = false; self.from = self.t; self.base = Some(self.honey); if self.period > 0.0 { let v = self.stock(); if let Some(b) = &mut self.base { b[0] += v; } let n = (self.opts.hours * 3600.0 / self.period).round().max(1.0); self.until = self.t + n * self.period; } }
    /// Honey the pollen in the bag and the hive balloon would bring now.
    fn stock(&self) -> f64 { let c = self.c; self.m(S::HoneyHive) * self.m(S::HoneyPerPollen) * (1.0 + c.k.bl_honey * self.bless) * (self.bag * (1.0 + c.shimmer_bag) + if c.prof.mac.convert_balloon { self.hive * (1.0 + c.shimmer_bal) } else { 0.0 }) }
    /// At the start of a hive trip: is the run-in over, or the measuring?
    fn trip_done(&mut self, e: Ev) -> bool {
        if !matches!(e, Ev::Phase(0, ep) if ep == self.epoch) { return false; }
        if self.settle { self.check(); if self.period <= 0.0 && self.settled() { self.begin(); } return false; }
        self.period <= 0.0 && self.t >= self.from + self.opts.hours * 3600.0
    }
    fn settled(&self) -> bool { self.checks >= 2 && self.t >= self.opts.warmup_min * 60.0 || self.t >= self.late }
    /// Bubble Bloat takes hours to fill up or run out, and a blessing lasts as long as you keep converting. Waiting for that would take most of the
    /// computing time, so the bloat earned per second over the last trips says where it is heading, and it goes there at once. Pop Star comes in bursts, so a
    /// close call is watched for longer. Bloat makes trips longer and so feeds itself, so a run-in starts in the middle, at an hour of it:
    /// a hive that cannot keep that up ends at nothing, one that can fills up. If it is still open at the latest moment, the hive must clearly gain. The blessing becomes the best one this hive made itself.
    fn check(&mut self) {
        if self.check_t < 0.0 { self.check_t = self.t; self.bloat_got = 0.0; return; } let s = self.t - self.check_t; if s < 900.0 { return; }
        let up = self.bloat_got / s - 1.0; if up.abs() < 0.5 * (900.0 / s).sqrt() && self.t < self.late { return; }
        let full = self.c.k.bt_full; self.bloat = if up > if self.t < self.late { 0.0 } else { 0.05 } { full } else { 0.0 }; if self.bless_got > 0.0 || self.checks > 0 { self.bless = self.bless_got; }
        self.bloat_got = 0.0; self.check_t = self.t; self.checks += 1; self.dirty = true;
    }
    fn add_bloat(&mut self, s: f64) { self.bloat = (self.bloat + s).min(self.c.k.bt_full); self.bloat_got += s; }
    fn step(&mut self, e: Ev) {
        match e {
            Ev::BeeArrive(b, ep) => if ep == self.epoch { self.arrive(b as usize) }, Ev::BeeGather(b, ep) => if ep == self.epoch { self.gather(b as usize) }, Ev::BeeGo(b, ep) => if ep == self.epoch { self.asleep[b as usize] = false; if self.en[b as usize] <= 0.0 { self.en[b as usize] = self.c.bees[b as usize].energy; } self.depart(b as usize) },
            Ev::Swing(ep) => if ep == self.epoch { self.swing() }, Ev::Sec => self.second(),
            Ev::Token(i, g) => if let Some(t) = self.tok.take(i, g) { self.collect(t) }, Ev::TokenEnd(i, g) => { self.tok.take(i, g); }
            Ev::Bubble(i, g) => if let Some(b) = self.bub.take(i, g) { self.pop(b, false) }, Ev::BubbleEnd(i, g) => { self.bub.take(i, g); }
            Ev::Frog(i, g) => self.hop(i, g), Ev::Balloon(i, g) => if let Some(b) = self.bal.take(i, g) { self.hive += b.pollen; if self.on() { self.res.balloon_by_slot[b.slot as usize] += b.pollen; } },
            Ev::Star(x, y, caught, coco) => self.star(x as f64, y as f64, caught, coco), Ev::Lob(a, l, gf, slot, left, x, y) => self.land(a, l, gf, slot, left, x as f64, y as f64), Ev::Delayed(a, l, gf, slot, x, y) => self.delayed(a, l, gf, slot, x as f64, y as f64),
            Ev::PopEnd => { self.dirty = true; if self.ph == Ph::Field { let n = (self.c.k.ps_end * (0.5 + self.pop_n / 250.0)).round() as usize; let p = self.pos(); for _ in 0..n { let d = self.r.disc(self.c.k.gather_radius); self.bubble(p.0 + d.0, p.1 + d.1, 1, false, 255); } } let n = self.pop_n; self.note("pop_star", || format!("Pop Star ended after {n:.0} bubbles")); }
            Ev::ScorchEnd => { self.dirty = true; let b = self.bag; self.drain_bag(b); let n = self.sc_n; self.note("scorch", || format!("Scorching Star ended at {n:.0} stacks and turned {:.1}M pollen into honey", b / 1e6)); }
            Ev::GummyEnd => { self.dirty = true; let v = self.gs_got * self.c.k.gs_end * self.c.white_types; let share = self.pick_up(24); self.token_honey(v * share); }
            Ev::Phase(p, ep) => if ep == self.epoch { self.phase(p) },
        }
    }
    // ---------- player ----------
    fn sync(&mut self) { self.ps += self.pv * (self.t - self.pt); self.pt = self.t; let v = self.c.speed * (1.0 + self.c.k.haste_per * self.stacks(Bf::Haste)) + if self.ex[Bf::Surge as usize] > self.t { 10.0 } else { 0.0 }; self.pv = v; let l = self.c.path.len() as f64 * self.c.path_step; if self.ps > l * 1e6 { self.ps %= l; } }
    #[inline] fn idx(&self, s: f64) -> usize { (s / self.c.path_step) as usize % self.c.path.len() }
    #[inline] fn pos(&self) -> (f64, f64) { self.c.path[self.idx(self.ps + self.pv * (self.t - self.pt))] }
    /// When the walking path next comes within r of a point, looking ahead dur seconds.
    fn reach(&self, x: f64, y: f64, r: f64, dur: f64) -> Option<f64> {
        let s0 = self.ps + self.pv * (self.t - self.pt); let far = self.pv * dur; let n = (far / 2.0) as usize; let r2 = r * r; let mut i = 0; let l = self.c.path.len();
        let mut j = self.idx(s0); while i <= n { let p = self.c.path[j]; let d = (p.0 - x).powi(2) + (p.1 - y).powi(2); if d <= r2 { return Some(self.t + i as f64 * 2.0 / self.pv); } let skip = (((d.sqrt() - r) / 2.0) as usize).max(1); i += skip; j = (j + skip * 2) % l; }
        None
    }
    #[inline] fn clamp(&self, x: f64, y: f64) -> (f64, f64) { (x.clamp(1.0, self.c.fw as f64 * T_STUD - 1.0), y.clamp(1.0, self.c.fh as f64 * T_STUD - 1.0)) }
    // ---------- buffs ----------
    #[inline] fn stacks(&self, b: Bf) -> f64 { if self.ex[b as usize] > self.t { self.st[b as usize] } else { 0.0 } }
    fn add(&mut self, b: Bf, dur: Option<f64>) { let i = b as usize; let n = self.stacks(b); self.st[i] = (n + 1.0).min(self.c.buff_max[i]); let d = dur.unwrap_or(self.c.buff_dur[i]); self.ex[i] = self.ex[i].max(self.t + d); self.dirty = true; if matches!(b, Bf::Haste | Bf::Surge) { self.sync(); } }
    fn refresh(&mut self) {
        let c = self.c; let k = &c.k; let t = self.t; let mut until = t + 1.0;
        for i in 0..BUFFS { if self.ex[i] > t { until = until.min(self.ex[i]); } }
        let dh = self.dark_n.min(k.dh_max);
        for b in self.bears { if b > t { until = until.min(b); } }
        let bears = self.bears.iter().filter(|b| **b > t).count();
        if !c.grants.is_empty() { self.m2.clone_from(&c.mods); for g in &c.grants { let n = if g.buff == 99 { bears as f64 } else if self.ex[g.buff] > t { self.st[g.buff] } else { 0.0 }; if n > 0.0 { let i = g.stat as usize; if g.mult { self.m2.mult[i] *= if g.per_stack { 1.0 + (g.v - 1.0) * n } else { g.v } } else { self.m2.pct[i] += if g.per_stack { g.v * n } else { g.v } } } } }
        let m = if c.grants.is_empty() { &c.mods } else { &self.m2 };
        let ins = self.stacks(Bf::Inspire); let inspire = if ins > 0.0 { k.insp_first + (ins - 1.0) * (k.insp_mult - k.insp_first) / (k.insp_max - 1.0) } else { 1.0 };
        let mut g = k.scale * m.m(S::Pollen) * m.m(S::FieldPollen) * inspire * (1.0 + k.baby_per * self.stacks(Bf::Baby)) * (1.0 + k.aura * self.aura.min(k.aura_max)) * (1.0 + k.pmark * self.mark_n);
        for (i, b) in self.bears.iter().enumerate() { if *b > t { g *= if i == 4 { k.mother } else { 1.0 + k.bear_per } } }
        let fb = &c.prof.field_boost; let fs = if self.boosted(t) { fb.stacks + if fb.stacks >= 4.0 { c.field_boost_extra } else { 0.0 } } else { 0.0 }; g *= 1.0 + fs;
        let pop = self.pop_end > t; let ps = if pop { (k.ps_base + k.ps_per * self.pop_n).min(k.ps_max) } else { 1.0 };
        let sync = self.stacks(Bf::Sync); let hot = if self.heat > 0.0 { k.heat_base + (k.heat_top - k.heat_base) * (self.heat / k.heat_full).min(1.0) } else { 1.0 }; let sc = if self.sc_end > t { k.sc_base + (k.sc_top - k.sc_base) * (self.sc_n / k.sc_full).min(1.0) } else { 1.0 };
        self.now = Now { col: [g * m.m(S::RedPollen) * (1.0 + (k.red_per + c.boost_plus[1]) * self.stacks(Bf::Red)) * hot * sc, g * m.m(S::WhitePollen) * (1.0 + (k.white_per + c.boost_plus[2]) * self.stacks(Bf::White)) * self.gummy_white(), g * m.m(S::BluePollen) * (1.0 + (k.blue_per + c.boost_plus[0]) * self.stacks(Bf::Blue)) * ps * (1.0 + 0.1 * sync)],
            inst: [m.a(S::Instant) + m.a(S::InstantRed), m.a(S::Instant) + m.a(S::InstantWhite) + if self.gs_end > t { 0.1 } else { 0.0 }, m.a(S::Instant) + m.a(S::InstantBlue) + if pop { k.ps_ic } else { 0.0 }], uniq: m.a(S::UniqueInstant).min(1.0),
            crit: m.a(S::CritChance) + k.focus_per * self.stacks(Bf::Focus) + k.tabby_cc * self.stacks(Bf::Tabby) + k.pmk_per * self.pmark_n, crit_m: 1.0 + k.crit_base + m.a(S::CritPower) + (m.mult[S::CritPower as usize] - 1.0) + k.melody_per * self.stacks(Bf::Melody) + k.tabby_cp * self.stacks(Bf::Tabby),
            sup: m.a(S::SuperChance) + k.prec_per * self.stacks(Bf::Precision) + k.pmk_per * self.pmark_n, sup_m: (1.0 + k.super_base + m.a(S::SuperPower) + (m.mult[S::SuperPower as usize] - 1.0)) * (1.0 + k.dh_pow * dh), dark: if dh > 0.0 { k.dh_first + k.dh_per * (dh - 1.0) } else { 0.0 }, sc, cap: c.capacity(m, self.bless, self.bloat).max(1.0) * if self.ex[Bf::Snow as usize] > t { 1.25 } else { 1.0 }, until };
        self.dirty = false;
    }
    #[inline] fn cur(&mut self) -> Now { if self.dirty || self.now.until <= self.t { self.refresh(); } self.now }
    #[inline] fn m(&self, s: S) -> f64 { if self.c.grants.is_empty() { self.c.mods.m(s) } else { self.m2.m(s) } }
    #[inline] fn a(&self, s: S) -> f64 { if self.c.grants.is_empty() { self.c.mods.a(s) } else { self.m2.a(s) } }
    // ---------- flowers ----------
    /// A bigger flower holds more and regrows faster in the same proportion. It shrinks one size at a time when its pollination runs out.
    #[inline] fn grow(f: &mut Flower, t: f64, k: &K) {
        while f.last < t { let drop = f.tier > f.base && f.until <= t; let to = if drop { f.until.max(f.last) } else { t }; f.h = (f.h + f.rate * f.full / k.pool * (to - f.last)).min(f.full); f.last = to; if !drop { return; } f.tier -= 1; f.until += k.polltime; f.full = Self::full(f.tier, k); f.h = f.h.min(f.full); }
    }
    #[inline] fn full(tier: u8, k: &K) -> f64 { k.pool * (1.0 + k.pool_tier * (tier - 1) as f64) }
    /// Collects from the n flowers nearest a point. Returns base pollen by colour after flower tier and depletion.
    fn take(&mut self, x: f64, y: f64, n: usize, per: [f64; 3], drain: f64) -> [f64; 3] {
        let (cx, cy) = ((x / T_STUD) as i32, (y / T_STUD) as i32); let (w, h) = (self.c.fw as i32, self.c.fh as i32); let (t, k) = (self.t, &self.c.k); let mut out = [0.0; 3]; let goo = self.goo_n > 0.0; let mut under = 0.0;
        for &(dx, dy) in &self.area[..n.min(self.area.len())] { let (fx, fy) = (cx + dx, cy + dy); if fx < 0 || fy < 0 || fx >= w || fy >= h { continue; } let f = &mut self.fl[(fy * w + fx) as usize]; let a = per[f.color as usize]; if a <= 0.0 { continue; } Self::grow(f, t, k); let use_ = (a * drain).max(1e-9); let share = (f.h / use_).min(1.0); f.h -= use_ * share; let v = a * f.tier as f64 * share; out[f.color as usize] += v; if goo { let g = self.goo[(fy * w + fx) as usize]; if g > t { under += v * ((g - t) / self.c.k.goo_life).min(1.0); } } }
        self.goo_s = if under > 0.0 { under / (out[0] + out[1] + out[2]) } else { 0.0 }; out
    }
    fn refill(&mut self, x: f64, y: f64, n: usize, share: f64) { let (cx, cy) = ((x / T_STUD) as i32, (y / T_STUD) as i32); let (w, h) = (self.c.fw as i32, self.c.fh as i32); let (t, k) = (self.t, &self.c.k); for &(dx, dy) in &self.area[..n.min(self.area.len())] { let (fx, fy) = (cx + dx, cy + dy); if fx < 0 || fy < 0 || fx >= w || fy >= h { continue; } let f = &mut self.fl[(fy * w + fx) as usize]; Self::grow(f, t, k); f.h = (f.h + f.full * share).min(f.full); } }
    fn pollinate(&mut self, i: usize) { let (t, k) = (self.t, &self.c.k); let f = &mut self.fl[i]; Self::grow(f, t, k); if (f.tier as f64) < k.max_tier { f.tier += 1; } f.full = Self::full(f.tier, k); f.h = f.full; f.until = t + k.polltime; }
    fn pollinate_at(&mut self, x: f64, y: f64) { let (x, y) = self.clamp(x, y); let i = (y / T_STUD) as usize * self.c.fw + (x / T_STUD) as usize; let n = self.fl.len(); self.pollinate(i.min(n - 1)); }
    // ---------- pollen ----------
    /// Books pollen: critical hit, instant conversion, then balloon above, then bag.
    fn gain(&mut self, x: f64, y: f64, p: [f64; 3], mult: f64, src: Src, slot: u8, inst: f64, uniq: f64, crit: f64) {
        if p[0] + p[1] + p[2] <= 0.0 { return; }
        let (mult, inst, uniq) = (mult * self.dup.0, inst + self.dup.1, uniq + self.dup.2); let n = self.cur(); let mut c = 1.0; self.crits.1 += 1.0; let pc = n.crit + crit; if pc > 0.0 && self.r.chance(pc) { c = n.crit_m; self.crits.0 += 1.0; if n.sup > 0.0 && self.r.chance(n.sup) { c *= n.sup_m; } }
        if src == Src::Bubble && self.c.k.crit_bubbles < 0.5 { c = 1.0; }
        // Regular instant conversion comes first. Then a balloon overhead takes pollen. Unique instant conversion only helps what is left for the bag.
        let red = n.dark > 0.0 && matches!(src, Src::Flame | Src::RedBomb | Src::Target | Src::Pulse);
        // goo under the pollen: extra honey that grows with the puddle, and goo conversion for the pollen itself
        let gs = std::mem::take(&mut self.goo_s); let inst = if gs > 0.0 { inst + gs * self.goo_conv() } else { inst };
        let u = (n.uniq + uniq).min(1.0); let first = self.c.k.uniq_first >= 0.5; let (mut tot, mut ins) = (0.0, 0.0);
        for i in 0..3 { if p[i] > 0.0 { let a = p[i] * n.col[i] * mult * c; tot += a; let r = (n.inst[i] + inst + if i == 0 && red { n.dark } else { 0.0 }).min(1.0); ins += a * if first { 1.0 - (1.0 - r) * (1.0 - u) } else { r }; } }
        if self.on() { self.res.pollen_by_source[src as usize] += tot; if slot < 50 { self.res.pollen_by_slot[slot as usize] += tot; } self.acc[20] += tot; }
        if gs > 0.0 { let v = tot * gs * (self.goo_n / self.c.k.goo_size).sqrt() * self.goo_m(); self.honey[1] += v; if self.on() { self.acc[28] += v; } if self.gs_end > self.t { self.gs_got += v; } }
        self.l.made += tot; let mut rest = tot - ins;
        if rest > 0.0 {
            // where balloons overlap, the one with the least pollen takes it; what does not fit goes to the next one
            let mut left = rest;
            while left > 0.0 { let mut best: Option<usize> = None; let mut low = f64::INFINITY; for (i, s) in self.bal.v.iter().enumerate() { if let Some(b) = &s.1 { if b.pollen < low && b.pollen < b.cap && (b.x - x).powi(2) + (b.y - y).powi(2) <= b.r * b.r { low = b.pollen; best = Some(i); } } }
                let Some(b) = best.and_then(|i| self.bal.v[i].1.as_mut()) else { break }; let a = left.min(b.cap - b.pollen); b.pollen += a; left -= a; if left < 1e-9 * a { left = 0.0; } }
            if self.c.k.divert >= 0.5 { rest = left; }
            if !first { let a = rest * u; ins += a; rest -= a; }
            let a = rest.min((n.cap - self.bag).max(0.0)); self.bag += a; self.l.lost_bag_full += rest - a; if self.on() { self.over += rest - a; }
        }
        self.l.instant += ins; self.honey[1] += ins * self.m(S::HoneyPerPollen) * self.m(S::HoneyInstant);
    }
    /// Converts from the bag right away and turns it into honey (stars, shurikens, Diamond Drain).
    fn drain_bag(&mut self, amount: f64) { let a = amount.min(self.bag); self.bag -= a; self.l.from_bag_early += a; self.honey[1] += a * self.m(S::HoneyPerPollen) * self.m(S::HoneyInstant); }
    fn gummy_white(&self) -> f64 { let k = &self.c.k; let s = |n: f64, end: f64| if end > self.t && n > 0.0 { 1.0 + k.gb_white * (n / k.gb_full).min(1.0) } else { 1.0 }; s(self.gb_n, self.gb_end) * s(self.gc_n, self.gc_end) * self.gummy_star() }
    fn gummy_star(&self) -> f64 { if self.gs_end > self.t { 1.0 + (self.c.k.gs_top - 1.0) * (self.gs_t / self.c.k.gs_grow).min(1.0) } else { 1.0 } }
    fn goo_conv(&self) -> f64 { self.a(S::InstantGoo) + if self.stacks(Bf::Morph) > 0.0 { 1.0 } else { 0.0 } + if self.gs_end > self.t { 0.1 } else { 0.0 } }
    fn goo_m(&self) -> f64 { let k = &self.c.k; (self.m(S::Goo) + if self.stacks(Bf::Morph) > 0.0 { 0.75 } else { 0.0 }) * if self.gc_end > self.t { 1.0 + (k.gc_goo - 1.0) * (self.gc_n / k.gb_full).min(1.0) } else { 1.0 } * self.gummy_star() }
    fn goo_on(&mut self, x: f64, y: f64, n: usize) { if self.goo.is_empty() { self.goo = vec![0.0; self.fl.len()]; } let (cx, cy) = ((x / T_STUD) as i32, (y / T_STUD) as i32); let (w, h) = (self.c.fw as i32, self.c.fh as i32); let end = self.t + self.c.k.goo_life; let was = self.t; for &(dx, dy) in &self.area[..n.min(self.area.len())] { let (fx, fy) = (cx + dx, cy + dy); if fx < 0 || fy < 0 || fx >= w || fy >= h { continue; } let g = &mut self.goo[(fy * w + fx) as usize]; if *g <= was { self.goo_n += 1.0; } *g = g.max(end); } }
    /// Goo, the Gummyballer and the Gummy Star, once a second in the field.
    fn gummy(&mut self) {
        let c = self.c; let k = &c.k; let t = self.t; let p = self.pos();
        if c.goo_trail { self.goo_on(p.0, p.1, k.goo_trail as usize); }
        if c.prof.mac.gumdrops && t >= self.gd_next { self.gd_next = t + k.gd_every; self.goo_on(p.0, p.1, k.gd_n as usize); if c.gummy_star && self.gs_cd <= t { self.gs_ct += 1.0; if self.gs_ct >= k.gs_need || self.r.chance(k.gs_p) { self.gs_ct = 0.0; self.gs_cd = t + k.gs_dur + k.gs_cd; self.gs_end = t + k.gs_dur; self.gs_t = 0.0; self.gs_got = 0.0; self.dirty = true; if self.on() { self.acc[30] += 1.0; } self.at(self.gs_end, Ev::GummyEnd); self.note("gummy_star", || "Gummy Star started".into()); } } }
        if self.goo_n > 0.0 { self.goo_n = self.goo.iter().filter(|g| **g > t).count() as f64; if self.gs_end > t { self.gs_t += 1.0; self.dirty = true; } }
        if c.passives.gummy_morph && self.stacks(Bf::Morph) > 0.0 { let e = t + 1.5; if self.goo.is_empty() { self.goo = vec![0.0; self.fl.len()]; } for g in self.goo.iter_mut() { *g = g.max(e); } self.goo_n = self.goo.len() as f64; }
        if self.gb_ball.4 > t { self.bounce(); }
    }
    /// A Gummyball moves in straight lines and turns back at the edges. Everything it passes adds to the combo.
    fn bounce(&mut self) {
        let c = self.c; let k = &c.k; let (mut x, mut y, mut vx, mut vy, end) = self.gb_ball; let (w, h) = (c.fw as f64 * T_STUD, c.fh as f64 * T_STUD); let r2 = k.gb_r * k.gb_r; let mut n = 0.0;
        for _ in 0..8 { x += vx / 8.0; y += vy / 8.0; if x < 1.0 || x > w - 1.0 { vx = -vx; x = x.clamp(1.0, w - 1.0); n += 2.0; } if y < 1.0 || y > h - 1.0 { vy = -vy; y = y.clamp(1.0, h - 1.0); n += 2.0; } self.goo_on(x, y, 5);
            for m in self.marks.iter_mut() { let i = (m.x - x).powi(2) + (m.y - y).powi(2) <= r2; if i && !m.under { n += if m.kind == 2 { 30.0 } else { 8.0 }; } m.under = i; }
            for (i, g) in self.tok.ids() { if self.tok.get(i, g).map_or(false, |q| (q.x - x).powi(2) + (q.y - y).powi(2) <= r2) { if let Some(q) = self.tok.take(i, g) { n += 1.0; self.collect(q); } } } }
        let p = self.take(x, y, c.tool.flowers, c.tool.per, 1.0); let v = self.m(S::Tool); self.gain(x, y, p, v, Src::Tool, 255, 0.0, 0.0, 0.0);
        if n > 0.0 { if self.gc_end <= self.t { self.gc_n = 0.0; } self.gc_n = (self.gc_n + n).min(k.gb_full); self.gc_end = self.t + k.gc_dur; self.dirty = true; } self.gb_ball = (x, y, vx, vy, end);
    }
    /// A swing of the Gummyballer takes the goo under it.
    fn soak(&mut self, x: f64, y: f64) {
        let k = &self.c.k; if self.goo_n <= 0.0 { return; } let t = self.t; if self.gb_end <= t { self.gb_n = 0.0; } let (cx, cy) = ((x / T_STUD) as i32, (y / T_STUD) as i32); let (w, h) = (self.c.fw as i32, self.c.fh as i32); let mut n = 0.0;
        for &(dx, dy) in &self.area[..self.c.tool.flowers.min(self.area.len())] { let (fx, fy) = (cx + dx, cy + dy); if fx < 0 || fy < 0 || fx >= w || fy >= h { continue; } let g = &mut self.goo[(fy * w + fx) as usize]; if *g > t { n += k.gb_per * ((*g - t) / k.goo_life).min(1.0); *g = 0.0; self.goo_n -= 1.0; } }
        if n > 0.0 { self.gb_n += n; self.gb_end = t + k.gb_dur; self.dirty = true; if self.gb_n >= k.gb_full && self.gb_ball.4 <= t { self.gb_n = 0.0; let a = self.r.f() * std::f64::consts::TAU; self.gb_ball = (x, y, a.cos() * k.gb_speed, a.sin() * k.gb_speed, t + k.gb_life); if self.on() { self.acc[29] += 1.0; } self.note("gummyball", || "Gummyball launched".into()); } }
    }
    fn token_honey(&mut self, h: f64) { let v = h * self.m(S::HoneyTokens) * self.m(S::HoneyPerPollen) * (1.0 + 2.0 * self.c.k.aura * self.aura.min(self.c.k.aura_max) * 0.5); self.honey[2] += v; }
    // ---------- bees ----------
    fn depart(&mut self, b: usize) { let p = self.pos(); let d = self.r.disc(self.c.k.gather_radius); let (x, y) = self.clamp(p.0 + d.0, p.1 + d.1); let be = &self.c.bees[b]; let v = be.speed * (1.0 + self.c.k.puppy_speed * self.stacks(Bf::Puppy)) * if self.ex[Bf::Surge as usize] > self.t { 1.5 } else { 1.0 }; let t = ((x - self.bx[b]).powi(2) + (y - self.by[b]).powi(2)).sqrt() / v.max(1.0); self.bx[b] = x; self.by[b] = y; let e = self.epoch; self.at(self.t + t.max(0.05), Ev::BeeArrive(b as u8, e)); }
    /// Token rule from the datamine sheet: once the cooldown is over, every pause rolls the chance; a miss waits for the retry time; one success makes a token.
    fn arrive(&mut self, b: usize) {
        let c = self.c; let be = &c.bees[b]; let mut hits = [0usize; 7]; let mut n = 0;
        for (i, a) in be.abil.iter().enumerate().take(7) { if self.ready[b][i] <= self.t { if self.r.chance(a.chance) { hits[n] = i; n += 1; } else { self.ready[b][i] = self.t + a.retry; } } }
        if n > 0 { let i = hits[self.r.below(n)]; let a = be.abil[i]; self.ready[b][i] = self.t + a.cd; let (x, y) = (self.bx[b], self.by[b]);
            if c.epic_auto && be.rarity == 2 && a.kind != A::Inspire { self.lob(a.kind, be.level as u8, be.gifted, be.slot as u8, x, y); } else { self.token(a.kind, be.level as u8, be.gifted, be.slot as u8, x, y, a.life); }
            let mut p = c.any_copy; if be.rarity == 4 { p += c.mythic_copy; } if p > 0.0 && self.r.chance(p) { self.lob(a.kind, be.level as u8, be.gifted, be.slot as u8, x, y); } }
        let e = self.epoch; self.at(self.t + be.gather_time, Ev::BeeGather(b as u8, e));
    }
    fn gather(&mut self, b: usize) {
        let c = self.c; let k = &c.k; let be = &c.bees[b]; let (x, y) = (self.bx[b], self.by[b]); let slot = be.slot as u8; let mother = self.bears[4] > self.t;
        let n = if be.fuzzy { if be.gifted { 9 } else { 5 } } else { 1 }; let mut per = [1.0; 3]; per[be.color] *= k.match_color;
        let p = self.take(x, y, n, per, 10.0); let mut mult = be.gather * self.m(S::Gather) * (1.0 + k.puppy_gather * self.stacks(Bf::Puppy)); if mother { mult *= 1.5; } if c.passives.gummy_morph && self.stacks(Bf::Morph) > 0.0 && c.gummy == Some(be.species) { mult *= k.gm_gather; }
        self.gain(x, y, p, mult, Src::Gather, slot, be.own_instant + self.a(S::InstantGather), 0.0, be.crit);
        if be.fuzzy && self.r.chance(k.fuzz_p) { let d = self.r.disc(8.0); self.pollinate_at(x + d.0, y + d.1); }
        if be.bubble > 0.0 && self.r.chance(be.bubble) { self.bubble(x, y, be.level as u8, false, slot); }
        if be.flame > 0.0 && self.r.chance(be.flame) { self.flames(x, y, 1, slot); }
        for i in 0..be.triggers.len() { let (a, p, n) = be.triggers[i]; if self.r.chance(p) { for _ in 0..n { self.combo_ev[299] += 1.0; self.act(a, be.level as u8, be.gifted, slot, x, y); } } }
        self.en[b] -= k.e_gather; let e = self.epoch;
        if self.en[b] <= 0.0 { self.asleep[b] = true; self.at(self.t + k.sleep_trip + k.sleep * be.nap, Ev::BeeGo(b as u8, e)); } else { self.depart(b); }
    }
    // ---------- things on the field ----------
    fn token(&mut self, kind: A, level: u8, gifted: bool, slot: u8, x: f64, y: f64, life: f64) {
        if self.on() { self.spawned[kind as usize] += 1.0; }
        let (i, g) = self.tok.put(Token { kind, level, gifted, slot, x, y, dupe: false }); let act = self.c.prof.mac.active_collect;
        let when = if act > 0.0 && self.r.chance(act) { Some(self.t + life * self.r.range(0.1, 0.6)) } else if self.c.k.tok_miss > 0.0 && self.r.chance(self.c.k.tok_miss) { None } else { self.reach(x, y, self.c.k.pickup, life) };
        match when { Some(t) => self.at(t, Ev::Token(i, g)), None => self.at(self.t + life, Ev::TokenEnd(i, g)) }
    }
    fn bubble(&mut self, x: f64, y: f64, level: u8, gold: bool, slot: u8) {
        let (x, y) = self.clamp(x, y); let gold = gold || self.bal.iter().any(|b| b.gold && (b.x - x).powi(2) + (b.y - y).powi(2) <= b.r * b.r); let life = self.c.k.bub_life * self.m(S::BubbleLife); let (i, g) = self.bub.put(Bub { x, y, level, gold, slot });
        match self.reach(x, y, self.c.k.bub_touch, life) { Some(t) => self.at(t, Ev::Bubble(i, g)), None => self.at(self.t + life, Ev::BubbleEnd(i, g)) }
    }
    fn pop(&mut self, b: Bub, shuriken: bool) {
        let c = self.c; let k = &c.k; self.cur(); let fb = &c.prof.field_boost; let fs = if self.boosted(self.t) { fb.stacks } else { 0.0 };
        let mut m = (1.0 + k.bub_gift * c.gifted_blue as f64) * (1.0 + k.bub_lvl * b.level as f64) * self.m(S::Bubble); if b.gold { m *= self.m(S::GoldBubble) * (1.0 + k.bub_gold * fs); }
        let p = self.take(b.x, b.y, k.bub_n as usize, [k.bub_r, k.bub_w, k.bub_b], 1.0); self.gain(b.x, b.y, p, m, Src::Bubble, b.slot, if b.gold { 1.0 } else { 0.0 }, 0.0, 0.0); self.refill(b.x, b.y, k.bub_n as usize, k.bub_regrow);
        if self.pop_end > self.t { self.pop_n += if b.gold { 1.5 } else { 1.0 }; self.add_bloat(if b.gold { k.bt_gold } else { k.bt_pop }); self.dirty = true; }
        if self.on() { self.acc[21] += 1.0; if b.gold { self.acc[22] += 1.0; } }
        self.fire(On::BubblePop, b.level, false, b.slot, b.x, b.y); if b.gold { self.fire(On::GoldPop, b.level, true, b.slot, b.x, b.y); } if shuriken { self.fire(On::ShurikenPop, b.level, false, b.slot, b.x, b.y); }
    }
    fn hop(&mut self, i: u16, g: u32) {
        let k = &self.c.k; let Some(f) = self.frog.get(i, g).copied() else { return };
        if self.t >= f.end { self.frog.take(i, g); self.fire(On::FrogDespawn, f.level, f.gifted, f.slot, f.x, f.y); if f.gifted { self.fire(On::GiftedFrogDespawn, f.level, true, f.slot, f.x, f.y); } return; }
        let d = self.r.disc(k.frog_studs); let p = self.pos(); let (x, y) = self.clamp(f.x + d.0 + (p.0 - f.x) * 0.15, f.y + d.1 + (p.1 - f.y) * 0.15); if let Some(q) = self.frog.get_mut(i, g) { q.x = x; q.y = y; }
        self.bubble(x, y, f.level, f.gifted, f.slot);
        for (ti, tg) in self.tok.ids() { let near = self.tok.get(ti, tg).map(|t| (t.x - x).powi(2) + (t.y - y).powi(2) <= k.frog_reach * k.frog_reach).unwrap_or(false); if near { if let Some(t) = self.tok.take(ti, tg) { self.bubble(t.x, t.y, f.level, f.gifted, f.slot); self.collect(t); } } }
        let t = (self.t + k.frog_hop * self.r.range(0.7, 1.3)).min(f.end); self.at(t, Ev::Frog(i, g));
    }
    fn balloon(&mut self, level: u8, gifted: bool, slot: u8, sure: bool) {
        let k = &self.c.k; let cap = self.cur().cap; let boosted = self.c.prof.field_boost.stacks > 0.0; let p = (k.gold + k.gold_l * level as f64) * if boosted { 2.0 } else { 1.0 }; let gold = sure || (gifted && self.r.chance(p));
        let at = self.pos(); let d = self.r.disc(k.bal_spread); let (x, y) = self.clamp(at.0 + d.0, at.1 + d.1); let a = self.r.f() * std::f64::consts::TAU;
        let (i, g) = self.bal.put(Bal { x, y, vx: a.cos() * k.bal_drift, vy: a.sin() * k.bal_drift, r: if gold { k.bal_gr } else { k.bal_r }, cap: cap * if gold { k.bal_gold } else { k.bal_blue } * (1.0 + k.bal_lvl * level as f64), pollen: 0.0, inflations: 0, slot, gold });
        self.at(self.t + k.bal_life + k.bal_life_l * level as f64, Ev::Balloon(i, g));
    }
    fn flame_life(&self) -> f64 { self.c.k.fl_life * self.m(S::FlameLife) * if self.stacks(Bf::Fuel) > 0.0 { self.c.k.ff_life } else { 1.0 } }
    /// Oil from Flame Fuel: every flame that starts, dark ones too, converts from the bag.
    fn oil(&mut self) { if self.stacks(Bf::Fuel) > 0.0 { self.drain_bag(self.c.k.ff_flat + self.c.k.ff_share * self.c.convert_total); } }
    fn flames(&mut self, x: f64, y: f64, n: usize, slot: u8) { let life = self.flame_life(); for _ in 0..n { self.fires.push(Fire { x, y, from: self.t, end: self.t + life, dark: false, slot }); self.oil(); } }
    /// Books what a flame collected since it started or last changed. A flame that burnt out stops at its end.
    fn burn(&mut self, f: Fire) { let k = &self.c.k; let s = self.t.min(f.end) - f.from; if s <= 0.0 { return; } let ic = self.a(S::InstantFlame) + if self.sc_end > self.t { k.sc_ic } else { 0.0 }; let p = self.take(f.x, f.y, if f.dark { k.df_n } else { k.fl_n } as usize, [4.0, 2.0, 1.0], s); let m = s * self.c.flame_bees * self.m(S::Flame) * if f.dark { self.m(S::DarkFlame) } else { 1.0 }; self.gain(f.x, f.y, p, m, Src::Flame, f.slot, ic, 0.0, 0.0); }
    /// The Dark Scythe turns the flames it hits into dark flames with a fresh lifetime.
    fn darken(&mut self, x: f64, y: f64) { if self.fires.is_empty() { return; } let r2 = self.c.tool.flowers as f64 / std::f64::consts::PI * T_STUD * T_STUD; let life = self.flame_life(); for i in 0..self.fires.len() { let f = self.fires[i]; if f.dark || f.end <= self.t || (f.x - x).powi(2) + (f.y - y).powi(2) > r2 { continue; } self.burn(f); self.fires[i] = Fire { from: self.t, end: self.t + life, dark: true, ..f }; self.oil(); self.fire(On::DarkFlame, 14, false, f.slot, f.x, f.y); } self.count_dark(); }
    fn count_dark(&mut self) { let n = self.fires.iter().filter(|f| f.dark).count() as f64; if n != self.dark_n { self.dark_n = n; self.dirty = true; } }
    /// Ends the flames that burnt out, or all of them when you leave.
    fn burn_out(&mut self, all: bool) { let t = self.t; let mut i = 0; while i < self.fires.len() { if all || self.fires[i].end <= t { let f = self.fires.swap_remove(i); self.burn(f); } else { i += 1; } } self.count_dark(); }
    fn grab_all(&mut self) { for (i, g) in self.tok.ids() { if let Some(q) = self.tok.take(i, g) { self.collect(q); } } }
    /// Target Practice: three targets in a line. What you touch before the shots decides everything; by hand you choose, with a macro your path does.
    fn targets(&mut self, level: u8, gifted: bool, slot: u8) {
        let k = &self.c.k; let p = self.pos(); let mut at = [(0.0, 0.0); 3]; let a = self.r.f() * std::f64::consts::TAU; for (i, q) in at.iter_mut().enumerate() { let d = 18.0 * (i as f64 - 1.0); *q = self.clamp(p.0 + d * a.cos(), p.1 + d * a.sin()); }
        let hand = self.c.prof.mac.by_hand() && self.r.chance(k.h_targets);
        let hit = if hand { if self.stacks(Bf::Precision) < self.c.buff_max[Bf::Precision as usize] || self.ex[Bf::Precision as usize] < self.t + 25.0 { [true; 3] } else if gifted && (self.marks.iter().filter(|m| m.kind == 2 && m.end > self.t + 6.0).count() as f64) < self.c.mark_max { [false, false, true] } else { [true, false, false] } } else { let mut h = [false; 3]; for i in 0..3 { h[i] = self.reach(at[i].0, at[i].1, k.tg_r, k.tg_wait).is_some(); } h };
        self.shots.push_back(Shots { at, hit, level, gifted, slot }); self.at(self.t + k.tg_wait, Ev::Delayed(A::TargetPractice, level, gifted, slot, 0.0, 0.0));
    }
    fn shots(&mut self) {
        let Some(s) = self.shots.pop_front() else { return }; if self.ph != Ph::Field { return; } let c = self.c; let k = &c.k; let lv = s.level as f64; let life = 4.0 * self.m(S::TokenLife); let h = (self.heat / k.heat_full).min(1.0); let me = c.bees.iter().find(|b| b.slot == s.slot as usize); let attack = me.map_or(c.precise_attack, |b| b.attack) + self.stacks(Bf::Rage); let me_convert = me.map_or(0.0, |b| b.convert);
        for i in 0..3 { let (x, y) = s.at[i]; if !s.hit[i] { self.token(A::RedBoost, s.level, s.gifted, s.slot, x, y, life); continue; }
            let p = self.take(x, y, 29, [1.0; 3], 10.0); let m = 2.0 * attack * (1.0 + 0.25 * h) * (1.0 + k.tg_lvl * lv) * (1.0 + 3.0 * h) * self.m(S::Ability) * self.pm(s.slot); self.gain(x, y, p, m, Src::Target, s.slot, 0.5 * h, 0.0, 0.0); self.token(A::Focus, s.level, s.gifted, s.slot, x, y, life); }
        if s.hit == [true; 3] { self.add(Bf::Precision, None); self.grab_all(); }
        if s.gifted && s.hit == [false, false, true] { let (x, y) = s.at[2]; let stay = self.stay(); self.marks.push(Mk { x, y, r: 18.0, end: self.t + (12.0 + 0.5 * lv) * self.m(S::MarkLife), kind: 2, stay, surges: 0, under: false }); }
        // being shot yourself: all Flame Heat turns pollen from the bag into honey, half of it as tokens around you
        let hand = c.prof.mac.by_hand(); let there = if hand { self.sc_end <= self.t && self.bag > 0.3 * self.cur().cap && s.hit.contains(&true) && self.r.chance(k.h_targets) } else { let p = self.pos(); (0..3).any(|i| s.hit[i] && (s.at[i].0 - p.0).powi(2) + (s.at[i].1 - p.1).powi(2) <= k.tg_r * k.tg_r) };
        if there { let fs = self.field_stacks().min(4.0); let a = ((0.5 * c.convert_total + 10.0 * me_convert * c.mods.m(S::ConvertRate)) * (1.0 + 9.0 * h) * (1.0 + 0.5 * fs)).min(self.bag); self.heat = 0.0; self.dirty = true; self.drain_bag(a * 0.5); self.bag -= a * 0.5; self.l.from_bag_early += a * 0.5; self.token_honey(a * 0.5); if s.hit != [true; 3] { self.grab_all(); } }
    }
    fn stay(&mut self) -> bool { self.c.prof.mac.by_hand() && self.r.chance(self.c.k.h_marks) }
    fn boosted(&self, t: f64) -> bool { let fb = &self.c.prof.field_boost; fb.stacks > 0.0 && ((t + self.shift) / 60.0) % fb.every_minutes.max(1.0) < fb.minutes }
    fn field_stacks(&self) -> f64 { let fb = &self.c.prof.field_boost; if self.boosted(self.t) { fb.stacks } else { 0.0 } }
    // ---------- collecting tokens ----------
    fn collect(&mut self, t: Token) { if self.on() { self.caught[t.kind as usize] += 1.0; } self.count(t.kind); let was = self.dup; self.dup = if t.dupe { self.dupe_power() } else { (1.0, 0.0, 0.0) }; self.activate(t.kind, t.level, t.gifted, t.slot, t.x, t.y, false); self.dup = was; if !t.dupe { self.dupe(t); } }
    /// How strongly the field is corrupted right now, if it is.
    fn corruption(&self) -> Option<f64> { (self.glitch_end > self.t).then_some(self.c.corrupt) }
    fn dupe_power(&self) -> (f64, f64, f64) { let k = &self.c.k; let (m, i) = self.corruption().map_or((1.0, 0.0), |c| (k.cor_m + (k.cor_m_top - k.cor_m) * c, k.cor_i + (k.cor_i_top - k.cor_i) * c)); (m * self.m(S::DupePollen), i, self.a(S::InstantDupe)) }
    /// A collected ability token may leave a copy. You stand under a copy to set it off; copies do not copy again.
    fn dupe(&mut self, t: Token) {
        let k = &self.c.k; let p = self.a(S::DupeChance) + self.corruption().map_or(0.0, |c| k.cor_p + (k.cor_p_top - k.cor_p) * c); if p <= 0.0 || self.ph != Ph::Field || t.kind == A::Inspire || !self.r.chance(p) { return; }
        let d = self.r.disc(10.0); let (x, y) = self.clamp(t.x + d.0, t.y + d.1); let base = self.c.bees.iter().find(|b| b.slot == t.slot as usize).and_then(|b| b.abil.iter().find(|a| a.kind == t.kind)).map_or(8.0, |a| a.life); let l = base * self.c.k.dupe_life * self.m(S::DupeLife);
        let (i, g) = self.tok.put(Token { x, y, dupe: true, ..t }); let act = self.c.prof.mac.active_collect; let hit = if act > 0.0 && self.r.chance(act) { Some(self.t + l * self.r.range(0.1, 0.6)) } else if self.c.k.tok_miss > 0.0 && self.r.chance(self.c.k.tok_miss) { None } else { self.reach(x, y, self.c.k.pickup, l) };
        match hit { Some(t) => self.at(t, Ev::Token(i, g)), None => self.at(self.t + l, Ev::TokenEnd(i, g)) }
    }
    /// A Smile Token: sets off every duplicated token on the field and collects pollen with the Digital Bee's gather amount.
    fn smile(&mut self, x: f64, y: f64) {
        let Some(b) = self.c.digital else { return }; let c = self.c; let (gather, slot) = (c.bees[b].gather, c.bees[b].slot as u8); let mut n = 0.0; for (i, g) in self.tok.ids() { if self.tok.get(i, g).map_or(false, |q| q.dupe) { if let Some(q) = self.tok.take(i, g) { n += 1.0; self.collect(q); } } }
        let p = self.take(x, y, c.k.sm_n as usize, [1.0; 3], 10.0); let m = 0.5 * gather * 2.0 * (1.0 + 0.5 * n) * self.m(S::Ability); self.gain(x, y, p, m, Src::Other, slot, 0.5, 0.0, 0.0);
    }
    /// By hand with a full bag: is a trip to the hive worth more than what you make by staying? Compared with your honey over the last seconds.
    fn stay_full(&mut self) -> bool {
        let c = self.c; let mc = &c.prof.mac; if !mc.by_hand() { return false; } if self.sc_end > self.t || (self.seen.len() as f64) < c.k.h_window { return true; }
        let rate = (self.honey.iter().sum::<f64>() - self.seen[0]) / self.seen.len() as f64; let trip = self.bag * self.m(S::HoneyHive) * self.m(S::HoneyPerPollen) * (1.0 + c.k.bl_honey * self.bless) * (1.0 + c.shimmer_bag); let secs = mc.to_hive_s + mc.to_field_s + c.k.conv_start + self.bag / c.convert_bag_s.max(1.0); rate >= trip / secs.max(1.0)
    }
    /// Passive counters. A counter stands still while its passive is on cooldown.
    fn count(&mut self, a: A) {
        let c = self.c; let k = &c.k; let t = self.t; let p = c.passives; let boost = a.is_boost();
        if p.pop_star && boost && self.pop_cd <= t { self.cp += 1.0; if self.cp >= k.ps_need { self.cp = 0.0; self.pop_cd = t + k.ps_cd; self.pop_end = t + k.ps_dur; self.pop_n = 0.0; self.add_bloat(k.bt_start); self.dirty = true; self.at(t + k.ps_dur, Ev::PopEnd); self.note("pop_star", || "Pop Star started".into()); } }
        if p.scorch && (a == A::RedBoost || boost && k.sc_any >= 0.5) && self.sc_cd <= t { self.sc_ct += 1.0; if self.sc_ct >= k.sc_need { self.sc_ct = 0.0; self.sc_cd = t + k.sc_cd; self.sc_end = t + k.sc_dur; self.sc_n = 0.0; self.dirty = true; self.at(t + k.sc_dur, Ev::ScorchEnd); if self.on() { self.acc[24] += 1.0; } self.note("scorch", || "Scorching Star started".into()); } }
        if p.x_flame && a.is_battle() && self.xf_cd <= t { self.xf_ct += 1.0; if self.xf_ct >= k.xf_need { self.xf_ct = 0.0; self.xf_cd = t + k.xf_cd; let q = self.pos(); self.note("x_flame", || "X-Flame".into()); self.flames(q.0, q.1, 1, 255); for i in 1..=7 { let d = i as f64 * T_STUD; for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { let (x, y) = self.clamp(q.0 + sx * d, q.1 + sy * d); self.flames(x, y, 1, 255); } } } }
        if p.ignite && a.is_red() { self.ig_ct += 1.0; if self.ig_ct >= k.ig_need { self.ig_ct = 0.0; let q = self.pos(); for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { let (x, y) = self.clamp(q.0 + dx * T_STUD * 2.0, q.1 + dy * T_STUD * 2.0); self.flames(x, y, 1, 255); } } }
        if p.coin_scatter && a.is_mark() && self.coin_cd <= t { self.coin_ct += 1.0; if self.coin_ct >= k.cs_need { self.coin_ct = 0.0; self.coin_cd = t + k.cs_cd; let share = self.pick_up(24); let x = (k.cs_share * c.convert_total).min(self.bag); self.bag -= x; self.l.from_bag_early += x; self.token_honey(x * share); } }
        if p.gummy_morph && matches!(a, A::Glob | A::Gumdrop) { self.gm_ct += 1.0; if self.gm_ct >= k.gm_need { self.gm_ct = 0.0; self.add(Bf::Morph, None); self.note("gummy_morph", || "Gummy Morph".into()); } }
        if p.star_shower && (boost || a.is_mark()) && self.star_cd <= t { self.cs += 1.0; if self.cs >= k.st_need { self.cs = 0.0; self.star_cd = t + k.st_cd; self.note("star", || "Star Shower".into()); for _ in 0..k.st_n as usize { self.shoot(k.st_spread, false, 0); } } }
        if p.storm && boost && self.storm_cd <= t { self.cbo += 1.0; if self.cbo >= k.sm_need { self.cbo = 0.0; self.storm_cd = t + k.sm_cd; self.shuriken_hits(k.sm_hits); let p = self.pos(); for _ in 0..6 { let a = self.r.f() * std::f64::consts::TAU; self.line_pop(p, a); } } }
        if p.drain && matches!(a, A::BlueBomb | A::BlueBombPlus | A::BlueBoost | A::SummonFrog | A::Inflate | A::Party | A::BluePulse | A::BlueSync) && self.drain_cd <= t { self.cd += 1.0; if self.cd >= k.dr_need { self.cd = 0.0; self.drain_cd = t + k.dr_cd; self.note("drain", || "Diamond Drain".into());
            self.drain_bag((k.dr_flat + c.convert_total) * (1.0 + k.dr_blue * c.blue_bees as f64 + k.dr_gift * c.gifted_blue as f64)); let q = self.pos(); let blue: Vec<usize> = (0..self.fl.len()).filter(|i| self.fl[*i].color == 2).collect(); if !blue.is_empty() { for _ in 0..(10 + 3 * c.blue_bees) { let i = blue[self.r.below(blue.len())]; self.pollinate(i); } } self.fire(On::Drain, 14, true, 255, q.0, q.1); } }
        if p.bubble_bombs && a.is_bomb() && self.bomb_cd <= t { self.cb += 1.0; if self.cb >= k.bb_need { self.cb = 0.0; self.bomb_cd = t + k.bb_cd; let q = self.pos(); for _ in 0..k.bb_n as usize { let d = self.r.disc(k.gather_radius); self.bubble(q.0 + d.0, q.1 + d.1, 10, false, 255); } } }
    }
    /// The share of n tokens thrown over the field that you pick up within a minute.
    fn pick_up(&mut self, n: usize) -> f64 { let act = self.c.prof.mac.active_collect; let mut got = 0; for _ in 0..n { let (x, y) = (self.r.f() * self.c.fw as f64 * T_STUD, self.r.f() * self.c.fh as f64 * T_STUD); if act > 0.0 && self.r.chance(act) || self.reach(x, y, self.c.k.pickup, 60.0).is_some() { got += 1; } } got as f64 / n as f64 }
    fn shuriken_hits(&mut self, n: f64) { let c = self.c; let k = &c.k; let avg = c.convert_total / c.bees.len().max(1) as f64; self.drain_bag(n * (k.sh_flat + k.sh_share * avg)); }
    fn line_pop(&mut self, p: (f64, f64), a: f64) { let k = &self.c.k; let (dx, dy) = (a.cos(), a.sin()); for (i, g) in self.bub.ids() { if let Some(b) = self.bub.get(i, g) { let (x, y) = (b.x - p.0, b.y - p.1); let f = x * dx + y * dy; if f > 0.0 && f < k.sh_range && (x * dy - y * dx).abs() < k.bub_touch { if let Some(b) = self.bub.take(i, g) { self.pop(b, true); } } } } }
    /// Drops a star or coconut. Caught if you are within reach when it lands.
    fn shoot(&mut self, spread: f64, coco: bool, combo: usize) { let k = &self.c.k; let p = self.pos(); let d = self.r.disc(spread); let (x, y) = self.clamp(p.0 + d.0, p.1 + d.1); let land = self.t + k.st_fall * self.r.range(0.7, 1.3); let q = self.c.path[self.idx(self.ps + self.pv * (land - self.pt))]; let r = if coco { k.co_r } else { k.st_r }; let act = self.c.prof.mac.active_collect; let hit = (q.0 - x).powi(2) + (q.1 - y).powi(2) <= r * r || (act > 0.0 && self.r.chance(act)); if !coco { self.stars.push((x, y, land)); } let _ = combo; self.at(land, Ev::Star(x as f32, y as f32, hit, coco)); }
    fn star(&mut self, x: f64, y: f64, caught: bool, coco: bool) {
        if self.ph != Ph::Field { return; } let c = self.c; let k = &c.k; let t = self.t; self.stars.retain(|s| s.2 > t + 0.01);
        if coco { if caught { if c.passives.coco_haste { self.add(Bf::Haste, None); self.ex[Bf::Surge as usize] = t + 2.0; self.st[Bf::Surge as usize] = 1.0; self.sync(); } self.fire(On::Coconut, 14, false, 255, x, y); } return; }
        let p = self.take(x, y, 5, [k.st_pollen; 3], 0.3); self.gain(x, y, p, self.star_mult, Src::Star, 255, 1.0, 0.0, 0.0);
        if self.on() { self.star_ct.0 += 1.0; if caught { self.star_ct.1 += 1.0; } }
        if caught { self.inspire(1.0); self.drain_bag(k.st_flat + k.st_share * c.convert_total); }
    }
    fn inspire(&mut self, n: f64) { for _ in 0..n as usize { self.add(Bf::Inspire, None); self.insp_ct += 1; if self.on() { self.acc[23] += 1.0; } if self.c.passives.inspire_coco && self.insp_ct % 5 == 0 { for _ in 0..self.c.k.co_n as usize { self.shoot(self.c.k.st_spread, true, 0); } } } let s = self.stacks(Bf::Inspire); if self.on() && s > self.res.inspire_peak { self.res.inspire_peak = s; } if s >= 10.0 { self.note("inspire", || format!("Inspire reached {s:.0} stacks")); } }
    fn fire(&mut self, on: On, level: u8, gifted: bool, slot: u8, x: f64, y: f64) { let c = self.c; for (i, tr) in c.triggers.iter().enumerate() { if tr.on == on && self.r.chance(tr.p) { let _ = i; self.combo_ev[tr.combo.min(298)] += 1.0; for _ in 0..tr.n { self.act(tr.act, level, gifted, slot, x, y); } } } }
    /// What a combo does: stars and bubbles appear on the field, abilities are lobbed.
    fn act(&mut self, a: A, level: u8, gifted: bool, slot: u8, x: f64, y: f64) { match a { A::ShootingStar => self.shoot(self.c.k.st_spread, false, 0), A::Bubble => { let d = self.r.disc(10.0); self.bubble(x + d.0, y + d.1, level, false, slot) } A::Flame => self.flames(x, y, 1, slot), _ => self.lob(a, level, gifted, slot, x, y) } }
    fn lob(&mut self, a: A, level: u8, gifted: bool, slot: u8, x: f64, y: f64) { let d = self.r.disc(self.c.k.lob_spread); let (x, y) = self.clamp(x + d.0, y + d.1); let n = (self.c.k.lob_n + self.c.mods.flat[S::LobBounce as usize]).round().clamp(1.0, 6.0) as u8; self.at(self.t + 0.8, Ev::Lob(a, level, gifted, slot, n, x as f32, y as f32)); }
    fn land(&mut self, a: A, level: u8, gifted: bool, slot: u8, left: u8, x: f64, y: f64) {
        if self.ph != Ph::Field { return; } let k = &self.c.k; let first = left as f64 >= (k.lob_n + self.c.mods.flat[S::LobBounce as usize]).round();
        // a lob does something when you touch it; one you miss bounces on, and at most a bomb goes off by itself
        let caught = self.touch(x, y, first); if caught || (a.is_bomb() || matches!(a, A::Glob | A::Inferno)) && k.lob_alone > 0.0 && self.r.chance(k.lob_alone) { self.bomb_or(a, level, gifted, slot, x, y, true); }
        if caught && k.lob_counts > 0.0 && self.r.chance(k.lob_counts) { self.count(a); }
        if self.bal.iter().any(|b| (b.x - x).powi(2) + (b.y - y).powi(2) <= b.r * b.r) && first { self.fire_once_balloon(level, slot, x, y); }
        if left > 1 && !caught { let d = self.r.disc(12.0); let (x, y) = self.clamp(x + d.0, y + d.1); self.at(self.t + 0.6, Ev::Lob(a, level, gifted, slot, left - 1, x as f32, y as f32)); }
    }
    /// Does your walking path reach a lob where it lands? By hand you may also run to it, once per lob.
    fn touch(&mut self, x: f64, y: f64, first: bool) -> bool { let k = &self.c.k; let p = self.pos(); if (p.0 - x).powi(2) + (p.1 - y).powi(2) <= k.lob_reach * k.lob_reach { return !(k.tok_miss > 0.0 && self.r.chance(k.tok_miss)); } first && self.c.prof.mac.active_collect > 0.0 && self.r.chance(k.lob_catch) }
    /// Blue Barrage: a lob hitting a balloon lobs a bomb of its own, which must be touched too. That one does not chain again.
    fn fire_once_balloon(&mut self, level: u8, slot: u8, x: f64, y: f64) { let c = self.c; let k = &c.k; for tr in &c.triggers { if tr.on == On::LobOnBalloon { self.combo_ev[tr.combo.min(298)] += 1.0; for _ in 0..tr.n { let d = self.r.disc(k.lob_spread); let (x, y) = self.clamp(x + d.0, y + d.1); if self.touch(x, y, true) || (k.lob_alone > 0.0 && self.r.chance(k.lob_alone)) { self.bomb_or(tr.act, level, false, slot, x, y, true); } } } } }
    fn bomb_or(&mut self, a: A, level: u8, gifted: bool, slot: u8, x: f64, y: f64, lobbed: bool) { if a.is_bomb() { self.bomb(a, level, slot, x, y, lobbed, 1.0); } else { self.activate(a, level, gifted, slot, x, y, lobbed); } }
    fn bomb(&mut self, a: A, level: u8, slot: u8, x: f64, y: f64, lobbed: bool, power: f64) {
        let c = self.c; let k = &c.k; self.add(Bf::Combo, None); self.cur(); let l = 1.0 + k.bomb_lvl * level as f64; let plus = matches!(a, A::BlueBombPlus | A::RedBombPlus | A::BuzzBombPlus); let area = if lobbed { self.m(S::LobSize) } else { 1.0 }; let n = (if plus { k.bomb_large } else { k.bomb_small } * area).round() as usize;
        let (per, src, st, ic) = match a { A::BlueBomb | A::BlueBombPlus => ([0.0, if self.stacks(Bf::Sync) > 0.0 { k.cbomb } else { 0.0 }, k.cbomb], Src::BlueBomb, S::BlueBomb, self.a(S::InstantBlueBomb)), A::RedBomb | A::RedBombPlus => ([k.cbomb, 0.0, 0.0], Src::RedBomb, S::RedBomb, 0.0), _ => ([k.buzz; 3], Src::Buzz, S::BuzzBomb, self.a(S::InstantBuzz)) };
        let m = l * power * self.m(st) * self.m(S::Bomb) * self.m(S::BombPower) * self.m(S::Ability) * (1.0 + k.combo_per * self.stacks(Bf::Combo)) * if lobbed { self.m(S::Lob) } else { 1.0 };
        let p = self.take(x, y, n, per, 1.0); self.gain(x, y, p, m, src, slot, self.a(S::InstantBomb) + if src == Src::BlueBomb { ic } else { 0.0 }, self.a(S::UniqueBomb) + if src == Src::BlueBomb { 0.0 } else { ic } + if lobbed { self.a(S::InstantLob) } else { 0.0 }, 0.0);
        if power >= 1.0 { if c.bomb_copy && !lobbed { let d = self.r.disc(10.0); self.bomb(a, level, slot, x + d.0, y + d.1, true, k.bomb_copy); } if !lobbed { self.fire(On::AnyBomb, level, false, slot, x, y); } }
    }
    /// What an ability does when its token is collected (or its lob is caught).
    fn activate(&mut self, a: A, level: u8, gifted: bool, slot: u8, x: f64, y: f64, lobbed: bool) {
        let c = self.c; let k = &c.k; let lv = level as f64; let t = self.t;
        match a {
            _ if a.is_bomb() => self.bomb(a, level, slot, x, y, lobbed, 1.0),
            A::BlueBoost => self.add(Bf::Blue, None), A::RedBoost => self.add(Bf::Red, None), A::WhiteBoost => self.add(Bf::White, None), A::Haste => self.add(Bf::Haste, None), A::Focus => self.add(Bf::Focus, None), A::Rage => self.add(Bf::Rage, None), A::Melody => self.add(Bf::Melody, None), A::BabyLove => self.add(Bf::Baby, None), A::Inspire => self.inspire(1.0),
            A::TokenLink => { if !c.link_dead { let ids = self.tok.ids(); let n = ids.len() as f64; for (i, g) in ids { if let Some(q) = self.tok.get(i, g) { if q.kind == A::TokenLink { continue; } } if let Some(q) = self.tok.take(i, g) { self.collect(q); } } self.token_honey(n * (25.0 + 10.0 * lv)); } }
            A::PollenMark | A::PollenMarkPlus | A::HoneyMark | A::HoneyMarkPlus | A::FestiveMark => { let honey = matches!(a, A::HoneyMark | A::HoneyMarkPlus); let stay = self.stay(); let plus = !matches!(a, A::PollenMark | A::HoneyMark); let p = self.pos(); let d = self.r.disc(k.mark_spread); let (x, y) = self.clamp(p.0 + d.0, p.1 + d.1); let dur = if plus { 8.0 + 0.25 * lv } else { 7.0 + 0.2 * lv } * if honey { c.hmark_dur } else { c.pmark_dur }; self.marks.push(Mk { x, y, r: if plus { 18.0 } else { 14.0 }, end: t + dur, kind: honey as u8, stay, surges: 0, under: false }); }
            A::HoneyGift => self.token_honey(100.0 * lv * lv), A::HoneyGiftPlus => self.token_honey(250.0 * lv * lv),
            A::BearMorph => { let i = if gifted && self.r.chance(k.rare_bear) { if self.r.chance(0.5) { 4 } else { 5 } } else { self.r.below(4) }; self.bears[i] = t + c.bear_dur; self.dirty = true; }
            A::PuppyLove => self.add(Bf::Puppy, Some(10.0 + lv)), A::TabbyLove => if c.prof.tabby_love >= 1000.0 { self.add(Bf::Tabby, Some(20.0 + 2.0 * lv)) },
            A::BlueSync | A::RedSync => self.add(Bf::Sync, None), A::Snowglobe => self.add(Bf::Snow, None),
            A::SummonFrog => { let g = gifted && self.r.chance(k.frog_g + k.frog_gl * lv); let (i, gn) = self.frog.put(Frog { x, y, level, gifted: g, slot, end: t + k.frog_life + k.frog_life_l * lv }); self.at(t + 0.5, Ev::Frog(i, gn)); if self.on() { self.res.frogs += 1.0; } }
            A::Inflate => { let f = 1.0 + k.inflate + 0.0001 * lv; for s in self.bal.v.iter_mut() { if let Some(b) = &mut s.1 { if (b.inflations as f64) < k.inflate_max { b.inflations += 1; self.l.inflated += b.pollen * (f - 1.0); b.pollen *= f; } } } self.balloon(level, gifted, slot, false); }
            A::Party => { if self.party_cd <= t { self.party_cd = t + k.party_cd; for _ in 0..1 + level / 5 { self.balloon(level, true, slot, true); } let kinds = [A::BlueBomb, A::BuzzBomb, A::WhiteBoost, A::BlueBoost, A::Haste, A::TokenLink, A::PollenMark, A::HoneyMark, A::Melody]; let at: Vec<(f64, f64)> = self.bal.iter().map(|b| (b.x, b.y)).collect(); for (bx, by) in at { for _ in 0..k.party_tok as usize { let a = kinds[self.r.below(kinds.len())]; let d = self.r.disc(10.0); let (x, y) = self.clamp(bx + d.0, by + d.1); self.token(a, level, false, slot, x, y, 6.0); } } self.note("party", || "Surprise Party".into()); } else { self.balloon(level, true, slot, true); } }
            A::Scratch => { let p = self.take(x, y, 12, [1.0; 3], 7.0); let tl = 1.0 + 0.01 * c.prof.tabby_love.min(1000.0); let m = (7.0 + lv) * tl * self.m(S::Ability) * self.pm(slot); self.gain(x, y, p, m, Src::Scratch, slot, 0.0, 0.0, if gifted { 1.0 } else { 0.0 }); if c.scratch_poll { let cx = x; let cy = y; for j in 0..12 { let (dx, dy) = self.area[j]; self.pollinate_at(cx + dx as f64 * T_STUD, cy + dy as f64 * T_STUD); } } }
            A::Fetch => { let p = self.pos(); let mut ids: Vec<(f64, u16, u32)> = self.tok.ids().iter().filter_map(|(i, g)| self.tok.get(*i, *g).map(|t| ((t.x - p.0).powi(2) + (t.y - p.1).powi(2), *i, *g))).collect(); ids.sort_by(|a, b| a.0.total_cmp(&b.0)); for (_, i, g) in ids.into_iter().take(10) { if let Some(q) = self.tok.take(i, g) { self.collect(q); } } }
            A::Triangulate => self.at(t + 3.0, Ev::Delayed(a, level, gifted, slot, x as f32, y as f32)),
            A::MarkSurge => { let ms: Vec<Mk> = self.marks.clone(); let m = 7.0 * (1.0 + 0.1 * lv) * self.m(S::Mark) * self.m(S::Ability); for q in ms { let n = (std::f64::consts::PI * (q.r / T_STUD).powi(2)) as usize; let p = self.take(q.x, q.y, n, [1.0; 3], 7.0); if q.surges < 5 { self.gain(q.x, q.y, p, m, Src::Mark, slot, if q.kind == 1 { 1.0 } else { 0.0 }, 0.0, if q.kind == 2 { 1.0 } else { 0.0 }); } } for q in &mut self.marks { if q.surges < 5 { q.end += 1.0 + 0.1 * lv; q.surges += 1; } } }
            A::FlameFuel => self.add(Bf::Fuel, None),
            A::Inferno => { for _ in 0..2 { let g = gifted && self.r.chance(0.1 + 0.01 * lv); let mut s = self.r.range(1.0, 5.0); while s < 15.0 + lv { if self.r.chance(if g { k.g_fire_g } else { k.g_fire }) { self.at(t + s, Ev::Delayed(A::Inferno, level, g, slot, 0.0, 0.0)); } s += 5.5; } } for _ in 0..6 { let d = self.r.disc(14.0); let (x, y) = self.clamp(x + d.0, y + d.1); self.flames(x, y, 1, slot); } }
            A::TargetPractice => self.targets(level, gifted, slot),
            A::FuzzBombs => for _ in 0..2 + level / 5 { let d = self.r.disc(16.0); let (x, y) = self.clamp(x + d.0, y + d.1); let p = self.take(x, y, 29, [1.0; 3], 5.0); let m = 5.0 * (1.0 + 0.1 * lv) * self.m(S::Ability) * self.m(S::Bomb); self.gain(x, y, p, m, Src::Fuzz, slot, 0.0, 0.0, 0.0); if self.r.chance(k.fuzz_p) { self.pollinate_at(x, y); } },
            A::PollenHaze => if self.haze_cd <= t { self.haze_cd = t + k.haze_cd; self.haze_end = t + k.haze_dur; },
            A::Beamstorm => { let n = 25 + 2 * level as usize; for _ in 0..n { let d = self.r.disc(8.0 * T_STUD); let (x, y) = self.clamp(x + d.0, y + d.1); let p = self.take(x, y, 1, [k.pool * 0.5; 3], 2.0); self.gain(x, y, p, 2.0 * self.m(S::Ability) * self.pm(slot), Src::Beam, slot, c.own(slot), 0.0, 0.0); } }
            A::BluePulse | A::RedPulse => { let blue = a == A::BluePulse; let col = if blue { 2 } else { 0 }; let hops: Vec<usize> = (0..c.bees.len()).filter(|i| c.bees[*i].color == col && !self.asleep[*i]).collect(); for i in hops { let (x, y) = (self.bx[i], self.by[i]); let p = self.take(x, y, 9, [1.0; 3], 5.0); self.gain(x, y, p, 5.0 * (1.0 + 0.1 * lv) * self.m(S::Pulse) * self.m(S::Ability), Src::Pulse, slot, c.own(slot), 0.0, 0.0); } }
            A::Glob => self.goo_on(x, y, if gifted { 81 } else { 49 }), A::Gumdrop => for _ in 0..8 { let d = self.r.disc(24.0); let (x, y) = self.clamp(x + d.0, y + d.1); self.goo_on(x, y, k.gd_n as usize); },
            A::Glitch => { let every = k.sm_every + (k.sm_fast - k.sm_every) * c.prof.drives.capped().glitched / crate::compile::Drives::MAX; if self.glitch_end <= t { self.smile_next = t + every * 0.5; self.note("glitch", || "The field is corrupted".into()); } self.glitch_end = self.glitch_end.max(t + k.cor_dur + k.cor_dur_l * lv); }
            A::Tornado => { let n = self.stacks(Bf::Haste); if n > 0.0 { self.st[Bf::Haste as usize] = 0.0; self.ex[Bf::Haste as usize] = t; self.sync(); self.tornado_end = t + 2.0 * n; } }
            _ => {}
        }
        self.fire(On::Ability(a), level, gifted, slot, x, y);
    }
    fn pm(&self, slot: u8) -> f64 { self.c.bees.iter().find(|b| b.slot == slot as usize).map(|b| b.pollen_mult).unwrap_or(1.0) }
    fn delayed(&mut self, a: A, level: u8, _g: bool, slot: u8, x: f64, y: f64) {
        if a == A::TargetPractice { self.shots(); return; } if self.ph != Ph::Field { return; } if a == A::Inferno { let p = self.pos(); let d = self.r.disc(self.c.k.gather_radius); let (x, y) = self.clamp(p.0 + d.0, p.1 + d.1); self.flames(x, y, 1, slot); return; } if a != A::Triangulate { return; }
        // marks inside the triangle: more pollen, x2 white with a pollen mark, half instant with a honey mark, always critical with a precise mark
        let mut mk = [false; 3]; for q in &self.marks { if q.end > self.t && (q.x - x).powi(2) + (q.y - y).powi(2) < 300.0 { mk[q.kind as usize] = true; } }
        let n = 60; let p = self.take(x, y, n, [1.0, if mk[0] { 2.0 } else { 1.0 }, 1.0], 10.0); let m = (10.0 + 2.0 * level as f64) * if mk.contains(&true) { 1.5 } else { 1.0 } * self.m(S::Tri) * self.m(S::Ability); self.gain(x, y, p, m, Src::Tri, slot, if mk[1] { 0.5 } else { 0.0 }, self.a(S::InstantTri), if mk[2] { 1.0 } else { 0.0 }); for (i, g) in self.tok.ids() { let near = self.tok.get(i, g).map(|q| (q.x - x).powi(2) + (q.y - y).powi(2) < 300.0).unwrap_or(false); if near { if let Some(q) = self.tok.take(i, g) { self.collect(q); } } } }
    // ---------- your collector ----------
    fn swing(&mut self) {
        self.sync(); let c = self.c; let (x, y) = self.pos(); self.near(x, y); if c.tool.dark { self.darken(x, y); } let k = &c.k;
        let p = self.take(x, y, c.tool.flowers, c.tool.per, 1.0); self.gain(x, y, p, self.m(S::Tool), Src::Tool, 255, 0.0, 0.0, 0.0); if c.tool.gummy { self.soak(x, y); }
        self.swings += 1; self.fire(On::Swing, 14, false, 255, x, y);
        if c.tool.shuriken > 0 && self.swings % c.tool.shuriken == 0 { let j = self.idx(self.ps + 3.0); let q = c.path[j]; let a = (q.1 - y).atan2(q.0 - x); self.line_pop((x, y), a); self.shuriken_hits(k.sh_hits); }
        let e = self.epoch; self.at(self.t + c.tool.time, Ev::Swing(e));
    }
    fn near(&mut self, x: f64, y: f64) {
        let t = self.t; let cm = self.c.mark_max; self.marks.retain(|m| m.end > t); let mut n = [0.0f64; 3]; for m in &self.marks { if m.stay || (m.x - x).powi(2) + (m.y - y).powi(2) <= m.r * m.r { n[m.kind as usize] += 1.0; } } let (a, h, pr) = (n[0], n[1], n[2].min(cm)); if pr != self.pmark_n { self.pmark_n = pr; self.dirty = true; }
        let au = self.bal.iter().filter(|b| (b.x - x).powi(2) + (b.y - y).powi(2) <= b.r * b.r).count() as f64; let (a, h) = (a.min(cm), h.min(cm)); if a != self.mark_n || au != self.aura { self.dirty = true; } self.mark_n = a; self.hmark_n = h; self.aura = au;
        if a + h + pr > 0.0 { self.mark_time += self.c.tool.time; if self.c.mark_star > 0.0 && self.mark_time >= self.c.mark_star { self.mark_time = 0.0; self.shoot(self.c.k.st_spread, false, 0); } } else { self.mark_time = 0.0; }
    }
    // ---------- once a second ----------
    fn second(&mut self) {
        let c = self.c; let k = &c.k; let t = self.t; if self.bloat > 0.0 { self.bloat -= 1.0; } if self.bless > 0.0 && t >= self.bless_end { self.bless = 0.0; } self.dirty = true; let n = self.cur();
        if self.settle { if self.t - self.check_t.max(0.0) >= 1500.0 { self.check(); } if self.period > 0.0 && self.settled() && (t + self.shift) % self.period < 1.0 { self.begin(); } }
        if self.ph == Ph::Field && self.period <= 0.0 && t - self.cyc_start >= 1800.0 && (self.settle && t >= self.late || !self.settle && t >= self.from + self.opts.hours * 3600.0 + 1800.0) { let e = self.epoch; self.at(t, Ev::Phase(1, e)); }
        if self.ph != Ph::Convert && self.hive > 0.0 { let left = deflate(self.hive, n.cap, k.defl_k, k.defl_p, 1.0); self.l.deflated += self.hive - left; if self.on() { self.defl.0 += self.hive - left; } self.hive = left; }
        let (w, h) = (c.fw as f64 * T_STUD, c.fh as f64 * T_STUD); for s in self.bal.v.iter_mut() { if let Some(b) = &mut s.1 { b.x += b.vx; b.y += b.vy; if b.x < 4.0 || b.x > w - 4.0 { b.vx = -b.vx; b.x = b.x.clamp(4.0, w - 4.0); } if b.y < 4.0 || b.y > h - 4.0 { b.vy = -b.vy; b.y = b.y.clamp(4.0, h - 4.0); } } }
        self.burn_out(false); if self.ph != Ph::Field { self.heat = (self.heat - 1.0).max(0.0); }
        if self.ph == Ph::Field {
            if self.goo_n > 0.0 || c.goo_trail || c.prof.mac.gumdrops { self.gummy(); }
            let p = self.pos(); let (mut hot, mut dark) = (false, false); for f in &self.fires { if (f.x - p.0).powi(2) + (f.y - p.1).powi(2) <= k.heat_r * k.heat_r { hot = true; dark |= f.dark; } } self.heat = if hot { (self.heat + 1.0).min(k.heat_full) } else { (self.heat - 1.0).max(0.0) }; if hot && self.sc_end > t { self.sc_n = (self.sc_n + k.sc_rate * if dark { k.df_sc } else { 1.0 }).min(k.sc_full); }
            if self.haze_end > t { for _ in 0..k.haze_n as usize { let i = self.r.below(self.fl.len()); self.pollinate(i); } for (i, g) in self.tok.ids() { if self.tok.get(i, g).map(|q| q.kind.is_bomb()).unwrap_or(false) { if let Some(q) = self.tok.take(i, g) { self.collect(q); } } } }
            if self.tornado_end > t { let q = self.take(p.0, p.1, 49, [1.0; 3], 8.0); self.gain(p.0, p.1, q, 8.0 * self.m(S::Ability), Src::Beam, 255, 0.0, 0.0, 0.0); }
            // conversion links: random bees convert from the bag while you gather
            let links = 2.0 * self.hmark_n + if self.sc_end > t { k.sc_links + (k.sc_links_top - k.sc_links) * (self.sc_n / k.sc_full).min(1.0) } else { 0.0 };
            if links > 0.0 && self.bag > 0.0 { let avg = c.convert_bag_s / c.bees.len().max(1) as f64 / c.mods.m(S::ConvertHive); let x = links * avg * (1.0 + k.hmark * self.hmark_n) * self.cur().sc; self.drain_bag(x); }
            if c.passives.star_saw && c.prof.mac.stingers && c.prof.mac.by_hand() { let q = self.take(p.0, p.1, 5, [self.saw_p; 3], 10.0); let v = self.l.made; self.gain(p.0, p.1, q, 10.0, Src::Saw, 255, 1.0, 0.0, 0.0); let v = self.l.made - v; self.drain_bag(v); }
            if self.glitch_end > t && t >= self.smile_next { let every = k.sm_every + (k.sm_fast - k.sm_every) * c.prof.drives.capped().glitched / crate::compile::Drives::MAX; self.smile_next = t + every * self.r.range(0.5, 1.5); let d = self.r.disc(k.gather_radius); let (x, y) = self.clamp(p.0 + d.0, p.1 + d.1); let act = c.prof.mac.active_collect; if act > 0.0 && self.r.chance(act) || self.reach(x, y, k.pickup, 4.0).is_some() { self.smile(x, y); } }
            if c.prof.mac.by_hand() { let h = self.honey.iter().sum(); self.seen.push_back(h); if self.seen.len() > 60 { self.seen.pop_front(); } }
            if self.bag >= c.prof.mac.bag_return * n.cap && !self.stay_full() { let e = self.epoch; self.at(t, Ev::Phase(1, e)); }
        }
        if self.on() {
            self.secs += 1.0; let a = &mut self.acc; match self.ph { Ph::Field => a[0] += 1.0, Ph::Convert => a[1] += 1.0, Ph::Other => a[3] += 1.0, _ => a[2] += 1.0 }
            a[4] += self.bless; a[5] += if self.bloat > 0.0 { c.bloat_mult(self.bloat) } else { 1.0 }; a[6] += n.cap;
            if self.ph == Ph::Field { self.fsecs += 1.0; let on = |i: Bf| (self.ex[i as usize] > t) as u8 as f64; let s = |i: Bf| if self.ex[i as usize] > t { self.st[i as usize] } else { 0.0 }; let u = &mut self.res.uptime;
                u.blue_boost += on(Bf::Blue); u.focus += on(Bf::Focus); u.haste += on(Bf::Haste); u.melody += on(Bf::Melody); u.baby_love += on(Bf::Baby); u.inspire += on(Bf::Inspire); u.tabby += on(Bf::Tabby); u.puppy += on(Bf::Puppy); u.bear += self.bears.iter().any(|b| *b > t) as u8 as f64; u.pop_star += (self.pop_end > t) as u8 as f64; u.mark += (self.mark_n > 0.0) as u8 as f64; u.balloon_aura += (self.aura > 0.0) as u8 as f64; u.red_boost += on(Bf::Red); u.white_boost += on(Bf::White); u.precision += on(Bf::Precision); u.precise_mark += (self.pmark_n > 0.0) as u8 as f64; u.scorch += (self.sc_end > t) as u8 as f64; u.heat += (self.heat > 0.0) as u8 as f64; a[25] += s(Bf::Precision); if self.gc_end > t { a[31] += (self.gc_n / k.gb_full).min(1.0); } a[26] += self.dark_n.min(k.dh_max); if self.sc_end > t { a[27] += n.sc; }
                let i = s(Bf::Inspire); a[7] += i; a[8] += if i > 0.0 { k.insp_first + (i - 1.0) * (k.insp_mult - k.insp_first) / (k.insp_max - 1.0) } else { 1.0 }; a[9] += s(Bf::Blue); a[10] += s(Bf::Focus); a[11] += s(Bf::Haste); a[12] += if self.pop_end > t { (k.ps_base + k.ps_per * self.pop_n).min(k.ps_max) } else { 1.0 }; a[13] += self.bal.n as f64; a[14] += self.bag / n.cap; a[15] += self.hive / n.cap; }
            if self.frames_left > 0.0 && self.ph == Ph::Field && t >= self.next_frame { self.frame(); }
            if self.opts.trace && (t as u64) % 10 == 0 { let s = |i: Bf| if self.ex[i as usize] > t { self.st[i as usize] } else { 0.0 }; let q = Sample { t, honey: self.honey.iter().sum(), phase: match self.ph { Ph::Field => 0, Ph::ToHive => 1, Ph::Convert => 2, Ph::Other => 3, Ph::ToField => 4 }, bag: self.bag, hive_balloon: self.hive, capacity: n.cap, balloons: self.bal.n as u32, inspire: s(Bf::Inspire), blue_boost: s(Bf::Blue), focus: s(Bf::Focus), haste: s(Bf::Haste), melody: s(Bf::Melody) as u8, baby: s(Bf::Baby) as u8, pop_star: if self.pop_end > t { (k.ps_base + k.ps_per * self.pop_n).min(k.ps_max) } else { 0.0 }, bloat: c.bloat_mult(self.bloat), blessing: self.bless, bubbles: self.bub.n as u32, pollen: self.acc[20] }; self.res.trace.push(q); }
        }
        self.at(t + 1.0, Ev::Sec);
    }
    fn frame(&mut self) {
        self.frames_left -= 1.0; self.next_frame = self.t + 0.9; let f = |v: f64| (v * 10.0).round() as f32 / 10.0; let p = self.pos(); let t = self.t; let cap = self.now.cap;
        let fr = Frame { t, p: [f(p.0), f(p.1)], bees: (0..self.bx.len()).map(|i| [f(self.bx[i]), f(self.by[i]), self.asleep[i] as u8 as f32]).collect(), tokens: self.tok.iter().map(|q| (f(q.x), f(q.y), q.kind.name())).collect(), bubbles: self.bub.iter().map(|b| [f(b.x), f(b.y), b.gold as u8 as f32]).collect(), balloons: self.bal.iter().map(|b| [f(b.x), f(b.y), b.gold as u8 as f32, f((b.pollen / b.cap).min(2.0))]).collect(), frogs: self.frog.iter().map(|b| [f(b.x), f(b.y), b.gifted as u8 as f32]).collect(), stars: self.stars.iter().map(|s| [f(s.0), f(s.1)]).collect(), marks: self.marks.iter().map(|m| [f(m.x), f(m.y), f(m.r)]).collect(), inspire: self.stacks(Bf::Inspire) as f32, boost: self.stacks(Bf::Blue) as f32, focus: self.stacks(Bf::Focus) as f32, pop: (self.pop_end > t) as u8, bag: f(self.bag / cap), hive: f(self.hive / cap), honey: self.honey.iter().sum() };
        self.res.frames.push(fr);
    }
    // ---------- the macro cycle ----------
    fn phase(&mut self, p: u8) {
        let c = self.c; let mc = &c.prof.mac; let k = &c.k; self.epoch += 1; let e = self.epoch; let t = self.t; self.ph_since = t;
        match p {
            0 => { self.ph = Ph::Field; if self.on() { self.res.cycles_per_hour += 1.0; } self.cyc_start = t; self.pt = t; self.ps = self.r.f() * c.path.len() as f64; self.sync(); let q = self.pos();
                for b in 0..c.bees.len() { self.en[b] = c.bees[b].energy; self.asleep[b] = false; let d = self.r.disc(8.0); let (x, y) = self.clamp(q.0 + d.0, q.1 + d.1); self.bx[b] = x; self.by[b] = y; let w = self.r.range(0.2, 3.0); self.at(t + w, Ev::BeeGo(b as u8, e)); if self.ready[b][0] == 0.0 { for i in 0..c.bees[b].abil.len().min(7) { self.ready[b][i] = t + self.r.f() * c.bees[b].abil[i].cd; } } }
                self.at(t + 0.3, Ev::Swing(e)); self.at(t + mc.gather_minutes * 60.0, Ev::Phase(1, e)); }
            1 => { self.seen.clear(); self.burn_out(true); self.shots.clear(); for g in self.goo.iter_mut() { *g = 0.0; } self.goo_n = 0.0; self.gb_ball.4 = 0.0; self.ph = Ph::ToHive; self.tok.clear(); self.bub.clear(); self.frog.clear(); self.marks.clear(); self.stars.clear(); self.mark_n = 0.0; self.hmark_n = 0.0; self.pmark_n = 0.0; self.aura = 0.0; self.haze_end = 0.0; self.tornado_end = 0.0; self.dirty = true; self.at(t + mc.to_hive_s, Ev::Phase(2, e)); }
            2 => { self.ph = Ph::Convert; self.cur(); let bl = if k.bt_conv >= 0.5 { c.bloat_mult(self.bloat) } else { 1.0 }; let bl = bl * self.now.sc.max(1.0); let bag_s = self.bag / (c.convert_bag_s * bl).max(1.0); let bal_s = if mc.convert_balloon { self.hive / (c.convert_bal_s * bl).max(1.0) } else { 0.0 }; let lim = mc.convert_max_minutes * 60.0; let bt = bag_s.min(lim); let ht = bal_s.min(lim - bt); self.conv_b = self.hive; self.conv_left = lim - bt - ht; self.conv = (if bag_s > 0.0 { bt / bag_s } else { 0.0 }, if bal_s > 0.0 { ht / bal_s } else { 0.0 }); let (h, cp) = (self.hive, self.now.cap); self.note("convert", || format!("Converting {:.1} bags of balloon", h / cp)); self.at(t + k.conv_start + bt + ht, Ev::Phase(3, e)); }
            // balloons that reach the hive while you convert take their own time
            3 if self.conv.1 >= 0.999 && self.hive > self.conv_b * 1.001 && self.conv_left > 0.0 => { let bl = if k.bt_conv >= 0.5 { c.bloat_mult(self.bloat) } else { 1.0 } * self.cur().sc.max(1.0); let s = (self.hive - self.conv_b) / (c.convert_bal_s * bl).max(1.0); let w = s.min(self.conv_left); self.conv_left -= w; if w < s { self.conv.1 = (self.conv_b + (self.hive - self.conv_b) * w / s) / self.hive; } self.conv_b = self.hive; self.at(t + w, Ev::Phase(3, e)); }
            3 => { let hah = self.m(S::HoneyHive) * self.m(S::HoneyPerPollen) * (1.0 + k.bl_honey * self.bless); let a = self.bag * self.conv.0; let b = self.conv_b.min(self.hive) * self.conv.1; let b = if self.hive - b < 1e-3 * b { self.hive } else { b }; let from_bal = hah * b * (1.0 + c.shimmer_bal); self.honey[0] += hah * a * (1.0 + c.shimmer_bag) + from_bal; if self.on() { self.res.honey_balloon += from_bal; } self.bag -= a; self.hive -= b; self.l.at_hive += a + b; if self.on() { self.defl.1 += b; }
                if self.conv.1 >= 0.999 && b > 0.0 { let s = c.blessing_from(b); if s > self.bless || self.t >= self.bless_end { self.bless = s; } self.bless_got = self.bless_got.max(s); self.bless_end = t + k.bl_dur; self.note("blessing", || format!("Balloon converted: {b:.3e} pollen, blessing x{s:.0}")); }
                self.dirty = true; self.ph = Ph::Other; let used = t - self.cyc_start + mc.to_field_s; self.owed += used * mc.other_min_per_hour / (60.0 - mc.other_min_per_hour).max(1.0); let w = if self.owed > 60.0 { std::mem::take(&mut self.owed) } else { 0.0 }; self.at(t + w, Ev::Phase(4, e)); }
            _ => { self.ph = Ph::ToField; self.at(t + mc.to_field_s, Ev::Phase(0, e)); }
        }
    }
    fn finish(mut self) -> SimResult {
        self.l.left = self.bag + self.hive + self.bal.iter().map(|b| b.pollen).sum::<f64>(); self.res.ledger = self.l; let h = self.hours; let s = self.secs.max(1.0); let f = self.fsecs.max(1.0); let a = &self.acc; let r = &mut self.res;
        r.honey_balloon /= h; r.honey_hive = self.honey[0]; r.honey_instant = self.honey[1]; r.honey_tokens = self.honey[2]; r.honey_per_hour = self.honey.iter().sum(); r.pollen_per_hour = a[20] / h; r.overflow_share = self.over / a[20].max(1.0);
        r.field_share = a[0] / s; r.convert_share = a[1] / s; r.travel_share = a[2] / s; r.other_share = a[3] / s; r.cycles_per_hour /= h; r.blessing = a[4] / s; r.bloat = a[5] / s; r.capacity = a[6] / s;
        let u = &mut r.uptime; for v in [&mut u.blue_boost, &mut u.focus, &mut u.haste, &mut u.melody, &mut u.baby_love, &mut u.bear, &mut u.inspire, &mut u.pop_star, &mut u.mark, &mut u.balloon_aura, &mut u.tabby, &mut u.puppy, &mut u.red_boost, &mut u.white_boost, &mut u.precision, &mut u.precise_mark, &mut u.scorch, &mut u.heat] { *v /= f; }
        r.scorch_per_hour = a[24] / h; r.honey_goo = a[28] / h; r.gummy_combo = a[31] / f; r.gummyballs = a[29] / h; r.gummy_stars = a[30] / h; r.precision_stacks = a[25] / f; r.dark_heat = a[26] / f; r.scorch_mult = if r.uptime.scorch > 0.0 { a[27] / f / r.uptime.scorch } else { 1.0 };
        r.inspire_stacks = a[7] / f; r.inspire_mult = a[8] / f; r.boost_stacks = a[9] / f; r.focus_stacks = a[10] / f; r.haste_stacks = a[11] / f; r.pop_mult = a[12] / f; r.balloons = a[13] / f; r.bag_fill = a[14] / f; r.hive_balloon_bags = a[15] / f; r.deflated_share = self.defl.0 / (self.defl.0 + self.defl.1).max(1.0);
        r.bubbles_per_hour = a[21] / h; r.golden_per_hour = a[22] / h; r.inspires_per_hour = a[23] / h; r.frogs /= h; r.stars_per_hour = self.star_ct.0 / h; r.stars_caught = self.star_ct.1 / self.star_ct.0.max(1.0); let (sp, ca): (f64, f64) = (self.spawned.iter().sum(), self.caught.iter().sum()); r.tokens_per_hour = sp / h; r.tokens_caught = ca / sp.max(1.0);
        r.ability_per_hour = (0..56).filter(|i| self.spawned[*i] > 0.0 || self.caught[*i] > 0.0).map(|i| (crate::compile::ANAMES[i].to_string(), self.spawned[i] / h, self.caught[i] / h)).collect();
        for v in r.pollen_by_source.iter_mut().chain(r.pollen_by_slot.iter_mut()).chain(r.balloon_by_slot.iter_mut()) { *v /= h; }
        let total = (self.t / 3600.0).max(1e-9); r.combo_events = self.combo_ev.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(i, v)| (i, v / total)).collect(); r.crit_rate = self.crits.0 / self.crits.1.max(1.0); r.hours = h; self.res
    }
}
impl Compiled { fn own(&self, slot: u8) -> f64 { self.bees.iter().find(|b| b.slot == slot as usize).map(|b| b.own_instant).unwrap_or(0.0) } }
