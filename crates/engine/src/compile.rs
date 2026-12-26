//! Turns a hive + player profile + mechanics values into the numbers the simulator needs.
use crate::db::{Db, Op, Params};
use crate::hive::{active_masks, Hive, EMPTY, MUT_KINDS, NONE, UNKNOWN_MUT};
use crate::stats::{stat, Mods, S};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct GearSet { pub tool: String, pub bag: String, pub mask: String, pub belt: String, pub boots: String, #[serde(default)] pub guards: Vec<String> }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct ExtraMod { #[serde(default)] pub text: String, pub stat: String, pub op: String, pub v: f64, #[serde(default)] pub known: bool }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Sprinkler { pub radius: f64, pub power: f64, pub interval: f64, #[serde(default = "one")] pub count: u32 }
fn one() -> u32 { 1 }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Macro {
    pub pattern: String, #[serde(default = "sm")] pub size: String, #[serde(default)] pub width: u32, #[serde(default = "anch")] pub anchor: [f64; 2], pub gather_minutes: f64, pub bag_return: f64, pub convert_balloon: bool, pub convert_max_minutes: f64, pub to_hive_s: f64, pub to_field_s: f64, #[serde(default)] pub other_min_per_hour: f64,
    /// 0 = follow the pattern only (macro). Above 0 = share of tokens and stars you walk to by hand.
    #[serde(default)] pub active_collect: f64,
    /// By hand only: you keep using Stingers, so Star Saw is always out.
    #[serde(default)] pub stingers: bool,
    /// You keep using Gumdrops in the field, which also start the Gummy Star.
    #[serde(default)] pub gumdrops: bool }
impl Macro { pub fn by_hand(&self) -> bool { self.active_collect > 0.0 } }
fn sm() -> String { "m".into() } fn anch() -> [f64; 2] { [0.5, 0.5] }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct FieldBoost { pub stacks: f64, pub minutes: f64, pub every_minutes: f64 }
#[derive(Clone, Debug, Serialize, Deserialize, Default)] pub struct Start { pub blessing: f64, pub bloat_seconds: f64, /** measure the first hours with these values, in place of a settled long session */ #[serde(default)] pub prepared: bool }
#[derive(Clone, Debug, Serialize, Deserialize, Default)] pub struct Resources { #[serde(default)] pub royal_jelly: f64, #[serde(default)] pub star_treats: f64, #[serde(default)] pub tickets: f64, #[serde(default)] pub mythic_eggs: f64, #[serde(default)] pub mutation_attempts: f64, #[serde(default)] pub honey: f64 }
/// Drives given to the Digital Bee, 0 to 500 of each.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default, PartialEq)] pub struct Drives { #[serde(default)] pub red: f64, #[serde(default)] pub blue: f64, #[serde(default)] pub white: f64, #[serde(default)] pub glitched: f64 }
impl Drives { pub const MAX: f64 = 500.0; pub fn capped(&self) -> Drives { let f = |v: f64| if v.is_finite() { v.clamp(0.0, Self::MAX) } else { 0.0 }; Drives { red: f(self.red), blue: f(self.blue), white: f(self.white), glitched: f(self.glitched) } } pub fn total(&self) -> f64 { self.red + self.blue + self.white + self.glitched } }
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Profile {
    pub id: String, pub name: String, #[serde(default)] pub stage: String, /// blue, red, white, mixed, or empty when not asked yet.
    #[serde(default)] pub color: String, pub hive_size: u32, pub gear: GearSet, #[serde(default)] pub owns_bubble_mask: bool, #[serde(default)] pub passives: Vec<String>, #[serde(default)] pub amulet_mods: Vec<ExtraMod>, #[serde(default)] pub extra_mods: Vec<ExtraMod>,
    /// Ids from buffs.json, kept up for the whole test.
    #[serde(default)] pub buffs: Vec<String>,
    #[serde(default)] pub science_enhancement: f64, #[serde(default)] pub polar_power: f64, #[serde(default)] pub tabby_love: f64, #[serde(default)] pub wealth_clock: f64, #[serde(default)] pub drives: Drives, #[serde(default)] pub nectar_hours: HashMap<String, f64>, pub field: String, pub sprinkler: Sprinkler, pub movespeed: f64, #[serde(rename = "macro")] pub mac: Macro, pub field_boost: FieldBoost, pub start: Start, #[serde(default)] pub resources: Resources, #[serde(default)] pub owned_event_bees: Vec<String>, #[serde(default)] pub observed: HashMap<String, f64>, #[serde(default)] pub unknown: Vec<String>, /// What the game's own stats menu showed when the account was read.
    #[serde(default)] pub game_stats: Vec<serde_json::Value>, /// How much faster the bees convert than the known gear explains (lowest, highest), worked out once when the account was read, and the hive colour then.
    #[serde(default)] pub read_convert: Option<(f64, f64)>, #[serde(default)] pub read_color: String,
    /// What the game showed against the known gear, worked out the same way: pollen, honey per pollen and capacity.
    #[serde(default)] pub read_pollen: Option<f64>, #[serde(default)] pub read_honey: Option<f64>, #[serde(default)] pub read_capacity: Option<f64>, /// Every other stat that was higher in the game than the known gear explains, as bonus lines.
    #[serde(default)] pub read_extra: Vec<ExtraMod>, /// The person says that no buff was running when the account was read, so unexplained multipliers count too.
    #[serde(default)] pub read_steady: bool }
/// Bonus lines that come from exact rolls. A fit made without them has already filled in for them.
impl Profile { pub fn bonuses(&self) -> Vec<ExtraMod> { self.amulet_mods.iter().filter(|m| m.text.starts_with("Star: ")).chain(self.extra_mods.iter()).chain(self.read_extra.iter()).cloned().collect() } }
macro_rules! consts { ($($f:ident = $n:literal),* $(,)?) => { #[derive(Clone, Debug)] pub struct K { $(pub $f: f64),* } impl K { pub fn new(db: &Db, p: &Params) -> K { K { $($f: p.get(db, $n)),* } } } pub const USED: &[&str] = &[$($n),*]; } }
consts! { scale="scale.pollen", scale_cap="scale.capacity", scale_conv="scale.convert", bt_conv="bloat.convert", uniq_first="balloon.unique_first", lvl_gather="bee.level_gather", lvl_convert="bee.level_convert", lvl_energy="bee.level_energy", lvl_speed="bee.level_speed", gifted="bee.gifted_mult", e_gather="bee.energy_per_gather", sleep="bee.sleep_time", sleep_trip="bee.sleep_trip", gather_radius="bee.gather_radius", match_color="bee.match_color", like="bee.like_field", pickup="token.pickup_radius", tok_miss="token.miss",
 insp_life="token.inspire_life", insp_first="inspire.first", insp_max="inspire.max_stacks", insp_mult="inspire.max_mult", blue_per="blue_boost.per", blue_max="blue_boost.max", blue_dur="blue_boost.dur", red_per="red_boost.per", red_max="red_boost.max", red_dur="red_boost.dur", white_per="white_boost.per", white_max="white_boost.max", white_dur="white_boost.dur",
 focus_per="focus.per", focus_max="focus.max", focus_dur="focus.dur", haste_per="haste.per", haste_max="haste.max", haste_dur="haste.dur", melody_per="melody.per", melody_max="melody.max", melody_dur="melody.dur", baby_per="baby_love.per", baby_max="baby_love.max", baby_dur="baby_love.dur", bear_per="bear_morph.per", bear_max="bear_morph.max", bear_dur="bear_morph.dur", combo_per="bomb_combo.per", combo_max="bomb_combo.max", combo_dur="bomb_combo.dur", rage_per="rage.per", rage_max="rage.max", rage_dur="rage.dur",
 mother="bear.mother_mult", rare_bear="bear.rare_chance", puppy_speed="puppy_love.speed", puppy_gather="puppy_love.gather", tabby_cp="tabby.crit_power", tabby_cc="tabby.crit_chance", pmark="mark.pollen_per", hmark="mark.honey_per", mark_max="mark.max", mark_spread="mark.spread", crit_base="crit.base_power", super_base="crit.super_power", crit_bubbles="crit.bubbles",
 buzz="bomb.buzz", cbomb="bomb.color", bomb_lvl="bomb.level", bomb_small="bomb.small", bomb_large="bomb.large", bub_n="bubble.flowers", bub_r="bubble.red", bub_w="bubble.white", bub_b="bubble.blue", bub_gift="bubble.per_gifted", bub_lvl="bubble.per_level", bub_life="bubble.life", bub_touch="bubble.touch_radius", bub_regrow="bubble.regrow", bub_gold="bubble.gold_boost",
 g_tad="gather.tadpole", g_tad_g="gather.tadpole_g", g_bub="gather.bubble", g_bub_g="gather.bubble_g", g_fire="gather.fire", g_fire_g="gather.fire_g", g_dem="gather.demon", g_dem_g="gather.demon_g", frog_life="frog.life", frog_life_l="frog.life_level", frog_g="frog.gifted", frog_gl="frog.gifted_level", frog_hop="frog.hop", frog_studs="frog.hop_studs", frog_reach="frog.token_radius",
 bal_blue="balloon.blue_cap", bal_gold="balloon.gold_cap", bal_lvl="balloon.cap_level", bal_life="balloon.life", bal_life_l="balloon.life_level", inflate="balloon.inflate", inflate_max="balloon.max_inflations", gold="balloon.gold", gold_l="balloon.gold_level", bal_r="balloon.radius", bal_gr="balloon.gold_radius", bal_spread="balloon.spread", bal_drift="balloon.drift", divert="balloon.divert", defl_k="balloon.deflate_k", defl_p="balloon.deflate_p", party_tok="balloon.party_tokens", party_cd="balloon.party_cd", aura="aura.per", aura_max="aura.max",
 bl_full="blessing.full", bl_exp="blessing.exp", bl_cap="blessing.cap", bl_honey="blessing.honey", bl_dur="blessing.dur", ps_need="popstar.need", ps_cd="popstar.cd", ps_dur="popstar.dur", ps_base="popstar.base", ps_per="popstar.per_pop", ps_max="popstar.max", ps_ic="popstar.instant", ps_end="popstar.end_bubbles", bt_start="bloat.start", bt_pop="bloat.pop", bt_gold="bloat.gold", bt_full="bloat.full", bt_max="bloat.max", bt_exp="bloat.exp",
 st_need="star.need", st_cd="star.cd", st_n="star.count", st_flat="star.flat", st_share="star.share", st_pollen="star.pollen", st_gift="star.per_gifted", st_spread="star.spread", st_r="star.radius", st_fall="star.fall", lob_counts="lob.counts", bomb_copy="combo.bomb_copy", dr_need="drain.need", dr_cd="drain.cd", dr_flat="drain.flat", dr_blue="drain.per_blue", dr_gift="drain.per_gifted", sm_need="storm.need", sm_cd="storm.cd", sm_hits="storm.hits", sh_flat="shuriken.flat", sh_share="shuriken.share", sh_range="shuriken.range", sh_hits="shuriken.hits", bb_need="bbomb.need", bb_cd="bbomb.cd", bb_n="bbomb.count", co_n="coconut.count", co_r="coconut.radius",
 pool="flower.pool", regrow="flower.regrow", sprink="flower.sprinkler", pool_tier="flower.pool_tier", nap_shocked="bee.sleep_shocked", tier2="flower.tier2", tier3="flower.tier3", polltime="flower.polltime", max_tier="flower.max_tier", fl_n="flame.flowers", fl_life="flame.life", goo="goo.honey", lob_n="lob.bounces", lob_catch="lob.catch", lob_spread="lob.spread", lob_reach="lob.reach", lob_alone="lob.alone", dupe_life="dupe.life", fuzz_p="fuzz.pollinate", haze_n="haze.flowers", haze_dur="haze.dur", haze_cd="haze.cd", shim="shimmer.base", shim_l="shimmer.level", buoy_conv="buoyant.balloon_convert", conv_start="convert.start", science="convert.science", polar="energy.polar", nectar_exp="nectar.exp",
 sc_need="scorch.need", sc_dur="scorch.dur", sc_cd="scorch.cd", sc_base="scorch.base", sc_top="scorch.top", sc_full="scorch.full", sc_rate="scorch.rate", sc_ic="scorch.flame", heat_base="heat.base", heat_top="heat.top", heat_full="heat.full", heat_r="heat.radius",
 tg_r="target.radius", tg_wait="target.wait", prec_per="precision.per", prec_max="precision.max", prec_dur="precision.dur", pmk_per="precise_mark.per", lvl_attack="bee.level_attack", dh_first="darkheat.instant", dh_per="darkheat.per", dh_pow="darkheat.power", dh_max="darkheat.max", df_n="darkflame.flowers", df_sc="darkflame.scorch", ff_flat="fuel.flat", ff_share="fuel.share", ff_life="fuel.life", ff_dur="fuel.dur",
 xf_need="xflame.need", xf_cd="xflame.cd", ig_need="ignite.need", sc_links="scorch.links", sc_links_top="scorch.links_top", sc_any="scorch.any", saw="saw.pollen", saw_att="saw.attack", cs_need="scatter.need", cs_cd="scatter.cd", cs_share="scatter.share", gm_need="morph.need", gm_dur="morph.dur", gm_gather="morph.gather", tg_lvl="target.level", fl_red="flame.per_red", fl_gift="flame.per_gifted", goo_size="goo.size", goo_life="goo.life", goo_trail="goo.trail", gb_per="gball.per", gb_full="gball.full", gb_dur="gball.dur", gb_white="gball.white", gb_life="gball.life", gb_speed="gball.speed", gb_r="gball.radius", gc_goo="gcombo.goo", gc_dur="gcombo.dur", gs_p="gstar.chance", gs_need="gstar.need", gs_cd="gstar.cd", gs_dur="gstar.dur", gs_top="gstar.top", gs_grow="gstar.grow", gs_end="gstar.end", gd_every="gumdrop.every", gd_n="gumdrop.flowers", scale_honey="scale.honey", h_marks="hand.marks", h_targets="hand.targets",
 drv_red="drive.red", drv_blue="drive.blue", drv_white="drive.white", drv_glitch="drive.glitched", drv_dupe="drive.dupe", drv_all="drive.all_dupe", cor_dur="corrupt.dur", cor_dur_l="corrupt.dur_level", cor_base="corrupt.base", cor_g="corrupt.glitched", cor_c="corrupt.color", cor_p="corrupt.chance", cor_p_top="corrupt.chance_top", cor_m="corrupt.pollen", cor_m_top="corrupt.pollen_top", cor_i="corrupt.instant", cor_i_top="corrupt.instant_top", sm_every="smile.every", sm_fast="smile.fast", sm_n="smile.flowers", h_window="hand.window" }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)] #[repr(u8)]
pub enum A { BlueBomb, BlueBombPlus, RedBomb, RedBombPlus, BuzzBomb, BuzzBombPlus, BlueBoost, RedBoost, WhiteBoost, Haste, Focus, Rage, TokenLink, PollenMark, PollenMarkPlus, HoneyMark, HoneyMarkPlus, BabyLove, Melody, HoneyGift, HoneyGiftPlus, Triangulate, MarkSurge, Inferno, FlameFuel, SummonFrog, Inflate, Party, TargetPractice, FuzzBombs, PollenHaze, Beamstorm, Scratch, TabbyLove, Fetch, PuppyLove, BearMorph, BluePulse, RedPulse, BlueSync, RedSync, FestiveGift, Glob, Gumdrop, Impale, RainCloud, Tornado, Glitch, MapCorruption, MindHack, FestiveMark, Snowglobe, Inspire,
    ShootingStar, Bubble, Flame }
pub const ANAMES: [&str; 56] = ["blue_bomb","blue_bomb_plus","red_bomb","red_bomb_plus","buzz_bomb","buzz_bomb_plus","blue_boost","red_boost","white_boost","haste","focus","rage","token_link","pollen_mark","pollen_mark_plus","honey_mark","honey_mark_plus","baby_love","melody","honey_gift","honey_gift_plus","triangulate","mark_surge","inferno","flame_fuel","summon_frog","inflate_balloons","surprise_party","target_practice","fuzz_bombs","pollen_haze","beamstorm","scratch","tabby_love","fetch","puppy_love","bear_morph","blue_pulse","red_pulse","blue_bomb_sync","red_bomb_sync","festive_gift","glob","gumdrop_barrage","impale","rain_cloud","tornado","glitch","map_corruption","mind_hack","festive_mark","snowglobe_shake","inspire","shooting_star","bubble","flame"];
pub fn ability(n: &str) -> Option<A> { ANAMES.iter().position(|x| *x == n).map(|i| unsafe { std::mem::transmute::<u8, A>(i as u8) }) }
impl A { pub fn name(self) -> &'static str { ANAMES[self as usize] } pub fn is_bomb(self) -> bool { (self as u8) <= A::BuzzBombPlus as u8 } pub fn is_boost(self) -> bool { matches!(self, A::BlueBoost | A::RedBoost | A::WhiteBoost) } pub fn is_mark(self) -> bool { matches!(self, A::PollenMark | A::PollenMarkPlus | A::HoneyMark | A::HoneyMarkPlus | A::FestiveMark) }
    /// Tokens bees also make in combat; these charge X-Flame.
    pub fn is_battle(self) -> bool { matches!(self, A::Haste | A::Focus | A::Rage | A::TokenLink | A::BabyLove | A::Melody | A::Inferno | A::FlameFuel | A::SummonFrog | A::TargetPractice | A::BearMorph | A::Impale | A::Tornado | A::Glitch | A::MindHack | A::Snowglobe) }
    pub fn is_red(self) -> bool { matches!(self, A::RedBomb | A::RedBombPlus | A::RedBoost | A::Rage | A::Inferno | A::FlameFuel | A::TargetPractice | A::RedPulse | A::RedSync) } }
#[derive(Clone, Copy, Debug)] pub struct AbilityC { pub kind: A, pub cd: f64, pub retry: f64, pub chance: f64, pub life: f64 }
/// Buffs that stack, in a fixed order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(usize)] pub enum Bf { Blue, Red, White, Focus, Haste, Melody, Baby, Combo, Rage, Inspire, Puppy, Tabby, Surge, Sync, Snow, Precision, Fuel, Morph }
pub const BUFFS: usize = 18; pub const BNAMES: [&str; BUFFS] = ["blue_boost","red_boost","white_boost","focus","haste","melody","baby_love","bomb_combo","rage","inspire","puppy_love","tabby_blessing","coconut_surge","bomb_sync","snowglobe","precision","flame_fuel","gummy_morph"];
#[derive(Clone, Debug)] pub struct BeeC { pub slot: usize, pub species: usize, pub color: usize, pub level: f64, pub gifted: bool, pub rarity: u8, pub gather: f64, pub gather_time: f64, pub speed: f64, pub energy: f64, pub attack: f64, pub convert: f64, pub convert_s: f64, pub abil: Vec<AbilityC>, pub bubble: f64, pub flame: f64, pub fuzzy: bool, pub pollen_mult: f64, pub own_instant: f64, pub crit: f64, pub ability_mut: bool, pub triggers: Vec<(A, f64, u32)>, /** its sleep compared with other bees */ pub nap: f64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum On { Ability(A), AnyBomb, BubblePop, GoldPop, FrogDespawn, GiftedFrogDespawn, Drain, Coconut, Swing, ShurikenPop, LobOnBalloon, DarkFlame }
#[derive(Clone, Debug)] pub struct Trigger { pub on: On, pub act: A, pub p: f64, pub n: u32, pub combo: usize }
#[derive(Clone, Debug)] pub struct Grant { pub buff: usize, pub stat: S, pub mult: bool, pub v: f64, pub per_stack: bool }
#[derive(Clone, Debug)] pub struct Tool { pub flowers: usize, pub per: [f64; 3], pub time: f64, pub shuriken: u32, /// The Dark Scythe: flames it hits turn into dark flames.
    pub dark: bool, /// The Gummyballer: swings soak up goo until a ball launches.
    pub gummy: bool }
#[derive(Clone, Debug)] pub struct Compiled {
    pub k: K, pub bees: Vec<BeeC>, pub mods: Mods, pub active: Vec<usize>, pub active_slots: Vec<Vec<usize>>, pub triggers: Vec<Trigger>, pub grants: Vec<Grant>, pub boost_plus: [f64; 3], pub buff_max: [f64; BUFFS], pub buff_dur: [f64; BUFFS], pub bear_dur: f64, pub mark_max: f64, pub pmark_dur: f64, pub hmark_dur: f64, pub field_boost_extra: f64,
    pub tool: Tool, pub passives: Passives, pub gifted_types: usize, pub gifted_blue: usize, pub blue_bees: usize, pub red_bees: usize, pub gifted_red: usize, pub flame_bees: f64, pub goo_trail: bool, pub gummy_star: bool, pub white_types: f64, pub gummy: Option<usize>, pub precise_attack: f64, pub convert_total: f64, pub convert_bag_s: f64, pub convert_bal_s: f64, pub shimmer_bag: f64, pub shimmer_bal: f64, pub scratch_poll: bool, pub epic_auto: bool, pub mythic_copy: f64, pub any_copy: f64, pub link_dead: bool, pub mark_star: f64, pub bomb_copy: bool, pub ability_rate: f64,
    pub fw: usize, pub fh: usize, pub fcol: [f64; 3], pub main: usize, pub field_seed: u64, pub path: Vec<(f64, f64)>, pub path_step: f64, pub anchor: (f64, f64), pub speed: f64, /** How strongly Glitch corrupts this field, 0 to 1, and the slot of the best Digital Bee */ pub corrupt: f64, pub digital: Option<usize>, pub prof: Profile, pub notes: Vec<String> }
#[derive(Clone, Copy, Debug, Default)] pub struct Passives { pub pop_star: bool, pub star_shower: bool, pub drain: bool, pub bubble_bombs: bool, pub storm: bool, pub inspire_coco: bool, pub coco_haste: bool, pub scorch: bool, pub x_flame: bool, pub ignite: bool, pub star_saw: bool, pub coin_scatter: bool, pub gummy_morph: bool }
fn color_ix(c: &str) -> usize { match c { "red" => 0, "blue" => 2, _ => 1 } }
fn apply(m: &mut Mods, op: &Op, field: &str, notes: &mut Vec<String>) { add(m, &op.stat, &op.op, op.v, field, notes) }
fn add(m: &mut Mods, name: &str, op: &str, v: f64, field: &str, notes: &mut Vec<String>) {
    if let Some((base, f)) = name.split_once(':') { if f == field { m.add(if base == "field_capacity" { S::FieldCap } else { S::FieldPollen }, op, v); } return; }
    match stat(name) { Some(s) => m.add(s, op, v), None => { if !["loot_luck", "bond", "movement_collection", "instant_pulse", "lob_speed"].contains(&name) { notes.push(format!("stat {name} is not used by the simulator")); } } }
}
/// What the game's own stats menu says about an account, compared once with what the known hive and gear give. The rest comes from badges, stickers,
/// cubs, passes and other bonuses the person never typed in. It belongs to the account, so it stays when the hive or gear changes.
#[derive(Clone, Debug, Default, Serialize)] pub struct Reading { /// Range of the convert factor: from the Convert Rate, and from the Convert Total.
    pub convert: Option<(f64, f64)>, pub pollen: Option<f64>, pub honey: Option<f64>, pub capacity: Option<f64>, /// One bonus line for every other stat that was higher in the game.
    pub extra: Vec<ExtraMod>, /// Nectars that cannot have been running, because the game showed less than they alone would give.
    pub nectar_off: Vec<String>, /// False when the known hive and gear give more than the game showed in several stats: then they are not the ones that were worn at the reading.
    pub fits: bool }
/// The account factors for a hive that is not matched to real honey, for a share x from 0 to 1 of the uncertainty: convert, pollen, honey per pollen, capacity.
/// Badges and stickers add up with other bonuses, and those lines always count. A multiplier nobody can explain is what a buff looks like that ran during the reading:
/// in the one account this was checked with, they did not match the logged honey. So multipliers only count when the person says that no buff was running.
/// Converting is in between: with the gear alone it was too slow.
pub fn read_scales(p: &Profile, x: f64) -> [(&'static str, f64); 4] {
    let on = |v: Option<f64>| v.filter(|v| p.read_steady && *v > 0.0).unwrap_or(1.0); let conv = p.read_convert.filter(|(a, b)| *a > 0.0 && b >= a).map_or(1.0, |(a, b)| { let (a, b) = if p.read_steady { (a, b) } else { (a.min(1.0), a.max(1.0)) }; a * (b / a).powf(x) });
    [("scale.convert", conv), ("scale.pollen", on(p.read_pollen)), ("scale.honey", on(p.read_honey)), ("scale.capacity", on(p.read_capacity))]
}
/// Stats shown as (1 + bonuses) x multipliers. Badge bonuses add up with the others.
const SHOWN_MULT: [(&str, S); 15] = [("red_pollen", S::RedPollen), ("white_pollen", S::WhitePollen), ("blue_pollen", S::BluePollen), ("tool_pollen", S::Tool), ("gather_pollen", S::Gather), ("ability_pollen", S::Ability), ("bomb_pollen", S::Bomb), ("buzz_bomb_pollen", S::BuzzBomb), ("red_bomb_pollen", S::RedBomb), ("blue_bomb_pollen", S::BlueBomb), ("bubble_pollen", S::Bubble), ("flame_pollen", S::Flame), ("lob_pollen", S::Lob), ("honey_from_tokens", S::HoneyTokens), ("goo", S::Goo)];
/// Stats shown as a plain sum of bonuses.
const SHOWN_SUM: [(&str, S); 9] = [("crit_chance", S::CritChance), ("supercrit_chance", S::SuperChance), ("instant", S::Instant), ("instant_white", S::InstantWhite), ("instant_red", S::InstantRed), ("instant_blue", S::InstantBlue), ("instant_bomb", S::InstantBomb), ("instant_flame", S::InstantFlame), ("unique_instant", S::UniqueInstant)];
pub fn read_account(db: &Db, h: &Hive, prof: &Profile, params: &Params) -> Reading {
    let mut p = prof.clone(); p.read_extra.clear(); let mut out = Reading::default();
    let get = |id: &str| prof.game_stats.iter().find(|x| x["id"] == id).and_then(|x| x["v"].as_f64()); let named = |n: &str| prof.game_stats.iter().find(|x| x["name"].as_str().map_or(false, |y| y.eq_ignore_ascii_case(n))).and_then(|x| x["v"].as_f64());
    let made = |p: &Profile| compile(db, h, p, params).ok();
    // Missing bonuses can only add. A nectar that alone pushes a stat above what the game showed was not running at that moment.
    for n in ["motivating", "refreshing", "satisfying", "invigorating", "comforting"] { if p.nectar_hours.get(n).copied().unwrap_or(0.0) <= 0.0 { continue; } let mut q = p.clone(); q.nectar_hours.insert(n.into(), 0.0); let (Some(a), Some(b)) = (made(&p), made(&q)) else { return out };
        let over = SHOWN_MULT.iter().map(|x| (x.0, a.mods.m(x.1), b.mods.m(x.1))).chain(SHOWN_SUM.iter().map(|x| (x.0, a.mods.a(x.1), b.mods.a(x.1)))).chain([("ability_rate", a.ability_rate, b.ability_rate), ("honey_at_hive", a.mods.m(S::HoneyHive), b.mods.m(S::HoneyHive)), ("convert_rate", a.mods.m(S::ConvertRate), b.mods.m(S::ConvertRate)), ("convert_at_hive", a.mods.m(S::ConvertHive), b.mods.m(S::ConvertHive))]).any(|(id, with, without)| with > without + 1e-9 && get(id).map_or(false, |v| with > v * 1.01 + 0.006));
        if over { p = q; out.nectar_off.push(n.into()); } }
    let Some(c) = made(&p) else { return out }; let k = &c.k; let r = |id: &str, s: S| get(id).map(|v| v / c.mods.m(s).max(1e-9));
    if let Some(a) = r("convert_rate", S::ConvertRate).filter(|a| (0.3..=20.0).contains(a)) {
        let total = prof.game_stats.iter().find(|x| x["name"].as_str().map_or(false, |n| n.eq_ignore_ascii_case("convert total")) || x["text"].as_str().map_or(false, |n| n.to_lowercase().starts_with("convert total"))).and_then(|x| x["text"].as_str()).and_then(|t| t.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse::<f64>().ok());
        // a total far away from the rate was misread
        let b = total.map(|t| t / c.convert_total.max(1.0)).filter(|b| (a / 3.0..=a * 3.0).contains(b) && (0.3..=20.0).contains(b)).unwrap_or(a); out.convert = Some((a.min(b), a.max(b))); }
    out.pollen = r("pollen", S::Pollen).filter(|x| (0.5..=8.0).contains(x)); out.honey = r("honey_per_pollen", S::HoneyPerPollen).filter(|x| (0.5..=3.0).contains(x));
    // Balloon Blessing at the time is taken out of the capacity, using the honey at hive it gives with it
    let bless = r("honey_at_hive", S::HoneyHive).map_or(0.0, |x| ((x - 1.0) / k.bl_honey).clamp(0.0, 100.0)); out.capacity = named("Base Capacity").zip(named("Capacity Multiplier")).map(|(a, b)| a * b / c.capacity_hub(bless).max(1.0)).filter(|x| (0.5..=6.0).contains(x));
    out.fits = SHOWN_MULT.iter().filter(|x| get(x.0).map_or(false, |v| c.mods.m(x.1) > v * 1.02 + 0.006)).count() < 3;
    let mut push = |stat: &str, op: &str, v: f64| out.extra.push(ExtraMod { text: "Shown by the game".into(), stat: stat.into(), op: op.into(), v, known: true });
    for (id, s) in SHOWN_MULT { if let Some(v) = get(id) { let i = s as usize; let e = v / c.mods.mult[i].max(1e-9) - 1.0 - c.mods.pct[i];
        // exactly the hive bonus of a gifted bee: that bee was in the hive then, so it is no badge
        if db.bees.iter().any(|b| b.gifted_bonus.iter().any(|o| o.stat == id && o.op == "mult" && (v / c.mods.m(s) - o.v).abs() < 0.008) && !c.bees.iter().any(|x| x.gifted && db.bees[x.species].id == b.id)) { continue; }
        if e > 0.012 && v < 4.0 * c.mods.m(s) { push(id, "pct", e); } } }
    for (id, s) in SHOWN_SUM { if let Some(v) = get(id) { let e = v - c.mods.a(s); if e > 0.006 && v < 1.0 { push(id, "pct", e); } } }
    if let Some(v) = get("ability_rate") { let e = v - c.ability_rate; if e > 0.006 && e < 1.0 { push("ability_rate", "pct", e); } }
    if let Some(v) = get("crit_power") { let e = v - (1.0 + k.crit_base + c.mods.a(S::CritPower) + c.mods.mult[S::CritPower as usize] - 1.0); if e > 0.012 && e < 10.0 { push("crit_power", "pct", e); } }
    // Field capacity: what all three colours share is a bonus of the account. Blue on top of that is Bubble Bloat, which also speeds up converting at the hive.
    let caps = [r("red_field_capacity", S::RedFieldCap), r("white_field_capacity", S::WhiteFieldCap), r("blue_field_capacity", S::BlueFieldCap)];
    if let [Some(red), Some(white), Some(blue)] = caps { let all = red.min(white).min(blue).clamp(1.0, 3.0); if all > 1.012 { push("field_capacity", "mult", all); }
        let bloat = if c.passives.pop_star { (blue / all).clamp(1.0, k.bt_max) } else { 1.0 }; if let Some(x) = r("convert_at_hive", S::ConvertHive) { let x = x / if k.bt_conv >= 0.5 { bloat } else { 1.0 }; if x > 1.02 && x < 6.0 { push("convert_at_hive", "mult", x); } } }
    out
}
pub fn compile(db: &Db, h: &Hive, prof: &Profile, params: &Params) -> Result<Compiled, String> { compile_without(db, h, prof, params, &[]) }
/// Same, with some combos switched off (for ablation).
pub fn compile_without(db: &Db, h: &Hive, prof: &Profile, params: &Params, off: &[usize]) -> Result<Compiled, String> {
    let k = K::new(db, params); let mut m = Mods::default(); let mut notes = vec![];
    let field = db.field(&prof.field).ok_or(format!("unknown field {}", prof.field))?;
    // gear
    let mut pas = Passives::default(); let mut names: Vec<String> = prof.passives.clone(); let mut tool = None;
    let g = &prof.gear;
    for id in [&g.tool, &g.bag, &g.mask, &g.belt, &g.boots].into_iter().chain(g.guards.iter()) { if id.is_empty() || id == "none" { continue; } let it = db.gear(id).ok_or(format!("unknown gear {id}"))?; for op in &it.mods { apply(&mut m, op, &field.id, &mut notes); } for p in &it.passives { if p == "bubble_bombs" && id == "diamond-mask" && !prof.owns_bubble_mask { continue; } names.push(p.clone()); } if let Some(t) = &it.tool { tool = Some(t.clone()); } }
    for n in &names { match n.as_str() { "pop_star" => pas.pop_star = true, "star_shower" => pas.star_shower = true, "diamond_drain" => pas.drain = true, "bubble_bombs" => pas.bubble_bombs = true, "petal_storm" => pas.storm = true, "inspire_coconuts" => pas.inspire_coco = true, "coconut_haste" => pas.coco_haste = true, "scorching_star" => pas.scorch = true, "x_flame" => pas.x_flame = true, "ignite" => pas.ignite = true, "star_saw" => pas.star_saw = true, "coin_scatter" => pas.coin_scatter = true, "gummy_morph" => pas.gummy_morph = true, _ => {} } }
    // these passives always come with capacity; accounts saved before 1.5.0 do not list it
    for (id, name, s) in [("scorching_star", "Scorching Star:", S::RedFieldCap), ("gummy_star", "Gummy Star:", S::WhiteFieldCap), ("guiding_star", "Guiding Star:", S::Capacity)] { if prof.passives.iter().any(|p| p == id) && !prof.amulet_mods.iter().any(|x| x.text.starts_with(name)) { m.add(s, "mult", 1.25); } }
    let t = tool.ok_or("the chosen tool has no collection data")?;
    for x in prof.amulet_mods.iter().chain(prof.extra_mods.iter()).chain(prof.read_extra.iter().filter(|x| prof.read_steady || x.op != "mult")) { add(&mut m, &x.stat, &x.op, x.v, &field.id, &mut notes); }
    let on: Vec<&crate::db::Buff> = { let mut v: Vec<&crate::db::Buff> = vec![]; for id in &prof.buffs { let b = db.buffs.iter().find(|b| b.id == *id).ok_or(format!("unknown buff {id}"))?; if !v.iter().any(|x| x.id == b.id) { v.push(b); } } v };
    for b in &on { if let Some(o) = on.iter().find(|o| o.replaces.contains(&b.id)) { notes.push(format!("{} replaces {}, so only {} counts.", o.name, b.name, o.name)); continue; } for op in &b.mods { apply(&mut m, op, &field.id, &mut notes); } }
    m.add(S::ConvertRate, "pct", prof.science_enhancement * k.science); m.add(S::BeeEnergy, "pct", prof.polar_power * k.polar); m.add(S::HoneyPerPollen, "mult", 1.0 + 0.01 * prof.wealth_clock.min(5.0)); m.add(S::ConvertRate, "mult", k.scale_conv); m.add(S::Capacity, "mult", k.scale_cap); m.add(S::HoneyPerPollen, "mult", k.scale_honey);
    for (n, hrs) in &prof.nectar_hours { if *hrs <= 0.0 { continue; } let f = (hrs / 24.0).clamp(0.0, 1.0).powf(k.nectar_exp); if let Some(v) = db.nectar.nectars.get(n) { for (s, lo, hi) in v { let b = lo + (hi - lo) * f; if let Some(s) = s.strip_suffix('+') { add(&mut m, s, "pct", b, &field.id, &mut notes) } else { add(&mut m, s, "mult", b, &field.id, &mut notes) } } } }
    // gifted hive bonuses (one per type) and beequip hive bonuses
    let mut gset = vec![false; db.bees.len()]; for b in h { if b.species != EMPTY && b.gifted { gset[b.species as usize] = true; } }
    for (i, b) in db.bees.iter().enumerate() { if gset[i] { for op in &b.gifted_bonus { apply(&mut m, op, &field.id, &mut notes); } } }
    for b in h { if b.species != EMPTY && b.equip != NONE { for l in &db.beequips[b.equip as usize].hive { if let (Some(s), Some(o)) = (&l.stat, &l.op) { if !l.wax_only { add(&mut m, s, o, (l.lo + l.hi) / 2.0, &field.id, &mut notes); } } } } }
    // combos
    let act: Vec<usize> = active_masks(db, h).into_iter().filter(|p| !off.contains(&(db.placements[*p].combo as usize))).collect(); let mut triggers = vec![]; let mut grants = vec![]; let mut bee_ops: Vec<&Op> = vec![]; let mut gather_tr: Vec<&Op> = vec![];
    let mut buff_max = [k.blue_max, k.red_max, k.white_max, k.focus_max, k.haste_max, k.melody_max, k.baby_max, k.combo_max, k.rage_max, k.insp_max, 1.0, 1.0, 1.0, 1.0, 1.0, k.prec_max, 1.0, 1.0];
    let mut buff_dur = [k.blue_dur, k.red_dur, k.white_dur, k.focus_dur, k.haste_dur, k.melody_dur, k.baby_dur, k.combo_dur, k.rage_dur, k.insp_life, 0.0, 0.0, 2.0, 30.0, 10.0, k.prec_dur, k.ff_dur, k.gm_dur];
    let mut boost_plus = [0.0; 3]; let (mut bear_dur, mut mark_max, mut pd, mut hd, mut fbx) = (k.bear_dur, k.mark_max, 1.0, 1.0, 0.0); let (mut sp, mut ea, mut mc, mut ac, mut ld, mut ms, mut bc) = (false, false, 0.0, 0.0, false, 0.0, false);
    for &pi in &act { let ci = db.placements[pi].combo as usize; for op in &db.combos[ci].ops { match op.k.as_str() {
        "stat" => apply(&mut m, op, &field.id, &mut notes), "bee_stat" => bee_ops.push(op),
        "buff_max" => { if let Some(b) = BNAMES.iter().position(|x| *x == op.buff) { buff_max[b] += op.v } else if op.buff.ends_with("_mark") { mark_max += op.v } else if op.buff == "field_boost" { fbx += op.v } }
        "buff_dur" => { if let Some(b) = BNAMES.iter().position(|x| *x == op.buff) { buff_dur[b] *= op.v } else { match op.buff.as_str() { "pollen_mark" => pd *= op.v, "honey_mark" => hd *= op.v, "bear_morph" => bear_dur *= op.v, _ => {} } } }
        // "an additional 10% Pollen of their color per stack" raises the boost's own number (20% to 30%), not the hive's colour bonus
        "buff_grants" if op.per_stack && op.op == "pct" && matches!((op.buff.as_str(), op.stat.as_str()), ("blue_boost", "blue_pollen") | ("red_boost", "red_pollen") | ("white_boost", "white_pollen")) => { boost_plus[BNAMES.iter().position(|x| *x == op.buff).unwrap()] += op.v }
        "buff_grants" => { if let (Some(b), Some(s)) = (BNAMES.iter().position(|x| *x == op.buff).or((op.buff == "bear_morph").then_some(99)), stat(&op.stat)) { grants.push(Grant { buff: b, stat: s, mult: op.op == "mult", v: op.v, per_stack: op.per_stack }) } }
        "trigger" => { let Some(a) = ability(&op.act) else { notes.push(format!("{}: {} not simulated", db.combos[ci].name, op.text)); continue };
            let on = match op.on.as_str() { "gather" => { gather_tr.push(op); continue } "bomb" => On::AnyBomb, "bubble_pop" => On::BubblePop, "golden_bubble_pop" => On::GoldPop, "frog_despawn" => On::FrogDespawn, "gifted_frog_despawn" => On::GiftedFrogDespawn, "diamond_drain" => On::Drain, "coconut_catch" => On::Coconut, "swing" => On::Swing, "shuriken_pop" => On::ShurikenPop, "lob_land_on_balloon" => On::LobOnBalloon, "dark_flame" => On::DarkFlame, x => match ability(x) { Some(a) => On::Ability(a), None => continue } };
            triggers.push(Trigger { on, act: a, p: op.p, n: op.n.max(1), combo: ci }) }
        "special" => match op.id.as_str() { "scratch_pollinates" => sp = true, "epic_auto" => ea = true, "mythic_copy" => mc = op.v, "any_copy" => ac = op.v, "link_no_collect" => ld = true, "mark_star" => ms = op.v, "bomb_copy" => bc = true, _ => {} },
        _ => {} } } }
    // drives work through the Digital Bee, so they need one in the hive
    let drv = prof.drives.capped(); let has_digital = h.iter().any(|b| b.species != EMPTY && db.bees[b.species as usize].id == "digital"); if has_digital { m.add(S::DupeChance, "flat", k.drv_dupe * drv.glitched / 10.0 + if drv.total() >= 4.0 * Drives::MAX { k.drv_all } else { 0.0 }); }
    // bees
    let ability_rate = 1.0 + m.a(S::AbilityRate); let main = color_ix(&field.main_color); let mut bees = vec![];
    let conv_flat = m.flat[S::ConvertAmount as usize]; let conv_pct = m.m(S::ConvertAmount); let speed_hive = m.m(S::BeeSpeed); let life = m.m(S::TokenLife);
    let sel = |s: &str, b: &crate::db::Bee, g: bool| s == b.id || s == b.rarity || (s == "gifted" && g) || (s == "blue" && b.color == "blue");
    for (slot, b) in h.iter().enumerate() {
        if b.species == EMPTY { continue; } let d = &db.bees[b.species as usize]; let lv = b.level as f64; let l1 = lv - 1.0; let gf = if b.gifted { k.gifted } else { 1.0 };
        let (mut cp, mut cf, mut gp, mut gl, mut ar, mut en, mut spd, mut ins, mut cc, mut apoll) = (1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
        let (mut bub, mut fl, mut spm, mut atf, mut atp) = (0.0, 0.0, 1.0, 0.0, 1.0); let mut extra: Vec<A> = vec![];
        if b.mutation != NONE && b.mutation != UNKNOWN_MUT { let kind = MUT_KINDS[b.mutation as usize]; let q = db.mutations.iter().find(|x| x.kind == kind && x.percent == !matches!(kind, "movespeed")).or(db.mutations.iter().find(|x| x.kind == kind)); if let Some(q) = q { let v = (q.min + q.max_by_level[(b.level as usize - 1).min(24)]) / 2.0; match kind { "convert_amount" => cp += v / 100.0, "gather_amount" => gp += v / 100.0, "ability_rate" => ar += v / 100.0, "energy" => en += v / 100.0, "movespeed" => spd += v, "instant_conversion" => ins += v / 100.0, "critical_chance" => cc += v / 100.0, "attack" => if q.percent { atp += v / 100.0 } else { atf += v }, _ => {} } } }
        if b.equip != NONE { let q = &db.beequips[b.equip as usize]; for l in &q.bee { if l.wax_only { continue; } let v = (l.lo + l.hi) / 2.0; match l.bee_stat.as_deref() { Some("convert_pct") => cp += v, Some("convert_flat") => cf += v, Some("gather_pct") => gp += v, Some("gather_flat") => gl += v, Some("ability_rate") => ar += v, Some("energy_pct") => en += v, Some("bubble_chance") => bub += v, Some("flame_chance") => fl += v, Some("attack_flat") => atf += v, Some("crit_chance") => cc += v, Some("ability_pollen") => apoll += v, _ => {} } } for a in &q.abilities { if a.when == "always" { if let Some(a) = ability(&a.ability) { extra.push(a) } } } }
        for op in &bee_ops { let s = op.sel.as_deref().unwrap_or(""); if sel(s, d, b.gifted) { match op.stat.as_str() { "pollen" => if op.op == "mult" { gp *= op.v; apoll *= op.v } else { gp += op.v; apoll += op.v }, "ability_rate" => ar += op.v, "movespeed" => spm += op.v, _ => {} } } }
        if d.id == "digital" { atf += k.drv_red * drv.red; cf += k.drv_blue * drv.blue; gl += k.drv_white * drv.white; ar += k.drv_glitch * drv.glitched; }
        if b.gifted { gp += m.a(S::GiftedPollen); apoll += m.a(S::GiftedPollen); }
        let tabby = if d.id == "tabby" { 1.0 + 0.01 * prof.tabby_love.min(1000.0) } else { 1.0 };
        let like = if d.likes.contains(&field.id) { k.like } else { 1.0 };
        let gather = (d.gather_amount + gl) * (1.0 + k.lvl_gather * l1) * gf * gp * tabby * like;
        let convert = (d.convert_amount * (1.0 + k.lvl_convert * l1) * gf * tabby + cf) * cp + conv_flat;
        let col = color_ix(&d.color); let cs = [S::RedAttack, S::WhiteAttack, S::BlueAttack][col]; let attack = (d.attack * (1.0 + k.lvl_attack * l1) * gf * atp + atf + m.flat[S::Attack as usize] + m.flat[cs as usize]) * (1.0 + m.pct[S::Attack as usize] + m.pct[cs as usize]) * m.mult[S::Attack as usize];
        let convert_s = convert * conv_pct / d.convert_time * match col { 0 => m.m(S::RedConvert), 2 => m.m(S::BlueConvert), _ => m.m(S::ColorlessConvert) };
        let rate = (ability_rate + ar).max(0.05); let mut abil = vec![];
        let mut push = |a: A| { if let Some(x) = db.ab_ix.get(a.name()).map(|i| &db.abilities[*i]) { if x.gather && x.modelled != "none" && !abil.iter().any(|q: &AbilityC| q.kind == a) { abil.push(AbilityC { kind: a, cd: x.cooldown / rate, retry: x.retry / rate, chance: (x.chance * rate).min(1.0), life: x.lifespan * life }) } } };
        for a in d.abilities.iter().chain(if b.gifted { d.gifted_abilities.iter() } else { [].iter() }) { if let Some(a) = ability(a) { push(a) } } for a in extra { push(a) } if b.gifted { push(A::Inspire) }
        let gb = |a: f64, g: f64| if b.gifted { g } else { a };
        match d.id.as_str() { "tadpole" => bub += gb(k.g_tad, k.g_tad_g), "bubble" => bub += gb(k.g_bub, k.g_bub_g), "fire" => fl += gb(k.g_fire, k.g_fire_g), "demon" => fl += gb(k.g_dem, k.g_dem_g), _ => {} }
        let am = b.mutation == crate::hive::mut_kind("ability_rate");
        let tr = gather_tr.iter().filter(|o| sel(o.sel.as_deref().unwrap_or(""), d, b.gifted) && (o.need.is_none() || (b.gifted && am))).filter_map(|o| ability(&o.act).map(|a| (a, o.p, o.n.max(1)))).collect();
        ins += *d.own.get(if b.gifted { "instant_gifted" } else { "instant" }).unwrap_or(&0.0);
        bees.push(BeeC { slot, species: b.species as usize, color: col, level: lv, gifted: b.gifted, rarity: match d.rarity.as_str() { "common" => 0, "rare" => 1, "epic" => 2, "legendary" => 3, "mythic" => 4, _ => 5 }, gather, gather_time: d.gather_time, speed: d.speed * (1.0 + k.lvl_speed * l1) * speed_hive * spm + spd, energy: d.energy.map(|e| (e * (1.0 + k.lvl_energy * l1) * en * m.m(S::BeeEnergy)).max(1.0)).unwrap_or(f64::INFINITY), attack, convert, convert_s, abil, bubble: bub.min(1.0), flame: fl.min(1.0), fuzzy: d.id == "fuzzy", pollen_mult: apoll, own_instant: ins, crit: cc, ability_mut: am, triggers: tr, nap: if d.id == "shocked" { k.nap_shocked } else { 1.0 } });
    }
    let count = |f: &dyn Fn(&crate::db::Bee, bool) -> bool| h.iter().filter(|b| b.species != EMPTY && f(&db.bees[b.species as usize], b.gifted)).count(); let gt = |c: &str| gset.iter().enumerate().filter(|(i, g)| **g && (c.is_empty() || db.bees[*i].color == c)).count();
    let rate = m.m(S::ConvertRate); let hive_rate = rate * m.m(S::ConvertHive); let (mut bag, mut bal, mut s1, mut s2) = (0.0, 0.0, 0.0, 0.0);
    for b in &bees { let id = &db.bees[b.species].id; let y = b.convert_s * if id == "buoyant" { k.buoy_conv } else { 1.0 }; bag += b.convert_s; bal += y; if id == "diamond" { let s = (k.shim + k.shim_l * b.level) * if b.gifted { 2.0 } else { 1.0 }; s1 += s * b.convert_s; s2 += s * y; } }
    let convert_total = bees.iter().map(|b| b.convert).sum::<f64>() * rate;
    // walking path
    let key = format!("{}:{}", prof.mac.pattern, prof.mac.size); let pts = db.patterns.get(&key).or(db.patterns.get(&format!("{}:m", prof.mac.pattern))).ok_or(format!("unknown pattern {}", prof.mac.pattern))?;
    let step = 1.0; let mut path = vec![]; for i in 0..pts.len() { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt(); let n = (l / step).ceil() as usize; for j in 0..n { let f = j as f64 / n as f64; path.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)); } } if path.is_empty() { path.push((0.0, 0.0)); }
    let (w, hh) = (field.w as f64 * 4.0, field.h as f64 * 4.0); let anchor = ((prof.mac.anchor[0] * w).clamp(4.0, w - 4.0), (prof.mac.anchor[1] * hh).clamp(4.0, hh - 4.0));
    for p in path.iter_mut() { p.0 = (anchor.0 + p.0).clamp(1.0, w - 1.0); p.1 = (anchor.1 + p.1).clamp(1.0, hh - 1.0); }
    let speed = prof.movespeed * if gset[db.bee_ix["hasty"]] { 1.15 } else { 1.0 };
    let seed = field.id.bytes().fold(0xcbf29ce484222325u64, |a, b| (a ^ b as u64).wrapping_mul(0x100000001b3));
    let c = |n: &str| *field.colors.get(n).unwrap_or(&0.0);
    Ok(Compiled { goo_trail: prof.gear.boots == "gummy-boots", gummy_star: prof.passives.iter().any(|x| x == "gummy_star"), white_types: { let mut v: Vec<usize> = bees.iter().filter(|b| b.color == 1 && b.gifted).map(|b| b.species).collect(); v.sort(); v.dedup(); v.len() as f64 }, flame_bees: 1.0 + bees.iter().filter(|b| b.color == 0).map(|b| if b.gifted { k.fl_gift } else { k.fl_red }).sum::<f64>(), gummy: db.bee_ix.get("gummy").copied(), precise_attack: bees.iter().filter(|b| db.bees[b.species].id == "precise").map(|b| b.attack).next().unwrap_or(30.0), boost_plus, gifted_types: gt(""), gifted_blue: gt("blue"), gifted_red: gt("red"), blue_bees: count(&|b, _| b.color == "blue"), red_bees: count(&|b, _| b.color == "red"), convert_total, convert_bag_s: bag * hive_rate, convert_bal_s: bal * hive_rate * m.m(S::BalloonConvert), shimmer_bag: if bag > 0.0 { s1 / bag } else { 0.0 }, shimmer_bal: if bal > 0.0 { s2 / bal } else { 0.0 },
        active: act.iter().map(|p| db.placements[*p].combo as usize).collect(), active_slots: act.iter().map(|p| db.placements[*p].slots[..db.placements[*p].n as usize].iter().map(|x| *x as usize).collect()).collect(), triggers, grants, buff_max, buff_dur, bear_dur, mark_max, pmark_dur: pd * m.m(S::MarkLife), hmark_dur: hd * m.m(S::MarkLife), field_boost_extra: fbx, tool: Tool { flowers: t.flowers as usize, per: [t.per_flower * t.color_mult[0], t.per_flower * t.color_mult[1], t.per_flower * t.color_mult[2]], time: t.time / m.m(S::ToolSpeed), shuriken: t.shuriken_every, dark: g.tool == "dark-scythe", gummy: g.tool == "gummyballer" }, passives: pas, scratch_poll: sp, epic_auto: ea, mythic_copy: mc, any_copy: ac, link_dead: ld, mark_star: ms, bomb_copy: bc, ability_rate,
        fw: field.w, fh: field.h, fcol: [c("red"), c("white"), c("blue")], main, field_seed: seed, path, path_step: step, anchor, speed, corrupt: { let f = Drives::MAX; (k.cor_base + k.cor_g * drv.glitched / f + k.cor_c * (drv.red * c("red") + drv.white * c("white") + drv.blue * c("blue")) / f).clamp(0.0, 1.0) }, digital: bees.iter().enumerate().filter(|(_, b)| db.bees[b.species].id == "digital").max_by(|a, b| a.1.gather.total_cmp(&b.1.gather)).map(|x| x.0), prof: prof.clone(), notes, bees, mods: m, k })
}
impl Compiled {
    pub fn bloat_mult(&self, secs: f64) -> f64 { if secs <= 0.0 { 1.0 } else { 1.0 + (self.k.bt_max - 1.0) * (secs / self.k.bt_full).min(1.0).powf(self.k.bt_exp) } }
    pub fn blessing_from(&self, pollen: f64) -> f64 { if pollen <= 0.0 { 0.0 } else { (100.0 * (pollen / self.k.bl_full).powf(self.k.bl_exp)).min(100.0) } }
    /// Capacity in the farming field for a blessing and bloat, without timed buffs.
    pub fn capacity(&self, m: &Mods, blessing: f64, bloat_s: f64) -> f64 { let f = match self.main { 0 => m.m(S::RedFieldCap), 2 => m.m(S::BlueFieldCap) * self.bloat_mult(bloat_s), _ => m.m(S::WhiteFieldCap) }; m.val(S::Capacity, 0.0) * f * m.m(S::FieldCap) * (1.0 + self.k.bl_cap * blessing) }
    /// Capacity as shown away from any field.
    pub fn capacity_hub(&self, blessing: f64) -> f64 { self.mods.val(S::Capacity, 0.0) * (1.0 + self.k.bl_cap * blessing) }
}
