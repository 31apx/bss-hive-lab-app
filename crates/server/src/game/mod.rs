//! Reads an account from the Bee Swarm window on Windows the way a person does: it looks at pictures of the window, points at icons, and scrolls lists.
//! The Mac app has the same reader in packaging/mac/game.swift; a change to the rules belongs in both.
//! It never reads or changes the game's memory, files or network traffic. The rules for what it may press are here, not in the page:
//!   click: only two of the menu buttons at the top left, the egg (inventory) and the gear (system menu, which lists the stats)
//!   keys:  only R, and only while the game itself shows "View Hive"
//!   window: Roblox is maximized before reading, and back to its old size afterwards.
//! Moving the mouse, pressing Esc or switching to another window stops it at once.
#[cfg(windows)] pub mod win;
mod word;
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, sync::{atomic::{AtomicBool, Ordering}, Arc}};
#[derive(Clone, Debug, PartialEq)] pub struct Line { pub t: String, pub x: f64, pub y: f64, pub w: f64, pub h: f64, pub doubt: bool }
impl Line { fn json(&self) -> Value { json!({"t": self.t, "x": self.x, "y": self.y, "w": self.w, "h": self.h, "doubt": self.doubt}) } fn mid(&self) -> f64 { self.x + self.w / 2.0 } }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
impl Rect { pub fn cut(self, o: Rect) -> Rect { let (x, y) = (self.x.max(o.x), self.y.max(o.y)); Rect { x, y, w: ((self.x + self.w).min(o.x + o.w) - x).max(0.0), h: ((self.y + self.h).min(o.y + o.h) - y).max(0.0) } } }
/// A picture of a part of the game: four bytes a pixel (blue, green, red, unused), and where it was taken, in points.
#[derive(Clone)] pub struct Pic { pub w: usize, pub h: usize, pub px: Vec<u8>, pub at: Rect }
impl Pic {
    pub fn scale(&self) -> f64 { self.w as f64 / self.at.w }
    fn gray(&self, x: f64, y: f64) -> Option<u32> { let k = self.scale(); let (a, b) = (((x - self.at.x) * k).floor(), ((y - self.at.y) * k).floor()); if a < 0.0 || b < 0.0 || a as usize >= self.w || b as usize >= self.h { return None; } let i = (b as usize * self.w + a as usize) * 4; Some((self.px[i] as u32 * 29 + self.px[i + 1] as u32 * 150 + self.px[i + 2] as u32 * 77) >> 8) }
    fn crop(&self, r: Rect) -> Option<Pic> { let k = self.scale(); let r = r.cut(self.at); let (x, y) = (((r.x - self.at.x) * k).round() as usize, ((r.y - self.at.y) * k).round() as usize); let (w, h) = (((r.w * k).round() as usize).min(self.w.saturating_sub(x)), ((r.h * k).round() as usize).min(self.h.saturating_sub(y))); if w < 4 || h < 4 { return None; } let mut px = Vec::with_capacity(w * h * 4); for j in y..y + h { px.extend_from_slice(&self.px[(j * self.w + x) * 4..(j * self.w + x + w) * 4]); } Some(Pic { w, h, px, at: Rect { x: self.at.x + x as f64 / k, y: self.at.y + y as f64 / k, w: w as f64 / k, h: h as f64 / k } }) }
    /// Dark letters on a light ground, with all shades kept.
    fn turned(&self) -> Pic { let mut p = self.clone(); for c in p.px.chunks_exact_mut(4) { let g = 255 - c[0].max(c[1]).max(c[2]); c[0] = g; c[1] = g; c[2] = g; } p }
    /// This picture with the start of another one right behind it. The two must be equally high.
    fn beside(&self, o: &Pic) -> Option<Pic> { if self.h != o.h { return None; } let n = o.w.min((60.0 * o.scale()) as usize); let w = self.w + n; let mut px = Vec::with_capacity(w * self.h * 4); for y in 0..self.h { px.extend_from_slice(&self.px[y * self.w * 4..(y + 1) * self.w * 4]); px.extend_from_slice(&o.px[y * o.w * 4..(y * o.w + n) * 4]); } Some(Pic { w, h: self.h, px, at: Rect { w: w as f64 / self.scale(), ..self.at } }) }
    /// Only what is really bright, as dark letters on white. The text boxes let numbers and signs behind them shine through a little, which would be read as part of a line.
    fn bright(&self) -> Pic { let mut p = self.clone(); for c in p.px.chunks_exact_mut(4) { let v = c[0].max(c[1]).max(c[2]) as i32; let g = 255 - ((v - 110) * 255 / 120).clamp(0, 255) as u8; c[0] = g; c[1] = g; c[2] = g; } p }
}
/// Everything the reader does to the computer. The tests put a made-up game behind it. All places are in points of the game's own layout, from the top left of the game.
pub trait Hands {
    fn size(&self) -> (f64, f64); fn full(&self) -> bool; fn ready(&mut self) -> bool; fn raise(&mut self); fn front(&self) -> bool; fn disturbed(&self) -> bool; fn rest(&mut self, s: f64);
    /// Large window on or off; false when Windows did not do it.
    fn fill(&mut self, on: bool) -> bool;
    /// Seconds since the person last touched the mouse or keyboard.
    fn idle(&self) -> f64;
    /// Pixels per point now, and what else it could be. The game may or may not follow the display scale of Windows, so this is found out by looking.
    fn scales(&self) -> (f64, Vec<f64>); fn set_scale(&mut self, k: f64);
    fn shot(&mut self, r: Rect) -> Option<Pic>; fn text(&mut self, p: &Pic) -> Vec<Line>;
    /// Several readings of one short text, each made in another way. `hard`: with more tries when little comes out.
    fn read(&mut self, p: &Pic, hard: bool) -> Vec<String>;
    fn point(&mut self, x: f64, y: f64); fn click(&mut self, x: f64, y: f64); fn wheel(&mut self, n: i32); fn view_key(&mut self);
}
/// Where things are in the game. The page sends these so they can be corrected without a new program.
pub struct Places { icon: f64, first: f64, buff_y: f64, menu_y: f64, panel_w: f64, panel_top: f64, gear_x: f64, gear_y: f64, gear_step: f64, menus: HashMap<String, f64> }
impl Places { pub fn new(d: &Value) -> Places { let n = |k: &str, v: f64| d[k].as_f64().filter(|x| x.is_finite()).unwrap_or(v); Places { icon: n("icon", 38.0).max(10.0), first: n("first", 18.0), buff_y: n("buff_y", 77.0), menu_y: n("menu_y", 127.0), panel_w: n("panel_w", 308.0), panel_top: n("panel_top", 170.0), gear_x: n("gear_x", 277.0), gear_y: n("gear_y", 16.0), gear_step: n("gear_step", 31.2), menus: d["menus"].as_object().map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect()).unwrap_or_else(|| HashMap::from([("inventory".into(), 28.0), ("stats".into(), 252.0)])) } } }
fn norm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }
fn letters(s: &str) -> usize { s.chars().filter(|c| c.is_alphabetic()).count() }
fn order(l: &mut [Line]) { l.sort_by(|a, b| a.y.total_cmp(&b.y)); let mut i = 0; while i < l.len() { let mut j = i + 1; while j < l.len() && l[j].y - l[i].y <= 5.0 { j += 1; } l[i..j].sort_by(|a, b| a.x.total_cmp(&b.x)); i = j; } }
type R<T> = Result<T, String>;
const MORE: &[&str] = &["Red Blue White Colorless Tabby Buoyant Bee Bees Passive Player Movespeed Jump Power Defense Loot Luck Attack Total Gather Convert Conversion Amount Unique Instant Critical Chance Pollen From Tokens Honey Per At Hive Field Energy Max Haste Needs Bubble Bomb Bombs Bonus Ability Token Lifespan Capacity Multiplier Base Scratch Totals Star Amulet Moon Supreme King Beetle Shell Nectar"];
const LOST: &str = "I could not see the Roblox window any more.";
pub struct Reader<'a, H: Hands> { pub h: &'a mut H, at: Places, words: word::Words, pub stop: Arc<AtomicBool>, say: Box<dyn FnMut(&str, f64) + 'a>, armed: bool, pub pages: Vec<Value>, pub notes: Vec<String>, pub hive: Option<Pic>, found: Option<bool>, tries: u32, fitted: bool }
impl<'a, H: Hands> Reader<'a, H> {
    /// `words`: names the page knows. The names of the stats and a few more words of the game are added.
    pub fn new(h: &'a mut H, at: Places, words: &[String], stop: Arc<AtomicBool>, say: impl FnMut(&str, f64) + 'a) -> Self { let names = crate::reader::stat_names(); let words = word::Words::new(words.iter().map(|x| x.as_str()).chain(names.iter().filter(|x| !x.0.contains(':')).map(|x| x.0.as_str())).chain(MORE.iter().copied())); Reader { h, at, words, stop, say: Box::new(say), armed: false, pages: vec![], notes: vec![], hive: None, found: None, tries: 0, fitted: false } }
    fn stopped(&self) -> bool { self.stop.load(Ordering::SeqCst) }
    fn check(&self) -> R<()> { if self.stopped() { return Err("Stopped.".into()); } if !self.armed { return Ok(()); } if !self.h.front() { return Err("Another window came to the front, so I stopped.".into()); } if self.h.disturbed() { return Err("You moved the mouse or pressed Esc, so I stopped.".into()); } Ok(()) }
    fn rest(&mut self, s: f64) -> R<()> { self.check()?; self.h.rest(s); self.check() }
    fn all(&self) -> Rect { let (w, h) = self.h.size(); Rect { x: 0.0, y: 0.0, w, h } }
    fn shot(&mut self, r: Rect) -> R<Pic> { self.check()?; let r = r.cut(self.all()); if r.w < 1.0 || r.h < 1.0 { return Err(LOST.into()); } let p = self.h.shot(r).ok_or(LOST)?; self.check()?; Ok(p) }
    fn look(&mut self, r: Rect) -> R<Vec<Line>> { let p = self.shot(r)?; let mut l = self.h.text(&p); order(&mut l); Ok(l) }
    /// The open menu. In a narrow window the hotbar covers its lowest rows, so those are left out.
    fn panel(&self) -> Rect { let (w, h) = self.h.size(); let y = self.at.panel_top; let low = if w / 2.0 - 265.0 < self.at.panel_w { 125.0 } else { 85.0 }; Rect { x: 0.0, y, w: self.at.panel_w, h: (h - y - low).max(100.0) } }
    /// The only two things that may be clicked.
    fn menu(&mut self, name: &str) -> R<()> { let Some(x) = self.at.menus.get(name).copied().filter(|x| ["inventory", "stats"].contains(&name) && (10.0..=290.0).contains(x) && (95.0..=150.0).contains(&self.at.menu_y)) else { return Ok(()) }; self.check()?; self.h.click(x, self.at.menu_y); self.rest(0.25)?; let p = self.panel(); self.h.point(self.at.panel_w / 2.0, p.y + p.h / 2.0); self.rest(0.45) }
    /// Whether Bee Swarm is already open, so that nobody is moved to another server.
    fn is_open(&mut self) -> bool { (self.say)("Looking for Bee Swarm", 0.02); if !self.h.ready() { return false; } self.h.raise(); for _ in 0..2 { if self.stopped() { return false; } if self.h.ready() { let a = self.all(); if self.look(a).map(|l| playing(&l)).unwrap_or(false) { return true; } } self.h.rest(0.8); } false }
    /// Everything at once. `join` opens the game when it is not open yet.
    pub fn run(&mut self, join: Option<&mut dyn FnMut()>) -> R<()> {
        let joins = join.is_some(); let open = joins && self.is_open(); if let Some(j) = join { if !open && !self.stopped() { (self.say)("Opening Bee Swarm", 0.02); j(); } } self.wait_for_game(if joins { 240.0 } else { 25.0 }, if !joins { 4.0 } else if open { 30.0 } else { 120.0 })?;
        self.hands_off()?; self.h.raise(); self.enlarge(); if !self.h.full() { self.notes.push("Windows did not make the Roblox window larger, so I read it as it is. You can maximize it yourself and read again.".into()); } self.h.rest(0.9); self.fit()?;
        self.aside(); self.h.rest(0.3); self.armed = true; self.check()?; let (w, _) = self.h.size(); let l = self.look(Rect { x: 0.0, y: 0.0, w, h: 60.0 })?; self.page("top", &l);
        (self.say)("Reading your buffs", 0.12); self.buffs()?;
        (self.say)("Reading your stats", 0.35); self.list("stats")?;
        (self.say)("Reading your items", 0.55); self.list("inventory")?;
        (self.say)("Looking at your hive", 0.92); self.view()?; self.armed = false;
        if self.found == Some(false) && self.h.full() { (self.say)("Putting the window back", 0.98); self.h.fill(false); } Ok(())
    }
    fn page(&mut self, kind: &str, l: &[Line]) { self.pages.push(json!({"kind": kind, "lines": l.iter().map(Line::json).collect::<Vec<_>>()})); }
    /// The pointer goes where no icon is.
    fn aside(&mut self) { let (w, h) = self.h.size(); self.h.point(w * 0.45, h * 0.62); }
    /// A large window first: nothing covers the game then. Roblox can open a new window while it loads, so this is asked again, but not forever.
    fn enlarge(&mut self) { if self.found.is_none() { self.found = Some(self.h.full()); } if self.h.full() || self.tries >= 3 { return; } self.tries += 1; (self.say)("Making the Bee Swarm window larger", 0.04); self.h.raise(); self.h.fill(true); }
    /// The honey counter always stands at the same height of the game's layout, about 40 points down. The scale that puts it there is the right one.
    fn fit(&mut self) -> R<()> {
        let (now, other) = self.h.scales(); if other.len() < 2 { return Ok(()); } let (w, _) = self.h.size();
        for _ in 0..3 { let l = self.look(Rect { x: 0.0, y: 0.0, w, h: 130.0 * other.iter().cloned().fold(1.0, f64::max) / now })?;
            let best = l.iter().filter(|a| { let t = norm(&a.t); (t.contains("honey") || t.contains("pollen")) && t.chars().any(|c| c.is_ascii_digit()) }).flat_map(|a| { let y = (a.y + a.h / 2.0) * now; other.iter().map(move |k| ((y / k - 40.0).abs(), *k)) }).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, k)) = best { self.h.set_scale(k); self.fitted = true; return Ok(()); } self.h.rest(0.7); }
        self.notes.push("I could not see the honey counter, so I may have pointed at the wrong places. If much is missing, set the display scale of Windows to 100% and read again.".into()); Ok(())
    }
    /// Starts only when the person has let go, so that a hand still on the mouse does not stop it at once.
    fn hands_off(&mut self) -> R<()> { let mut t = 0.0; while self.h.idle() < 2.5 { if self.stopped() || self.h.disturbed() { return Err("Stopped.".into()); } if t > 60.0 { return Err("The mouse or keyboard was used the whole time, so I did not start.".into()); } (self.say)("Now let go of the mouse and keyboard", 0.09); self.h.rest(0.5); t += 0.5; } Ok(()) }
    /// Waits for the game, then a while longer until the player stands at their hive. Without a hive it goes on and skips the picture.
    fn wait_for_game(&mut self, seconds: f64, patience: f64) -> R<()> {
        let (mut t, mut seen) = (0.0, -1.0); loop { if self.stopped() || self.h.disturbed() { return Err("Stopped.".into()); }
            if !self.h.ready() && t % 6.0 == 0.0 { self.h.raise(); } else if self.h.ready() && !self.h.front() && t % 6.0 == 0.0 { self.h.raise(); } if self.h.ready() { self.enlarge(); }
            if self.h.ready() { let a = self.all(); if let Ok(l) = self.look(a) { if l.iter().any(|x| at_hive(&x.t)) { return Ok(()); } if seen < 0.0 && playing(&l) { seen = t; } } }
            if seen >= 0.0 { if t - seen >= patience { return Ok(()); } (self.say)("Claim your hive and stand next to it", 0.07); } else { (self.say)("Waiting for Bee Swarm", 0.05); if t >= seconds { return Err("I could not find Bee Swarm on the screen. Open it, claim your hive, and press Read my account again.".into()); } }
            self.h.rest(2.0); t += 2.0; }
    }
    /// Points at every icon of the bar under the honey: buffs, nectar, worn gear and amulets. Each one opens a dark box with its name and bonuses.
    fn buffs(&mut self) -> R<()> {
        let y = self.at.buff_y; let (w, _) = self.h.size(); let before: HashSet<String> = self.look(Rect { x: 0.0, y, w, h: 300.0 })?.iter().map(|l| norm(&l.t)).collect(); let (mut empty, mut x) = (0, self.at.first); let mut last: Vec<String> = vec![];
        while x < w - 10.0 && empty < 5 { self.h.point(x, y); self.rest(0.28)?; let i = self.shot(Rect { x: x - 440.0, y: y - 10.0, w: 880.0, h: 440.0 })?; let mut l = vec![];
            for b in boxes(&i, x, y) { let Some(c) = i.crop(b) else { continue }; l = self.lines(&c, b.x + b.w / 2.0); if l.first().map(|a| letters(&a.t) > 3 && !before.contains(&norm(&a.t))).unwrap_or(false) { break; } l.clear(); }
            if l.is_empty() { empty += 1; } else { empty = 0; let s: Vec<String> = l.iter().map(|a| a.t.clone()).collect(); if s != last { self.page("buff", &l); last = s; } } x += self.at.icon; }
        self.gear()?; self.aside(); self.rest(0.2)?; if !self.pages.iter().any(|p| p["kind"] == "buff") { self.notes.push("No buff showed a text when I pointed at the top left.".into()); } Ok(())
    }
    /// The game shows worn gear and amulets either in the top bar or right of the hotbar, and can change that while you play. There they stand in rows of four, filled from the bottom left. So both places are looked at. Gamepasses stand first and may show nothing that can be read, so it goes on until two rows in a row stay empty, or one row after the first gear.
    fn gear(&mut self) -> R<()> {
        self.aside(); self.rest(0.3)?; let (w, h) = self.h.size(); let title = |p: &Value| norm(p["lines"][0]["t"].as_str().unwrap_or("")); let area = |x: f64, y: f64| Rect { x: x - 420.0, y: y - 380.0, w: 840.0, h: h - y + 380.0 };
        let (sx, sy) = (w / 2.0 + self.at.gear_x, h - self.at.gear_y); let before: HashSet<String> = self.look(area(sx, sy))?.iter().map(|l| norm(&l.t)).collect(); let (mut empty, mut any) = (0, false);
        for n in 0..24 { if empty >= if any { 4 } else { 8 } { break; } let (x, y) = (sx + (n % 4) as f64 * self.at.gear_step, sy - (n / 4) as f64 * self.at.gear_step); if x >= w - 4.0 { continue; } self.h.point(x, y); self.rest(0.32)?;
            let mut l = self.near(x, area(x, y), &before)?; if l.is_empty() { self.rest(0.3)?; l = self.near(x, area(x, y), &before)?; } if l.is_empty() { empty += 1; continue; } (empty, any) = (0, true);
            let t = norm(&l[0].t); if !self.pages.iter().any(|p| p["kind"] == "buff" && title(p) == t) { self.page("buff", &l); } }
        let worn = ["amulet", "guard", "mask", "belt", "boots", "clogs", "hat", "helmet"]; if !self.pages.iter().any(|p| p["kind"] == "buff" && worn.iter().any(|k| title(p).contains(k))) { self.notes.push("I found no gear or amulets, neither in the top bar nor next to the hotbar.".into()); } Ok(())
    }
    /// The text box of an icon at the bottom. It can open upward or be pushed up from the edge, and the floor behind it can be just as dark, so it is found by its text: new lines, one under the other, all with the same middle, on a dark ground.
    fn near(&mut self, px: f64, r: Rect, before: &HashSet<String>) -> R<Vec<Line>> { let i = self.shot(r)?; let b = i.bright(); let l = self.h.text(&b); let dark = |x: f64, y: f64| i.gray(x, y).map(|v| v < 110).unwrap_or(false); let l = stack(l.into_iter().filter(|a| !before.contains(&norm(&a.t)) && dark(a.x - 4.0, a.y + a.h / 2.0) && dark(a.x + a.w + 4.0, a.y + a.h / 2.0)).collect(), px); let (Some(a), Some(z)) = (l.first(), l.last()) else { return Ok(l) };
        // now line by line, and up and down from there as long as lines follow
        let mid = l.iter().map(|a| a.mid()).sum::<f64>() / l.len() as f64; let (y0, y1) = (a.y, z.y + z.h); let Some(c) = i.crop(Rect { x: mid - 210.0, y: y0 - 130.0, w: 420.0, h: y1 - y0 + 260.0 }) else { return Ok(l) }; let all: Vec<Line> = self.lines(&c, mid).into_iter().filter(|a| dark(a.x - 4.0, a.y + a.h / 2.0) && dark(a.x + a.w + 4.0, a.y + a.h / 2.0) && !before.contains(&norm(&a.t))).collect();
        let (mut i, mut j) = match all.iter().position(|a| a.y + a.h > y0) { Some(i) => (i, i), None => return Ok(l) }; while i > 0 && all[i].y - all[i - 1].y < 26.0 { i -= 1; } while j + 1 < all.len() && all[j + 1].y - all[j].y < 26.0 { j += 1; } let g = all[i..=j].to_vec(); Ok(if g.len() >= l.len() { g } else { l }) }
    /// The lines of a text box, each read on its own. Every line of the box is centered; stack numbers of the icons behind it shine through at the side.
    fn lines(&mut self, p: &Pic, mid: f64) -> Vec<Line> { let b = p.bright(); let mut o = vec![]; for r in word::rows(&b, mid) { if (r.x + r.w / 2.0 - mid).abs() > 12.0 { continue; } let e = Rect { x: r.x - 3.0, y: r.y - 2.0, w: r.w + 6.0, h: r.h + 4.0 }; let (Some(c), Some(d)) = (b.crop(e), p.crop(e)) else { continue }; let mut l = self.h.read(&c, false); if l.is_empty() { continue; } l.extend(self.h.read(&d.turned(), false)); if let Some((t, doubt)) = word::vote(&l, &self.words) { o.push(Line { t, x: r.x, y: r.y, w: r.w, h: r.h, doubt }); } } o }
    /// Reads again what the recognition often drops or gets wrong: the numbers of the stats list, and the counts of the items the app asks about. Each once.
    fn again(&mut self, kind: &str, p: &Pic, l: &mut Vec<Line>, done: &mut Done) {
        let (top, low) = (p.at.y + 3.0, p.at.y + p.at.h - 6.0); let heads: Vec<Line> = l.iter().filter(|a| a.y > top && a.y + a.h < low && if kind == "stats" { a.x < 40.0 && a.t.trim_end().ends_with(':') } else { a.x > 100.0 && crate::reader::item(&a.t) }).cloned().collect();
        for mut a in heads { let k = norm(&a.t); let r = if kind == "stats" { a.t = a.t.replace(" :", ":"); if let Some(b) = l.iter_mut().find(|b| b.x == a.x && b.y == a.y) { b.t = a.t.clone(); } Rect { x: (a.x + a.w + 6.0).max(216.0), y: a.y - 4.0, w: 400.0, h: a.h.max(12.0) + 8.0 } } else { Rect { x: 0.0, y: a.y + 28.0, w: 100.0, h: 46.0 } }.cut(p.at); if r.y + r.h > low || r.w < 20.0 { continue; }
            if !done.contains_key(&k) { let Some(c) = p.crop(r) else { continue }; let mut s = self.h.read(&c, true); if kind == "stats" { if let Some(b) = p.crop(Rect { x: a.x - 3.0, y: r.y, w: a.w + 6.0, h: r.h }).and_then(|b| b.beside(&c)) { /* next to its name, a lonely "5%" is seen too */ s.extend(self.h.read(&b, false).iter().filter_map(|t| Some(t.rsplit_once(':')?.1.to_string()))); if s.iter().filter(|t| word::number(t.trim()).is_some()).count() < 3 { if let Some(b) = b.beside(&b) { s.extend(self.h.read(&b, false).iter().filter_map(|t| Some(t.split_once(':')?.1.split_whitespace().next()?.to_string()))); } } } } else { s = s.iter().filter_map(|t| t.split_whitespace().rev().find(|w| w.starts_with(['x', 'X', '×']) && word::number(w).is_some()).map(String::from)).collect(); } let Some(n) = word::vote_number(&s) else { continue }; done.insert(k.clone(), n); }
            let (n, doubt) = done[&k].clone(); let m = a.y + a.h / 2.0; if kind == "stats" { l.retain(|b| b.x < 200.0 || (b.y + b.h / 2.0 - m).abs() > 9.0); l.push(Line { t: n, x: 224.0, y: a.y, w: 40.0, h: a.h, doubt }); } else { l.retain(|b| b.x + b.w > 104.0 || b.y < r.y - 6.0 || b.y > r.y + r.h); l.push(Line { t: n, x: 60.0, y: a.y + 49.0, w: 30.0, h: a.h, doubt }); } }
        order(l);
    }
    /// A picture of the open list, read twice where it matters.
    fn page_of(&mut self, kind: &str, p: Rect, done: &mut Done) -> R<Vec<Line>> { let i = self.shot(p)?; let mut l = self.h.text(&i); order(&mut l); self.again(kind, &i, &mut l, done); Ok(l) }
    /// Opens one menu and reads it from top to bottom. Every row is seen in several pictures, and the reading that came up most often counts.
    fn list(&mut self, kind: &str) -> R<()> {
        let p = self.panel(); let texts = |l: &[Line]| l.iter().map(|a| norm(&a.t)).collect::<Vec<_>>(); let before = self.look(p)?; self.menu(kind)?; let mut now = self.look(p)?; if now.len() < 3 || texts(&now) == texts(&before) { self.menu(kind)?; now = self.look(p)?; }
        if now.len() < 3 { self.notes.push(format!("The {kind} menu did not open.")); return Ok(()); }
        for _ in 0..12 { self.h.wheel(25); self.rest(0.05)?; } self.rest(0.6)?; let mut done = HashMap::new(); let mut page = self.page_of(kind, p, &mut done)?; let (mut off, mut same, mut step, mut end) = (0.0, 0, 1, false); let mut rows: Rows = vec![]; take(&mut rows, &page, off, p);
        for n in 1..=250 { self.h.wheel(-step); self.rest(0.32)?; let next = self.page_of(kind, p, &mut done)?;
            let Some(d) = shift(&page, &next) else { if texts(&next) == texts(&page) || next.is_empty() { same += 1; if same >= 2 { end = !next.is_empty(); break; } } else if step > 1 { self.h.wheel(step); self.rest(0.4)?; step = (step / 2).max(1); } else { off += p.h; take(&mut rows, &next, off, p); page = next; } continue };
            if d < 4.0 { same += 1; if same >= 2 { end = true; break; } continue; } same = 0; off += d; take(&mut rows, &next, off, p); page = next;
            if d < p.h * 0.2 && step < 12 { step += (step / 2).max(1); } else if d > p.h * 0.42 && step > 1 { step = (step * 2 / 3).max(1); } let (t, a) = if kind == "stats" { ("Reading your stats", 0.35) } else { ("Reading your items", 0.55) }; (self.say)(t, a + (n as f64 * 0.006).min(if kind == "stats" { 0.19 } else { 0.35 })); }
        let mut all: Vec<Line> = rows.into_iter().map(|(x, y, l)| { let mut c: HashMap<&str, usize> = HashMap::new(); for a in &l { *c.entry(&a.t).or_default() += 1; } let t = c.iter().max_by_key(|a| (*a.1, *a.0)).unwrap().0.to_string(); let mut a = l.iter().find(|a| a.t == t).unwrap().clone(); a.x = x; a.y = y; a }).collect(); order(&mut all);
        self.pages.push(json!({"kind": kind, "lines": all.iter().map(Line::json).collect::<Vec<_>>(), "end": end})); self.menu(kind) // the same button closes it
    }
    /// Uses the game's own View Hive, if the player stands at the hive.
    fn view(&mut self) -> R<()> { let a = self.all(); if !self.look(a)?.iter().any(|l| norm(&l.t).contains("viewhive")) { self.notes.push("You were not standing at your hive, so there is no picture of it. Scan one yourself under Hive Builder.".into()); return Ok(()); } self.check()?; self.h.view_key(); self.rest(1.6)?; self.hive = self.h.shot(a); self.h.view_key(); self.rest(0.3) }
}
fn at_hive(t: &str) -> bool { let t = norm(t); t.contains("viewhive") || t.contains("makehoney") }
fn playing(l: &[Line]) -> bool { l.iter().any(|a| { let t = norm(&a.t); at_hive(&a.t) || t.contains("claimhive") || (a.y < 160.0 && (t.contains("honey") || t.contains("pollen")) && t.chars().any(|c| c.is_ascii_digit())) }) }
/// Where the dark box can be: right of the pointer, or left of it in the right half of the window. Its corner is at the pointer.
fn boxes(i: &Pic, x: f64, y: f64) -> Vec<Rect> {
    let dark = |x: f64, y: f64| i.gray(x, y).map(|v| v < 100).unwrap_or(false); [1.0, -1.0].iter().filter_map(|d| { let (x0, y0) = (if *d > 0.0 { x + 16.0 } else { x - 4.0 }, y + 3.0); let (mut w, mut t) = (0.0, 0.0); while w < 420.0 && dark(x0 + d * w, y0) { w += 0.5; } while t < 420.0 && dark(x0 + d * 1.5, y0 + t) { t += 0.5; } (w > 45.0 && t > 12.0).then_some(Rect { x: if *d > 0.0 { x0 } else { x0 - w }, y, w, h: t + 2.0 }) }).collect()
}
/// The longest run of centered lines under each other near the pointer.
fn stack(mut l: Vec<Line>, px: f64) -> Vec<Line> {
    l.sort_by(|a, b| a.y.total_cmp(&b.y)); let mut best: Vec<Line> = vec![]; for a in &l { let mut g = vec![a.clone()]; for b in &l { let e = g.last().unwrap(); if b.y > e.y + 6.0 && b.y - e.y < 26.0 && (b.mid() - a.mid()).abs() < 8.0 { g.push(b.clone()); } }
        let x0 = g.iter().map(|b| b.x).fold(f64::MAX, f64::min); let x1 = g.iter().map(|b| b.x + b.w).fold(f64::MIN, f64::max); if g.len() > best.len().max(1) && letters(&a.t) > 3 && x0 < px + 60.0 && x1 > px - 60.0 { best = g; } } best
}
/// Numbers that were read closely, by the text they belong to, and whether they are in doubt.
type Done = HashMap<String, (String, bool)>;
type Rows = Vec<(f64, f64, Vec<Line>)>;
/// Adds a picture of the list to the rows. Rows cut in half at the edges of the picture are not used.
fn take(rows: &mut Rows, l: &[Line], off: f64, p: Rect) { for a in l { if a.y <= p.y + 3.0 || a.y + a.h >= p.y + p.h - 6.0 { continue; } match rows.iter_mut().rev().find(|r| (r.1 - a.y - off).abs() < 7.0 && (r.0 - a.x).abs() < 14.0) { Some(r) => r.2.push(a.clone()), None => rows.push((a.x, a.y + off, vec![a.clone()])) } } }
/// How far the list moved up between two pictures: what most texts seen in both agree on. None when nothing matches.
fn shift(a: &[Line], b: &[Line]) -> Option<f64> {
    let mut v = vec![]; for l in a { let k = norm(&l.t); if k.chars().count() < 3 || a.iter().filter(|x| norm(&x.t) == k).count() != 1 { continue; } let m: Vec<&Line> = b.iter().filter(|x| norm(&x.t) == k && (x.x - l.x).abs() < 6.0).collect(); if m.len() == 1 { v.push(l.y - m[0].y); } }
    if v.is_empty() { return None; } let up: Vec<f64> = v.iter().copied().filter(|x| *x > 3.0).collect(); let mut u = if up.is_empty() { v } else { up }; u.sort_by(f64::total_cmp); Some(u[u.len() / 2])
}
#[cfg(test)] mod tests;
