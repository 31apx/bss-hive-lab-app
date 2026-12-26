//! Hive layouts, hex geometry and combo detection.
//! Slots run A1..E1, A2..E2, ... E10 (index = row * 5 + column). Columns B and D sit half a cell higher.
use crate::db::{Combo, Db};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
pub const SLOTS: usize = 50;
pub const MAX_CELLS: usize = 8;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot { pub slot: String, pub bee: Option<String>, #[serde(default)] pub gifted: bool, #[serde(default = "one")] pub level: u32, #[serde(default)] pub mutation: Option<String>, #[serde(default)] pub beequip: Option<String> }
fn one() -> u32 { 1 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layout { #[serde(default)] pub id: String, #[serde(default)] pub name: String, #[serde(default)] pub note: String, #[serde(default)] pub kind: String, pub slots: Vec<Slot> }
/// Compact bee used by the simulator and optimizer. species = 255 means empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct B { pub species: u8, pub gifted: bool, pub level: u8, pub mutation: u8, pub equip: u8 }
pub const EMPTY: u8 = 255; pub const NONE: u8 = 255; pub const UNKNOWN_MUT: u8 = 254;
pub type Hive = [B; SLOTS];
pub fn slot_name(i: usize) -> String { format!("{}{}", (b'A' + (i % 5) as u8) as char, i / 5 + 1) }
pub fn slot_index(s: &str) -> Option<usize> { let b = s.as_bytes(); if b.len() < 2 { return None; } let c = (b[0].to_ascii_uppercase()).checked_sub(b'A')? as usize; let r: usize = s[1..].parse().ok()?; if c < 5 && (1..=10).contains(&r) { Some((r - 1) * 5 + c) } else { None } }
/// Doubled coordinates: one step down a column is +2, columns A, C and E are shifted by +1.
pub fn xy(i: usize) -> (i32, i32) { let (r, c) = ((i / 5) as i32, (i % 5) as i32); (c, 2 * r + if c % 2 == 0 { 1 } else { 0 }) }
pub fn at(x: i32, y: i32) -> Option<usize> { if !(0..5).contains(&x) { return None; } let y0 = y - if x % 2 == 0 { 1 } else { 0 }; if y0 < 0 || y0 % 2 != 0 || y0 / 2 > 9 { return None; } Some((y0 / 2 * 5 + x) as usize) }
pub fn neighbours(i: usize) -> Vec<usize> { let (x, y) = xy(i); [(0, -2), (0, 2), (-1, -1), (-1, 1), (1, -1), (1, 1)].iter().filter_map(|(a, b)| at(x + a, y + b)).collect() }
#[derive(Clone, Debug)]
pub struct Placement { pub combo: u16, pub n: u8, pub slots: [u8; MAX_CELLS], pub bees: [u8; MAX_CELLS], pub gifted: u8, pub mutation: u8 }
pub const MUT_KINDS: [&str; 8] = ["convert_amount", "attack", "gather_amount", "energy", "instant_conversion", "movespeed", "critical_chance", "ability_rate"];
pub fn mut_kind(s: &str) -> u8 { MUT_KINDS.iter().position(|m| *m == s).map(|i| i as u8).unwrap_or(UNKNOWN_MUT) }
/// Every position in the hive where a combo's exact shape fits. No rotation and no mirroring.
pub fn all_placements(combos: &[Combo], ix: &HashMap<String, usize>) -> Vec<Placement> {
    let mut out = vec![];
    for (ci, c) in combos.iter().enumerate() {
        let (x0, y0) = (c.cells[0].x, c.cells[0].y);
        for s in 0..SLOTS {
            let (ax, ay) = xy(s);
            let mut p = Placement { combo: ci as u16, n: c.cells.len() as u8, slots: [0; MAX_CELLS], bees: [0; MAX_CELLS], gifted: 0, mutation: c.mutation.as_deref().map(mut_kind).unwrap_or(NONE) };
            let mut ok = true;
            for (k, cell) in c.cells.iter().enumerate() { match at(ax + cell.x - x0, ay + cell.y - y0) { Some(q) => { p.slots[k] = q as u8; p.bees[k] = ix[&cell.bee] as u8; if cell.gifted { p.gifted |= 1 << k; } } None => { ok = false; break; } } }
            if ok { out.push(p); }
        }
    }
    out
}
impl Placement {
    #[inline] pub fn species_ok(&self, h: &Hive) -> bool { for k in 0..self.n as usize { if h[self.slots[k] as usize].species != self.bees[k] { return false; } } true }
    #[inline] pub fn gifted_ok(&self, h: &Hive) -> bool { for k in 0..self.n as usize { if self.gifted >> k & 1 == 1 && !h[self.slots[k] as usize].gifted { return false; } } true }
    #[inline] pub fn mutation_ok(&self, h: &Hive) -> bool { self.mutation == NONE || (0..self.n as usize).all(|k| h[self.slots[k] as usize].mutation == self.mutation) }
    pub fn mask(&self) -> u64 { (0..self.n as usize).fold(0, |m, k| m | 1u64 << self.slots[k]) }
}
#[derive(Clone, Debug, Serialize)]
pub struct Active { pub combo: usize, pub slots: Vec<usize> }
/// Active combos. One bee counts for one combo and a second copy of a combo adds nothing, so when
/// shapes overlap this keeps the set with the most combos (ties: more bees used, then list order).
pub fn active(db: &Db, h: &Hive) -> Vec<Active> { active_masks(db, h).into_iter().map(|p| Active { combo: db.placements[p].combo as usize, slots: db.placements[p].slots[..db.placements[p].n as usize].iter().map(|x| *x as usize).collect() }).collect() }
pub fn active_masks(db: &Db, h: &Hive) -> Vec<usize> {
    let mut found: Vec<(usize, u64)> = vec![];
    for s in 0..SLOTS { for i in &db.first[s * 256 + h[s].species as usize] { let p = &db.placements[*i as usize]; if p.species_ok(h) && p.gifted_ok(h) && p.mutation_ok(h) { found.push((*i as usize, p.mask())); } } }
    found.sort_unstable();
    if found.len() < 2 { return found.iter().map(|x| x.0).collect(); }
    let clash = found.iter().enumerate().any(|(i, a)| found[i + 1..].iter().any(|b| a.1 & b.1 != 0 || db.placements[a.0].combo == db.placements[b.0].combo));
    if !clash { return found.iter().map(|x| x.0).collect(); }
    // how many different combos are still to come: no choice can add more than that
    let mut left = vec![0; found.len() + 1]; for i in (0..found.len()).rev() { let c = db.placements[found[i].0].combo; left[i] = left[i + 1] + (i + 1 == found.len() || db.placements[found[i + 1].0].combo != c) as usize; }
    fn go(db: &Db, f: &[(usize, u64)], left: &[usize], i: usize, used: u64, cur: &mut Vec<usize>, best: &mut (usize, u32, Vec<usize>), budget: &mut u32) {
        if *budget == 0 || cur.len() + left[i] < best.0 { return; }
        *budget -= 1;
        if i == f.len() { let k = (cur.len(), used.count_ones()); if k > (best.0, best.1) || best.2.is_empty() { *best = (k.0, k.1, cur.clone()); } return; }
        let c = db.placements[f[i].0].combo;
        if f[i].1 & used == 0 && !cur.iter().any(|&q| db.placements[q].combo == c) { cur.push(f[i].0); go(db, f, left, i + 1, used | f[i].1, cur, best, budget); cur.pop(); }
        go(db, f, left, i + 1, used, cur, best, budget);
    }
    let mut best = (0, 0, vec![]); go(db, &found, &left, 0, 0, &mut vec![], &mut best, &mut 20000); best.2
}
#[derive(Clone, Debug, Serialize)]
pub struct Near { pub combo: usize, pub slots: Vec<usize>, pub missing: Vec<String>, pub bees_wrong: usize, pub gifted_missing: usize, pub mutation_missing: usize }
/// Closest placement of every combo that is not active, with what is missing.
pub fn near_misses(db: &Db, h: &Hive) -> Vec<Near> {
    let act: Vec<usize> = active(db, h).iter().map(|a| a.combo).collect(); let mut best: HashMap<usize, Near> = HashMap::new();
    for p in &db.placements {
        let c = p.combo as usize; if act.contains(&c) { continue; }
        let (mut wrong, mut gm, mut mm, mut miss) = (0, 0, 0, vec![]);
        for k in 0..p.n as usize { let s = p.slots[k] as usize; let b = h[s]; let need = &db.bees[p.bees[k] as usize].name;
            if b.species != p.bees[k] { wrong += 1; miss.push(format!("{} needs {}{}", slot_name(s), if p.gifted >> k & 1 == 1 { "Gifted " } else { "" }, need)); continue; }
            if p.gifted >> k & 1 == 1 && !b.gifted { gm += 1; miss.push(format!("{} {} must be Gifted", slot_name(s), need)); }
            if p.mutation != NONE && b.mutation != p.mutation { mm += 1; miss.push(format!("{} {} needs a {} mutation", slot_name(s), need, MUT_KINDS[p.mutation as usize].replace('_', " "))); } }
        let n = Near { combo: c, slots: p.slots[..p.n as usize].iter().map(|x| *x as usize).collect(), missing: miss, bees_wrong: wrong, gifted_missing: gm, mutation_missing: mm };
        let key = |n: &Near| (n.bees_wrong * 10 + n.gifted_missing * 4 + n.mutation_missing * 5, n.missing.len());
        if best.get(&c).map(|o| key(&n) < key(o)).unwrap_or(true) { best.insert(c, n); }
    }
    let mut v: Vec<Near> = best.into_values().collect(); v.sort_by_key(|n| (n.bees_wrong * 10 + n.gifted_missing * 4 + n.mutation_missing * 5, n.combo)); v
}
pub fn to_hive(db: &Db, l: &Layout) -> Result<Hive, String> {
    let mut h = [B { species: EMPTY, gifted: false, level: 1, mutation: NONE, equip: NONE }; SLOTS]; let mut seen = [false; SLOTS];
    for s in &l.slots {
        let i = slot_index(&s.slot).ok_or(format!("bad slot {}", s.slot))?; if seen[i] { return Err(format!("slot {} is listed twice", s.slot)); } seen[i] = true;
        let Some(b) = &s.bee else { continue };
        if !(1..=25).contains(&s.level) { return Err(format!("{}: level must be 1 to 25", s.slot)); }
        h[i] = B { species: *db.bee_ix.get(b).ok_or(format!("{}: unknown bee {b}", s.slot))? as u8, gifted: s.gifted, level: s.level as u8, mutation: s.mutation.as_deref().map(mut_kind).unwrap_or(NONE), equip: match &s.beequip { Some(e) => db.beequips.iter().position(|x| x.id == *e).ok_or(format!("{}: unknown beequip {e}", s.slot))? as u8, None => NONE } };
    }
    Ok(h)
}
pub fn from_hive(db: &Db, h: &Hive, id: &str, name: &str, note: &str) -> Layout {
    Layout { id: id.into(), name: name.into(), note: note.into(), kind: "generated".into(), slots: h.iter().enumerate().map(|(i, b)| Slot { slot: slot_name(i), bee: (b.species != EMPTY).then(|| db.bees[b.species as usize].id.clone()), gifted: b.gifted, level: b.level as u32, mutation: match b.mutation { NONE => None, UNKNOWN_MUT => Some("unknown".into()), m => Some(MUT_KINDS[m as usize].into()) }, beequip: (b.equip != NONE).then(|| db.beequips[b.equip as usize].id.clone()) }).collect() }
}
/// Problems a player would hit with this layout: level, wearer and per-hive limits of beequips, duplicate event bees.
pub fn validate(db: &Db, h: &Hive) -> Vec<String> {
    let mut e = vec![]; let mut eq: HashMap<u8, u32> = HashMap::new(); let mut ev: HashMap<u8, u32> = HashMap::new();
    for (i, b) in h.iter().enumerate() { if b.species == EMPTY { continue; } let bee = &db.bees[b.species as usize];
        if bee.rarity == "event" { *ev.entry(b.species).or_default() += 1; }
        if b.equip != NONE { let q = &db.beequips[b.equip as usize]; *eq.entry(b.equip).or_default() += 1;
            if let Some(l) = q.level { if (b.level as u32) < l { e.push(format!("{}: {} needs level {l}", slot_name(i), q.name)); } }
            if let Some(w) = &q.bees { if !w.contains(&bee.id) { e.push(format!("{}: {} cannot wear {}", slot_name(i), bee.name, q.name)); } }
            if q.needs_gifted && !b.gifted { e.push(format!("{}: {} needs a Gifted bee", slot_name(i), q.name)); } } }
    for (q, n) in eq { let q = &db.beequips[q as usize]; if let Some(l) = q.limit { if n > l { e.push(format!("{} is used {n} times, the limit is {l}", q.name)); } } }
    for (s, n) in ev { if n > 1 { e.push(format!("{n} {}s: an account can own one of each event bee", db.bees[s as usize].name)); } }
    e.sort(); e
}
