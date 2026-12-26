//! Hive-wide stats. Each stat has a flat, a "+%" and an "x" part: value = (base + flat) * (1 + pct) * mult.
//! "+X%" bonuses add together (measured in game for capacity), "xN" bonuses multiply.
macro_rules! stats { ($($v:ident = $n:literal),* $(,)?) => {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] #[repr(usize)] pub enum S { $($v),* }
    pub const NAMES: &[(&str, S)] = &[$(($n, S::$v)),*];
    pub const N: usize = NAMES.len();
}}
stats! { Pollen="pollen", BluePollen="blue_pollen", RedPollen="red_pollen", WhitePollen="white_pollen", FieldPollen="field_pollen", Capacity="capacity", BlueFieldCap="blue_field_capacity", RedFieldCap="red_field_capacity", WhiteFieldCap="white_field_capacity", FieldCap="field_capacity",
 ConvertRate="convert_rate", ConvertHive="convert_at_hive", BalloonConvert="balloon_convert", ConvertAmount="convert_amount", BlueConvert="blue_convert", RedConvert="red_convert", ColorlessConvert="colorless_convert",
 HoneyHive="honey_at_hive", HoneyTokens="honey_from_tokens", HoneyPerPollen="honey_per_pollen", HoneyInstant="honey_from_instant", AbilityRate="ability_rate", CritChance="crit_chance", CritPower="crit_power", SuperChance="supercrit_chance", SuperPower="supercrit_power",
 Instant="instant", UniqueInstant="unique_instant", InstantBlue="instant_blue", InstantRed="instant_red", InstantWhite="instant_white", InstantBomb="instant_bomb", InstantBlueBomb="instant_blue_bomb", InstantBuzz="instant_buzz_bomb", InstantFlame="instant_flame", InstantGather="instant_gather", InstantLob="instant_lob", InstantTri="instant_triangulate",
 Bubble="bubble_pollen", GoldBubble="gold_bubble_pollen", Bomb="bomb_pollen", BlueBomb="blue_bomb_pollen", RedBomb="red_bomb_pollen", BuzzBomb="buzz_bomb_pollen", BombPower="bomb_power", Gather="gather_pollen", Tool="tool_pollen", Ability="ability_pollen", GiftedPollen="gifted_bee_pollen", Flame="flame_pollen", Mark="mark_pollen", Tri="triangulate_pollen", Pulse="pulse_pollen", Lob="lob_pollen",
 TokenLife="token_lifespan", BubbleLife="bubble_duration", FlameLife="flame_duration", MarkLife="mark_duration", BeeSpeed="bee_movespeed", PlayerSpeed="player_movespeed", BeeEnergy="bee_energy", Goo="goo", DupeChance="dupe_chance", LobSize="lob_size", LobBounce="lob_bounce", LobBoundary="lob_boundary", ToolSpeed="tool_speed",
 Attack="bee_attack", RedAttack="red_attack", BlueAttack="blue_attack", WhiteAttack="white_attack", InstantGoo="instant_goo", DarkFlame="dark_flame_pollen", DupePollen="dupe_pollen", InstantDupe="instant_dupe", UniqueBomb="unique_bomb", DupeLife="dupe_duration" }
pub fn stat(name: &str) -> Option<S> { NAMES.iter().find(|x| x.0 == name).map(|x| x.1) }
#[derive(Clone, Debug)]
pub struct Mods { pub flat: [f64; N], pub pct: [f64; N], pub mult: [f64; N] }
impl Default for Mods { fn default() -> Self { Mods { flat: [0.0; N], pct: [0.0; N], mult: [1.0; N] } } }
impl Mods {
    pub fn add(&mut self, s: S, op: &str, v: f64) { let i = s as usize; match op { "mult" => self.mult[i] *= v, "flat" => self.flat[i] += v, _ => self.pct[i] += v } }
    #[inline] pub fn val(&self, s: S, base: f64) -> f64 { let i = s as usize; (base + self.flat[i]) * (1.0 + self.pct[i]).max(0.0) * self.mult[i] }
    /// Multiplier form: (1 + pct) * mult.
    #[inline] pub fn m(&self, s: S) -> f64 { let i = s as usize; (1.0 + self.pct[i]).max(0.0) * self.mult[i] }
    /// Additive form for chances and rates: pct + flat.
    #[inline] pub fn a(&self, s: S) -> f64 { let i = s as usize; self.pct[i] + self.flat[i] }
}
