//! Loads the mechanics database. Everything the engine uses can be edited in data/*.json.
use crate::hive::Placement;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Op {
    pub k: String,
    #[serde(default)] pub stat: String, #[serde(default)] pub op: String, #[serde(default)] pub v: f64,
    #[serde(default)] pub sel: Option<String>, #[serde(default)] pub buff: String, #[serde(default)] pub per_stack: bool,
    #[serde(default)] pub on: String, #[serde(rename = "do", default)] pub act: String, #[serde(default)] pub p: f64, #[serde(default)] pub n: u32,
    #[serde(default)] pub need: Option<String>, #[serde(default)] pub id: String, #[serde(default)] pub why: String, #[serde(default)] pub text: String,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Bee {
    pub id: String, pub name: String, pub rarity: String, pub color: String, pub energy: Option<f64>, pub speed: f64, pub attack: f64, pub gather_amount: f64, pub gather_time: f64, pub convert_amount: f64, pub convert_time: f64,
    pub abilities: Vec<String>, pub gifted_abilities: Vec<String>, pub gifted_bonus: Vec<Op>, #[serde(rename = "self", default)] pub own: HashMap<String, f64>, pub likes: Vec<String>, pub dislikes: Vec<String>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Ability { pub id: String, pub name: String, pub category: String, pub color: String, pub cooldown: f64, pub retry: f64, pub chance: f64, pub lifespan: f64, pub gather: bool, pub modelled: String }
#[derive(Clone, Debug, Deserialize)]
pub struct Cell { pub x: i32, pub y: i32, pub bee: String, pub gifted: bool }
#[derive(Clone, Debug, Deserialize)]
pub struct Combo { pub id: String, pub name: String, pub group: String, pub cells: Vec<Cell>, pub mutation: Option<String>, pub effects: Vec<String>, pub ops: Vec<Op>, pub modelled: String, /// Colour -> pick or list: which colours player guides name this combo for.
    #[serde(default)] pub guides: HashMap<String, String> }
/// One way a hive colour makes its honey, told apart by how many of one bee it has (out of 50). The ways of a colour cover every count, so no hive is left out.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Way { pub id: String, pub color: String, pub name: String, pub bee: String, pub min: usize, pub max: usize, pub how: String, pub core: String, pub published: bool, pub sources: Vec<String> }
#[derive(Clone, Debug, Deserialize)]
pub struct Field { pub id: String, pub name: String, pub w: usize, pub h: usize, pub colors: HashMap<String, f64>, pub main_color: String, pub nectar: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mechanic { pub id: String, pub label: String, pub value: f64, pub min: f64, pub max: f64, pub unit: String, pub confidence: String, pub vary: bool, pub sources: Vec<String>, pub note: String, pub group: String }
#[derive(Clone, Debug, Deserialize)]
pub struct ToolDef { pub flowers: f64, pub per_flower: f64, pub time: f64, pub color_mult: [f64; 3], pub shuriken_every: u32 }
#[derive(Clone, Debug, Deserialize)]
pub struct Gear { pub id: String, pub name: String, pub category: Option<String>, pub mods: Vec<Op>, pub passives: Vec<String>, #[serde(default)] pub tool: Option<ToolDef> }
/// A buff you switch on yourself. While it is active, the buffs it replaces do nothing.
#[derive(Clone, Debug, Deserialize)]
pub struct Buff { pub id: String, pub name: String, pub minutes: f64, pub mods: Vec<Op>, #[serde(default)] pub replaces: Vec<String> }
#[derive(Clone, Debug, Deserialize)]
pub struct EqLine { #[serde(default)] pub stat: Option<String>, #[serde(default)] pub op: Option<String>, #[serde(default)] pub bee_stat: Option<String>, pub text: String, pub lo: f64, pub hi: f64, pub max: f64, pub wax_only: bool }
#[derive(Clone, Debug, Deserialize)]
pub struct EqAbility { pub ability: String, pub when: String }
#[derive(Clone, Debug, Deserialize)]
pub struct Beequip { pub id: String, pub name: String, pub level: Option<u32>, pub limit: Option<u32>, pub bees: Option<Vec<String>>, pub needs_gifted: bool, pub hive: Vec<EqLine>, pub bee: Vec<EqLine>, pub abilities: Vec<EqAbility> }
#[derive(Clone, Debug, Deserialize)]
pub struct Mutation { pub id: String, pub kind: String, pub percent: bool, pub min: f64, pub max_by_level: Vec<f64> }
#[derive(Clone, Debug, Deserialize)]
pub struct NectarFile { pub nectars: HashMap<String, Vec<(String, f64, f64)>> }
#[derive(Clone, Debug, Deserialize)]
pub struct Leveling { pub bond_to_reach: HashMap<String, f64>, pub treat_bond: f64, pub treat_honey: f64 }
pub struct Db {
    pub dir: PathBuf, pub bees: Vec<Bee>, pub abilities: Vec<Ability>, pub combos: Vec<Combo>, pub fields: Vec<Field>, pub mechanics: Vec<Mechanic>, pub gear: Vec<Gear>, pub buffs: Vec<Buff>, pub beequips: Vec<Beequip>, pub mutations: Vec<Mutation>, pub nectar: NectarFile, pub leveling: Leveling, pub costs: serde_json::Value, pub patterns: HashMap<String, Vec<(f64, f64)>>,
    pub bee_ix: HashMap<String, usize>, pub ab_ix: HashMap<String, usize>, pub mech_ix: HashMap<String, usize>, pub placements: Vec<Placement>, /* placements by the slot and bee of their first cell */ pub first: Vec<Vec<u32>>, pub ways: Vec<Way>,
}
fn load<T: serde::de::DeserializeOwned>(d: &Path, n: &str) -> Result<T, String> {
    let s = std::fs::read_to_string(d.join(n)).map_err(|e| format!("{n}: {e}"))?;
    serde_json::from_str(&s).map_err(|e| format!("{n}: {e}"))
}
impl Db {
    pub fn load(dir: &Path) -> Result<Db, String> {
        let bees: Vec<Bee> = load(dir, "bees.json")?; let abilities: Vec<Ability> = load(dir, "abilities.json")?; let combos: Vec<Combo> = load(dir, "combos.json")?; let mechanics: Vec<Mechanic> = load(dir, "mechanics.json")?;
        let bee_ix: HashMap<_, _> = bees.iter().enumerate().map(|(i, b)| (b.id.clone(), i)).collect();
        for c in &combos { for x in &c.cells { if !bee_ix.contains_key(&x.bee) { return Err(format!("combo {} uses unknown bee {}", c.name, x.bee)); } } }
        let placements = crate::hive::all_placements(&combos, &bee_ix); let mut first = vec![vec![]; crate::hive::SLOTS * 256]; for (i, p) in placements.iter().enumerate() { first[p.slots[0] as usize * 256 + p.bees[0] as usize].push(i as u32); }
        Ok(Db { dir: dir.to_path_buf(), ab_ix: abilities.iter().enumerate().map(|(i, b)| (b.id.clone(), i)).collect(), mech_ix: mechanics.iter().enumerate().map(|(i, b)| (b.id.clone(), i)).collect(), bee_ix, placements, first, bees, abilities, combos, mechanics,
            fields: load(dir, "fields.json")?, gear: load(dir, "gear.json")?, buffs: load(dir, "buffs.json")?, beequips: load(dir, "beequips.json")?, mutations: load(dir, "mutations.json")?, nectar: load(dir, "nectar.json")?, leveling: load(dir, "leveling.json")?, costs: load(dir, "costs.json")?, ways: load(dir, "ways.json")?, patterns: load(dir, "patterns.json")? })
    }
    pub fn default_dir() -> PathBuf {
        if let Ok(d) = std::env::var("HIVE_LAB_DATA") { return PathBuf::from(d); }
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"); here.canonicalize().unwrap_or(here)
    }
    pub fn params(&self) -> Params { Params(self.mechanics.iter().map(|m| m.value).collect()) }
    pub fn field(&self, id: &str) -> Option<&Field> { self.fields.iter().find(|f| f.id == id) }
    pub fn gear(&self, id: &str) -> Option<&Gear> { self.gear.iter().find(|f| f.id == id) }
    pub fn combo(&self, name: &str) -> Option<usize> { self.combos.iter().position(|c| c.id == name || c.name == name) }
}
/// One value per mechanic, in the order of mechanics.json.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Params(pub Vec<f64>);
impl Params {
    pub fn get(&self, db: &Db, id: &str) -> f64 { self.0[*db.mech_ix.get(id).unwrap_or_else(|| panic!("missing mechanic {id}"))] }
    pub fn set(&mut self, db: &Db, id: &str, v: f64) -> Result<(), String> { let i = *db.mech_ix.get(id).ok_or(format!("unknown mechanic {id}"))?; if !v.is_finite() { return Err(format!("{id} must be a number")); } self.0[i] = v; Ok(()) }
    pub fn with(mut self, db: &Db, over: &HashMap<String, f64>) -> Result<Params, String> { for (k, v) in over { self.set(db, k, *v)?; } Ok(self) }
}
