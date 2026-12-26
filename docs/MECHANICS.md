# Mechanics database

Built from `data/` on the last data build. Checked 2026-12-25. 283 mechanics, 46 bees, 204 hive combos, 23 fields, 65 gear pieces, 28 beequips, 11 mutation types.

## How sure each number is

| Rating | Meaning | Mechanics |
|---|---|---|
| Confirmed (datamined) | Read from game data by the wiki or a datamine sheet | 160 |
| Community measured | Measured or written down by players | 58 |
| Estimate | Worked out from other numbers | 5 |
| Assumption | No source. A guess with a range, and every test varies it | 60 |

## Mechanics

### scale

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Account pollen multiplier not modelled — Covers badges, stickers, guards and amulet lines you have not told the app. Fitted when you calibrate; the same number is used for every hive. | 1 x | fixed | Assumption | One player's macro logs, Dec 2026 (summaries only, not included) |
| Account capacity multiplier not modelled — Covers other amulets, guards and badges you have not told the app. Fitted when you calibrate; the same for every hive. | 1 x | fixed | Assumption | One player's macro logs, Dec 2026 (summaries only, not included) |
| Account convert rate multiplier not modelled — Covers Science Bear quests, badges and amulets. Fitted to the share of time your logs spend converting when you calibrate; the same for every hive. | 1 x | fixed | Assumption | One player's macro logs, Dec 2026 (summaries only, not included) |
| Account honey per pollen not modelled — Only set when your account was read from the game: the Honey Per Pollen the game showed against what your listed gear gives. | 1 x | fixed | Assumption | One player's macro logs, Dec 2026 (summaries only, not included) |

### bee

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Gather amount per bee level — Sources disagree: +5% or +10%. | 0.1 per level | 0.05 to 0.1 | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/), [Rosenberry Rooms bee mechanics (low quality)](https://www.rosenberryrooms.com/bee-swarm-simulator-bee-mechanics-guide/) |
| Convert amount per bee level | 0.1 per level | fixed | Community measured | [Rosenberry Rooms bee mechanics (low quality)](https://www.rosenberryrooms.com/bee-swarm-simulator-bee-mechanics-guide/) |
| Energy per bee level | 0.05 per level | fixed | Community measured | [Rosenberry Rooms bee mechanics (low quality)](https://www.rosenberryrooms.com/bee-swarm-simulator-bee-mechanics-guide/) |
| Movespeed per bee level | 0.03 per level | fixed | Community measured | [Rosenberry Rooms bee mechanics (low quality)](https://www.rosenberryrooms.com/bee-swarm-simulator-bee-mechanics-guide/) |
| Gifted bee gather, convert and attack | 1.5 x | fixed | Community measured | [BSSMeta glossary](https://bssmeta.org/guides/glossary) |
| Energy used per gather — Every gather, attack or sip uses one energy. | 1 energy | fixed | Community measured | [Fandom wiki: Energy (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Energy), [TechWiser bee mechanics guide, read Dec 26 2026](https://techwiser.com/bee-swarm-simulator-bee-mechanics-guide/) |
| Sleep before a tired bee returns — A Shocked Bee sleeps half as long; Exhausted and Photon Bees do not tire. | 30 s | fixed | Community measured | [TechWiser bee mechanics guide, read Dec 26 2026](https://techwiser.com/bee-swarm-simulator-bee-mechanics-guide/), [Fandom wiki: Energy (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Energy) |
| Flight to the hive and back when tired | 14 s | 6 to 24 | Assumption | No source found: configurable assumption |
| How far from you bees pick flowers | 22 studs | 14 to 34 | Assumption | No source found: configurable assumption |
| Extra pollen when a bee gathers its own colour | 1 x | 1 to 1.5 | Assumption | No source found: configurable assumption |
| Gather bonus on a liked field — A liked field gives bond and speed, no extra gather amount. | 1 x | fixed | Community measured | [TechWiser bee mechanics guide, read Dec 26 2026](https://techwiser.com/bee-swarm-simulator-bee-mechanics-guide/) |
| Bee attack per bee level — Worked out from the Attack Total the game showed for one account with a known hive. +5% fits it, +10% is about a quarter too high, and missing bonuses can only raise it. It sets how much target shots and Star Saw collect. | 0.05 per level | fixed | Estimate | One player's macro logs, Dec 2026 (summaries only, not included) |
| Shocked Bee sleep compared with other bees — 15 seconds in place of 30. | 0.5 x | fixed | Community measured | [TechWiser bee mechanics guide, read Dec 26 2026](https://techwiser.com/bee-swarm-simulator-bee-mechanics-guide/) |

### token

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Share of tokens missed for reasons not simulated — Lag, macro drift, tokens landing where you never walk. Fitted when your logs include buff uptimes. | 0 share | 0 to 0.9 | Assumption | One player's macro logs, Dec 2026 (summaries only, not included) |
| Token pickup distance | 6 studs | 4 to 9 | Assumption | No source found: configurable assumption |
| Inspire duration | 5 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### inspire

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Inspire at 1 stack | 2 x pollen | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Inspire stack limit | 50 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Inspire at 50 stacks | 51 x pollen | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### blue_boost

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Blue Boost per stack | 0.2 x1.2 to x3 | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Blue Boost stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Blue Boost duration | 15 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### red_boost

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Red Boost per stack | 0.2  | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Red Boost stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Red Boost duration | 15 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### white_boost

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| White Boost per stack | 0.2  | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| White Boost stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| White Boost duration | 15 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### focus

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Focus per stack | 0.03 critical chance | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Focus stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Focus duration | 20 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### haste

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Haste per stack | 0.1 player movespeed | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Haste stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Haste duration | 20 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### melody

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Melody per stack | 1 critical power | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Melody stack limit | 1 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Melody duration | 30 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### baby_love

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Baby Love per stack | 1 x2 pollen | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Baby Love stack limit | 1 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Baby Love duration | 30 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### bear_morph

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Bear Morph per stack | 1 x2 pollen per bear type | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Bear Morph stack limit | 1 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Bear Morph duration | 30 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### bomb_combo

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Bomb Combo per stack | 0.25 x1.25 to x3.5 bomb power | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Bomb Combo stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Bomb Combo duration | 5 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### rage

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Rage per stack | 1 bee attack | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Rage stack limit | 4 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Rage duration | 45 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### bear

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Mother Bear Morph pollen | 2.5 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Gifted Bear: Mother or Science Bear | 0.2 chance | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### puppy_love

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Puppy Love bee movespeed | 0.1 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Puppy Love bee gather | 0.5 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### tabby

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Tabby Blessing critical power | 0.25 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Tabby Blessing critical chance | 0.01 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### mark

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Pollen Mark per linked mark | 0.5 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Honey Mark convert rate per mark | 0.25 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Mark stack limit | 3 marks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| How far from you marks land — The wiki says a random area on the field; the distance was not found. | 30 studs | 15 to 50 | Assumption | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### crit

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Base critical power — A critical hit doubles pollen. | 1 +x | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Base super-crit power — The game shows 200% Super-Crit Power on an account without any bonus to it. | 1 +x | fixed | Community measured | One player's macro logs, Dec 2026 (summaries only, not included) |
| Bubbles can land critical hits — Not confirmed by any source. | 1 0 or 1 | 0 to 1 | Assumption | No source found: configurable assumption |

### bomb

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Buzz Bomb pollen | 7 per flower | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Red and Blue Bomb pollen | 10 per flower | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Bomb pollen per level | 0.1 +% | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Bomb area | 13 flowers | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Bomb+ area | 29 flowers | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### bubble

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Bubble area | 29 flowers | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Bubble red pollen | 4 per flower | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Bubble white pollen | 6 per flower | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Bubble blue pollen | 8 per flower | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Bubble pollen per gifted blue type | 0.15 +% | fixed | Community measured | [TechWiser bee list, Jan 8 2026](https://techwiser.com/bee-swarm-simulator-all-bees-list-stats/), [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear) |
| Bubble pollen per bee level | 0.05 +% | fixed | Community measured | [TechWiser bee list, Jan 8 2026](https://techwiser.com/bee-swarm-simulator-all-bees-list-stats/) |
| Bubble lifetime | 4 s | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Bubble touch distance | 6 studs | 4 to 9 | Assumption | No source found: configurable assumption |
| Share of a flower a popped bubble regrows — The text says popped bubbles make flowers grow or refill; the amount is not given. | 1 share | 0.4 to 1 | Estimate | [TechWiser bee list, Jan 8 2026](https://techwiser.com/bee-swarm-simulator-all-bees-list-stats/), [Fandom wiki: Flowers (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flowers) |
| Golden bubble extra per field boost stack | 1 +x | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |

### gather

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Tadpole bubble chance | 0.65 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gifted Tadpole bubble chance | 0.85 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubble Bee bubble chance — One wiki page says 25%. | 0.35 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gifted Bubble Bee bubble chance | 0.5 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Fire Bee flame chance | 0.35 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gifted Fire Bee flame chance | 0.5 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Demon Bee flame chance | 0.65 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gifted Demon Bee flame chance | 0.85 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### frog

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Frog lifetime | 20 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Frog lifetime per level | 2 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Gifted frog chance | 0.1 chance | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Gifted frog chance per level | 0.02 chance | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Seconds between frog hops — Source says a frog makes bubbles after hopping or collecting tokens; no rate was found. | 4 s | 2 to 8 | Assumption | [TechWiser bee list, Jan 8 2026](https://techwiser.com/bee-swarm-simulator-all-bees-list-stats/) |
| Frog hop distance | 16 studs | 8 to 28 | Assumption | No source found: configurable assumption |
| Frog token reach | 8 studs | 4 to 14 | Assumption | No source found: configurable assumption |

### balloon

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Blue Balloon capacity | 0.1666 x bag | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Gold Balloon capacity | 1.25 x bag | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Balloon capacity per bee level — The wiki says capacity scales with level; no number was found. | 0 +% | 0 to 0.05 | Assumption | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Balloon lifetime | 20 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Balloon lifetime per level | 2 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Inflate bonus to stored pollen | 0.05 +% | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Inflations per balloon | 10 times | fixed | Community measured | [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon) |
| Gold Balloon chance | 0.05 chance | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Gold Balloon chance per level | 0.005 chance | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Area a balloon collects from (radius) — The shadow covers a radius of 5 flowers. Where shadows overlap, the balloon with the least pollen collects. | 20 studs | fixed | Community measured | [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon) |
| Gold Balloon area (radius) | 20 studs | fixed | Community measured | [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon) |
| How far from you balloons appear | 18 studs | 8 to 36 | Assumption | No source found: configurable assumption |
| Balloon drift speed | 1.5 studs/s | 0.5 to 4 | Assumption | No source found: configurable assumption |
| Pollen under a balloon goes in the balloon, not the bag — 1 = instead of the bag, 0 = in both. One player's logs fit 1. | 1 0 or 1 | fixed | Community measured | [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon), One player's macro logs, Dec 2026 (summaries only, not included), [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Unique instant conversion also cuts balloon pollen — A blue guide says it only protects the bag. | 0 0 or 1 | fixed | Community measured | [BSSMeta blue boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-blue) |
| Hive balloon deflation at 1x bag — Fitted to two published points: a 1x balloon loses 3.33% in 10 min, a 100x balloon 99.9%. | 5.65e-05 per s | 3e-05 to 0.0001 | Estimate | [BSSMeta blue boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-blue) |
| Deflation growth with balloon size | 1.155 power | 1 to 1.3 | Estimate | [BSSMeta blue boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-blue) |
| Tokens each balloon drops in a Surprise Party | 3 tokens | 1 to 6 | Assumption | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Surprise Party cooldown | 480 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### aura

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Balloon Aura per balloon | 0.02 x pollen | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Balloon Aura limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### blessing

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Balloon pollen for 100 blessing stacks | 1e+13 pollen | fixed | Community measured | [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon) |
| Blessing curve exponent — Fits three community points: 7,500 pollen = 3 stacks, 165B = 50, 10T = 100. | 0.169 power | 0.15 to 0.19 | Estimate | [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon) |
| Blessing capacity per stack | 0.03 +x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Blessing honey at hive per stack | 0.015 +x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Blessing duration | 3600 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### popstar

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Boost tokens for Pop Star | 30 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pop Star cooldown | 60 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pop Star duration | 45 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pop Star blue pollen | 2 x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pop Star per bubble | 0.01 +x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pop Star limit | 4.5 x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pop Star instant blue conversion | 0.1 +% | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubbles when Pop Star ends — The wiki says several, more with more pops. | 8 bubbles | 3 to 20 | Assumption | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### bloat

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Bubble Bloat from Pop Star start | 120 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubble Bloat per pop | 4 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubble Bloat per golden pop | 6 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubble Bloat time limit | 9000 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Bubble Bloat limit | 6 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Bubble Bloat also raises convert rate at the hive | 1 0 or 1 | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities), [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Bubble Bloat curve exponent — The curve between x1 and x6 was not found; 0.7 is the published nectar exponent. | 0.7 power | 0.4 to 1 | Assumption | No source found: configurable assumption |

### star

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Tokens for Star Shower | 40 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Star Shower cooldown | 30 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Stars per shower | 10 stars | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Pollen converted per caught star | 1e+06 pollen | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Convert Total per caught star | 2 x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Star pollen | 30 per flower | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Star pollen per gifted type | 0.5 +% | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| How far from you stars land | 28 studs | 12 to 55 | Assumption | No source found: configurable assumption |
| Star catch distance | 8 studs | 5 to 12 | Assumption | No source found: configurable assumption |
| Seconds for a star to land | 2.5 s | 1.5 to 4 | Assumption | No source found: configurable assumption |

### drain

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Blue tokens for Diamond Drain | 30 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Diamond Drain cooldown | 45 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Diamond Drain flat conversion | 5e+06 pollen | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Diamond Drain per blue bee | 0.1 +% | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Diamond Drain per gifted blue type | 0.5 +% | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### storm

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Boost tokens for Petal Storm | 30 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Petal Storm cooldown | 30 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bee hits per Petal Storm | 25 hits | 10 to 60 | Assumption | No source found: configurable assumption |

### shuriken

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Shuriken conversion per hit | 10000 pollen | fixed | Confirmed (datamined) | [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear) |
| Shuriken share of convert amount | 0.06 x | fixed | Community measured | [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear), [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Shuriken flight distance | 45 studs | 25 to 70 | Assumption | No source found: configurable assumption |
| Bee hits per wand shuriken | 1.5 hits | 0.5 to 4 | Assumption | No source found: configurable assumption |

### bbomb

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Bomb tokens for Bubble Bombs | 25 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubble Bombs cooldown | 120 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Bubbles per Bubble Bombs | 25 bubbles | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### coconut

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Coconuts per 5 Inspires | 5 coconuts | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Coconut catch distance | 8 studs | 5 to 12 | Assumption | No source found: configurable assumption |

### flower

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Pollen a small flower holds — 30, 45, 60, 75 and 90 pollen at sizes x1 to x5. | 30 base pollen | fixed | Community measured | [Fandom wiki: Flowers (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flowers) |
| Natural regrowth per flower | 1 base pollen/s | 0.3 to 3 | Assumption | No source found: configurable assumption |
| Regrowth per sprinkler power — Supreme Saturator: radius 16, power 10, every second. What one power is worth was not found. | 1 base pollen | 0.4 to 2.5 | Assumption | [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear) |
| Flowers that start at tier 2 | 0.35 share | 0.2 to 0.45 | Assumption | No source found: configurable assumption |
| Flowers that start at tier 3 | 0.15 share | 0.05 to 0.3 | Assumption | No source found: configurable assumption |
| Pollination level duration | 60 s | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/), [Fandom wiki: Flowers (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flowers) |
| Highest flower tier | 5 tier | fixed | Community measured | [Fandom wiki: Flowers (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flowers) |
| Extra pollen a flower holds per size — 30 pollen at x1 and 15 more for each size. Regrowth is taken to grow in the same proportion. | 0.5 of a small flower | fixed | Community measured | [Fandom wiki: Flowers (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flowers) |

### flame

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Flame area | 9 flowers | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Flame lifetime | 4 s | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Flame pollen per red bee | 0.02 +% | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Flame pollen per gifted red bee | 0.04 +% | fixed | Community measured | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |

### goo

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Old flat goo bonus — Not used since 1.5.0. The puddle rule below replaced it. | 0.25 +% | fixed | Assumption | [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/) |
| Goo-covered flowers for a full +100% honey — Extra honey = pollen from goo x the square root of (goo-covered flowers / 200). | 200 flowers | fixed | Community measured | [Fandom wiki: Goo (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Goo) |
| How long goo stays on a flower — Its bonus is taken to fade evenly over this time. | 10 s | 5 to 20 | Assumption | No source found: configurable assumption |
| Flowers the Gummy Boots cover as you walk | 5 flowers | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### lob

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Times a lobbed bomb goes off — Lobs bounce twice since Dec 19. Whether every landing works was not confirmed. | 2 landings | 1 to 3 | Community measured | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Chance you run to a lob in time when you play by hand — A macro never runs to a lob. | 0.5 chance | 0.2 to 1 | Assumption | No source found: configurable assumption |
| How far lobs land | 20 studs | 8 to 40 | Assumption | No source found: configurable assumption |
| Share of lobbed abilities that count as collected tokens — Decides whether lobbed boosts charge Pop Star and Star Shower. No source says. | 0 share | 0 to 1 | Assumption | No source found: configurable assumption |
| How close a lob must land to touch you — You must touch a lob before it lands, and creators say a macro misses nearly all of them. The distance itself is assumed to be that of other tokens. | 6 studs | 4 to 9 | Assumption | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Share of missed lobbed bombs that still go off — A lob you do not touch does nothing. | 0 share | fixed | Community measured | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |

### combo

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Power of the small bomb copies (Boom, Boom, Boom, Boom!!) — The text only says small copies. | 0.5 x | 0.2 to 1 | Assumption | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |

### dupe

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Duplicated token lifetime | 2 x | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### fuzz

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Fuzzy Coat pollination chance | 0.5 chance | 0.2 to 1 | Assumption | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### haze

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Pollen Haze flowers per second | 30 flowers | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Pollen Haze duration | 30 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Pollen Haze cooldown | 180 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### shimmer

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Shimmering Honey | 0.25 +% | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Shimmering Honey per level | 0.025 +% | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### buoyant

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Buoyant convert from balloons | 3 x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### convert

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Seconds before bees start converting | 4 s | 2 to 8 | Assumption | No source found: configurable assumption |
| Science Enhancement per stack | 0.25 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### energy

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Polar Power energy per stack | 0.05 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### nectar

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Nectar curve exponent | 0.7 power | fixed | Community measured | [BSSMeta planters and nectar](https://bssmeta.org/guides/planters) |

### scorch

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Red Boost tokens for Scorching Star | 30 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Scorching Star duration | 45 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Scorching Star cooldown | 60 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Scorching Star red pollen | 2 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Scorching Star red pollen at its limit | 5 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Stacks for the limit | 250 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Stacks per second near a flame — The wiki only says it grows the longer you stand near flames. | 5 stacks/s | 2 to 10 | Assumption | No source found: configurable assumption |
| Scorching Star instant flame conversion | 0.5 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Scorching Star conversion links | 5 links | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Scorching Star conversion links at its limit | 30 links | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Any Boost token counts for Scorching Star — One wiki page says Boost tokens, another says Red Boost tokens. | 0 0 or 1 | 0 to 1 | Assumption | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities), [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### heat

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Flame Heat red pollen | 1.2 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Flame Heat red pollen at its limit | 2 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Seconds near flames for full Flame Heat — The wiki lists up to 20 seconds and x2 at the limit; how it grows is assumed to be even. | 20 s | 10 to 20 | Assumption | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| How close to a flame counts | 8 studs | 5 to 12 | Assumption | No source found: configurable assumption |

### target

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| How close you must walk to touch a target | 8 studs | 5 to 12 | Assumption | No source found: configurable assumption |
| Seconds until the targets are shot — The wiki says "after a few seconds". | 4 s | 3 to 6 | Assumption | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Target shot pollen per bee level — The wiki gives x2 attack, +10% per level. Whether that is on top of the bee's own attack growth was not confirmed. | 0.1 +% | 0 to 0.1 | Community measured | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |

### precision

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Precision super-crit chance per stack | 0.02 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Precision stack limit | 10 stacks | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Precision duration | 60 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### precise_mark

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Precise Mark critical and super-crit chance per mark | 0.07 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### darkheat

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Dark Heat instant red ability conversion, first dark flame | 0.1 +% | fixed | Community measured | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Dark Scythe (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Dark_Scythe) |
| Dark Heat instant red ability conversion, each further dark flame | 0.01 +% | fixed | Community measured | [Fandom wiki: Dark Scythe (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Dark_Scythe) |
| Dark Heat super-crit power per dark flame | 0.05 x | fixed | Community measured | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Dark Scythe (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Dark_Scythe) |
| Dark flames that count — The wiki lists x6 super-crit power and +109% at the limit, which is 100 dark flames. | 100 flames | fixed | Community measured | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### darkflame

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Dark flame area | 13 flowers | fixed | Community measured | [Fandom wiki: Flame (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flame) |
| Dark flames grow Scorching Star faster | 1.33 x | fixed | Community measured | [Fandom wiki: Flame (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flame), [Fandom wiki: Dark Scythe (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Dark_Scythe) |

### fuel

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Flame Fuel conversion per new flame | 50000 pollen | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Flame Fuel conversion per new flame, share of Convert Total — One wiki page says 5%, another 10%. | 0.05 share | 0.05 to 0.1 | Community measured | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Flame Fuel flame duration | 1.5 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Flame Fuel duration | 15 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### xflame

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Battle tokens for X-Flame | 25 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| X-Flame cooldown | 20 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### ignite

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Red tokens for Ignite | 15 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### saw

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Star Saw pollen per flower | 3 pollen | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Star Saw extra pollen per 100 Total Attack | 0.5 pollen | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### scatter

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Mark tokens for Coin Scatter | 20 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Coin Scatter cooldown | 120 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Coin Scatter conversion | 3 x Convert Total | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### morph

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Gummy Bee tokens for Gummy Morph | 10 tokens | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gummy Morph duration | 10 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Gummy Bee gather amount in Gummy Morph | 11 x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### gball

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Gummyball stacks from one fresh goo flower — No number was found, and white honey depends on it a lot: above about 3 the combo never runs out. The low value is on purpose. | 2 stacks | 1 to 5 | Assumption | No source found: configurable assumption |
| Gummyball stacks for a launch | 1000 stacks | fixed | Community measured | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear) |
| Gummyball stack duration | 12 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| White pollen at full Gummyball or Combo | 0.1 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| How long a Gummyball bounces | 15 s | 8 to 25 | Assumption | No source found: configurable assumption |
| Gummyball speed | 60 studs/s | 40 to 90 | Assumption | No source found: configurable assumption |
| How close a Gummyball must pass to hit something | 8 studs | 6 to 10 | Assumption | No source found: configurable assumption |

### gcombo

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Goo at a full Gummyball Combo | 11 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs), [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear) |
| Gummyball Combo duration | 8 s | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### gstar

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Gummy Star chance per Gumdrop | 0.02 chance | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gumdrops that always give a Gummy Star | 75 Gumdrops | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gummy Star cooldown | 60 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Gummy Star duration | 45 s | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| White pollen and goo at the Gummy Star limit | 2 x | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |
| Seconds of collecting goo until a Gummy Star is full | 30 s | 15 to 45 | Assumption | No source found: configurable assumption |
| Goo paid back when a Gummy Star pops, per gifted white bee type | 0.015 share | fixed | Confirmed (datamined) | [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities) |

### gumdrop

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Seconds between Gumdrops while you use them — 1,200 Gumdrops for a 40 minute boost. | 2 s | fixed | Community measured | [BSSMeta white boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-white) |
| Flowers one Gumdrop covers | 30 flowers | 15 to 50 | Assumption | No source found: configurable assumption |

### hand

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Share of marks you stay in when you play by hand | 0.5 share | 0.2 to 0.8 | Assumption | No source found: configurable assumption |
| How often you do what you want with the targets when you play by hand — The red guide keeps 10 Precision and 3 Precise Marks up all the time, and leaves targets alone for Red Boost after that. | 0.8 chance | 0.5 to 1 | Assumption | [BSSMeta red boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-red) |
| By hand: how long you watch your honey before deciding to stay with a full bag — You go home only when a trip pays more than staying. | 20 s | 10 to 40 | Assumption | No source found: configurable assumption |

### drive

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Digital Bee attack per Red Drive | 0.03 attack | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| Digital Bee convert amount per Blue Drive | 2 pollen | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| Digital Bee gather amount per White Drive | 0.25 pollen | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| Digital Bee ability rate per Glitched Drive | 0.0005 +% | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| Ability duplication chance per 10 Glitched Drives — Two versions of the wiki disagree: 0.02% and 0.03%. | 0.00025 +% | 0.0002 to 0.0003 | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| Ability duplication chance with all 2,000 drives | 0.005 +% | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |

### corrupt

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Glitch corrupts the field for | 20 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Glitch corruption per bee level | 1 s | fixed | Confirmed (datamined) | [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens) |
| Field corruption without any drives — The wiki gives what the lowest and the highest corruption do, not how much each drive adds. | 0.05 share | 0 to 0.2 | Assumption | No source found: configurable assumption |
| Field corruption from 500 Glitched Drives — No source gives the amount per drive. | 0.5 share | 0.3 to 0.7 | Assumption | No source found: configurable assumption |
| Field corruption from 500 drives of the field's color — The wiki says drives count in fields with flowers of their color, without a number. | 0.45 share | 0.2 to 0.6 | Assumption | No source found: configurable assumption |
| Duplication chance in a corrupted field, lowest | 0.08 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Duplication chance in a corrupted field, highest | 0.2 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Duplicated ability pollen in a corrupted field, lowest | 1.1 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Duplicated ability pollen in a corrupted field, highest | 3 x | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Instant conversion of duplicated abilities, lowest | 0.2 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |
| Instant conversion of duplicated abilities, highest | 0.9 +% | fixed | Confirmed (datamined) | [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs) |

### smile

| Mechanic | Value | Range tested | Rating | Source |
|---|---|---|---|---|
| Seconds between Smile Tokens in a corrupted field | 22 s | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| The same with 500 Glitched Drives | 14 s | fixed | Community measured | [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee) |
| Flowers a Smile Token collects from | 29 flowers | 13 to 49 | Assumption | No source found: configurable assumption |

## Hive combos

Shape: columns go left to right, rows top to bottom, in half cells. "★" needs a gifted bee.

| Combo | Bees | Effect | In the simulator | Source |
|---|---|---|---|---|
| Anger Unmanagement | Rage, Looker, Rage (all attack mutation) | Rage grants +10% Critical Power per stack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Aphid Hunters | Looker, Lion, Commander | +5% Bee Attack. x2 Damage to Aphids. Aphids drop a Stinger | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Baby Hate | Demon, Baby, Demon (all convert_amount mutation) | Baby Love grants +25% Unique Instant Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Balloon Barrage | Bomber, Buoyant, Exhausted (all gather_amount mutation) | +10% Bomb Pollen. +10% Lob Pollen. Hitting a Balloon with a Tidal Wave always lobs a Buzz Bomb+ | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Basic Squad | Basic, Basic, Basic, Basic, Basic | +20% Basic Bee Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Battle Momentum | Hasty, Ninja, Lion | Haste grants +2% Bee Attack Speed per stack | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bet It All On Boosts | Riley★, Hasty★, Honey★, Bucko★ (all ability_rate mutation) | +3 Max Color Boost Stacks. x0.5 Color Boost duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Better Off Alone | Diamond★, Lion★, Demon★ | +5% Pollen. +5% Red Pollen. +5% White Pollen. +5% Blue Pollen. +5% Capacity. +5% Convert Rate. +5% Convert Rate At Hive. +5% Honey At Hive. +5% Honey From Tokens. +5% Unique Instant Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Big Brothers | Ninja★, Baby★, Brave★ | +10% Pollen. +10% Bee Attack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Big Jug | Carpenter, Bumble, Bomber | +20% White Field Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Big Snowman | Looker, Frosty, Frosty | +20% Blue Field Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bleached Boosters | Lion★, Bomber★, Fuzzy★, Baby★, Carpenter★ | x1.05 White Pollen. x1.05 Bomb Pollen. x1.05 Coconut Field Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Blitzkrieg Pop | Demo, Precise, Tadpole, Ninja, Hasty (all movespeed mutation) | Haste lobs Buzz Bomb. Haste spawns a Bubble on the Field | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bloat Buddies | Shocked, Bumble, Bubble | +20% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Blue Barrage | Buoyant, Demo, Buoyant (all gather_amount mutation) | +10% Bomb Pollen. +10% Blue Bomb Pollen. Balloons lobs Blue Bomb when hit by a Lob | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Blue Buds | Bucko, Bumble, Shy | Blooms lob Blue Bomb+ | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Blue Team Go! | Bucko, Bumble, Cool | +15% Blue Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bluems | Basic, Cool, Shy | Blooms lob Blue Boost | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Blunter Gatherers | Cool, Fuzzy, Bubble (all gather_amount mutation) | +10% Blue Pollen. +10% Bee Gather Pollen. +5% Blue Bee Attack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Boom, Boom, Boom, Boom!! | Commander★, Buoyant, Bomber★, Demo★ | +10% Bomb Pollen. +10% Unique Instant Bomb Conversion. Bombs lob small copies of themselves | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Boosted Bombs | Bucko, Demo, Riley (all ability_rate mutation) | +10% Bomb Pollen. Buzz Bombs have a 25-75% chance to lob Red or Blue Boost at random. Chance scales with bee lvl. | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bounce Brigade | Buoyant, Demo, Bomber, Precise | +2 Lob Bounces. +20% Lob Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Boundary Bouncers | Rascal, Carpenter, Exhausted | +1 Lob Field Boundary Bounce. +20% Lob Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Brave Bomber | Brave, Demo, Demo, Brave | Brave Bee lobs Buzz Bomb+ when Gathering | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Brilliant Blend | Fuzzy, Commander, Diamond (all ability_rate mutation) | +5% Motivating Nectar | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Brilliant Bombs | Demo★, Bucko★, Diamond★ | +10% Blue Pollen. +10% Bomb Pollen. Honey Gift lobs Buzz Bomb+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bubblegum Grenades | Bubble, Stubborn★, Gummy, Demo | +5% Honey Per Goo. Bubbles popped over Goo are empowered. They consume the Goo to collect more pollen, lob a Buzz Bomb+, and deal damage to nearby enemies. | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bullies | Rascal, Baby, Rascal (all attack mutation) | x1.2 Bomb Pollen. +10% Unique Instant Conversion. +10% Bee Attack. -25% Baby Love Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Bumble Buddies | Bumble, Basic, Bumble | +10% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Buzz Buds | Shy, Shocked, Demo | Blooms lob Buzz Bomb+ | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Buzzble Buddies | Demo, Bubble, Bubble, Demo | Bubbles have a 5% chance to lob Buzz Bomb+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Call of The Pride | Lion, Tabby, Lion | Scratch causes every Lion Bee to lob a Buzz Bomb+ | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Candlestack | Fire, Fire, Fire | Bomb Combo grants +10% Flame Pollen per stack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Cat Nap | Stubborn★, Exhausted★, Tabby★ | +25% Tabby Bee Pollen. Tabby Love lobs 2 Inspires | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Cayennester | Spicy, Bumble, Spicy | x1.1 Red Field Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Chain Of Command | Commander★, Shocked★, Commander★ | Token Links lob Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Chain Of Stars | Diamond★, Basic★, Photon★, Rad★ | Inspire has a 25% chance to spawn a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Chubby Cheeks | Bumble★, Bumble★, Bumble★ | +25% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Colors Of The World Unite | Crimson, Demo, Lion, Cobalt | Red and Blue Pulse each lob a Colorless Pulse. +25% Pulse Pollen. +25% Instant Pulse Conversion | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Cool Catchers | Puppy, Cool, Frosty | +1 Lob Bounce. +10% Lob Size. -10% Lob Speed | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Cosmic Coconuts | Looker★, Fuzzy★, Carpenter★ | Catching a Coconut has a 50% chance to spawn a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Courage | Brave, Brave, Brave, Brave | +4 Brave Bee Attack | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Crater Conversion | Exhausted, Demo, Exhausted, Demo | +50% Unique Instant Buzz Bomb Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Crystal Snowballs | Diamond, Diamond, Frosty (all convert_amount mutation) | +10% Convert Rate. +10% Blue Pollen. Honey Gift lobs Blue Bomb+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Culling Polygons | Spicy, Vector, Bubble (all energy mutation) | +20% Triangulate Pollen. Every Flame or Bubble caught in a Triangulate is consumed to lob a Buzz Bomb+ | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Dazzling Drain | Buoyant★, Diamond★, Vector★, Diamond★ | x1.05 Convert Rate. Diamond Drain lobs 3 Blue Bomb+. Diamond Drain lobs 3 Buzz Bomb+. Diamond Drain lobs 3 Inspires | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Degunkulation | Vector★, Vector★, Honey★ (all ability_rate mutation) | +10% White Pollen. Triangulates consume Goo to gain between x1.1-x2 Pollen | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Demo Derby | Demo, Hasty, Demo, Hasty | Haste lobs Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Detonation Marks | Demo, Honey, Bomber, Carpenter | Marks lob Buzz Bomb when first activated | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Detonation Team | Commander, Demo, Bomber | +1 Max Bomb Combo Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Distraction | Demo, Demo, Looker, Looker | Focus lobs Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Double Time | Stubborn★, Looker★, Digital★ | All Ability Tokens have a 10% chance to lob copies of themselves. x0.5 Ability Token Lifespan | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Duping Dippers | Digital, Basic, Shy (all ability_rate mutation) | Bees lob one of their abilities when sipping from a Planter | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Emboldening Song | Buoyant, Bumble, Music | Melody grants +25% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Epic Jugglers | Shocked, Frosty, Exhausted, Commander (all ability_rate mutation) | +10% Lob Pollen. +10% Unique Lob Instant Conversion. +100% Epic Bee Ability Rate. Epic Bees lob Abilities instead of making Ability Tokens | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Epic Squad | Bubble, Riley, Honey, Bucko, Fire | +20% Epic Bee Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Epic Winners | Frosty★, Commander★, Honey★, Exhausted★, Rage★ | Epic Bees have a 5% chance to lob Inspire when gathering | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Evapor-Hate | Cool, Demon, Bucko | Blue Boost grants +5% Unique Instant Conversion per Stack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Explosively Cool | Cool, Bomber, Cool | +10% chance for Blue Boost to lob Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Extra Oomphers | Ninja★, Rascal★, Frosty★ | +25% Bomb Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fast Fetchers | Hasty, Puppy, Demo (all movespeed mutation) | +50% Lob Pollen. +25% Lob Speed | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Feel The Force | Lion, Bomber, Ninja (all gather_amount mutation) | +25% Bomb Pollen. +25% Unique Instant Bomb Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fertile Fields | Basic, Bear, Festive, Fuzzy (all gather_amount mutation) | +1 Max Field Boost Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fervent Wish | Fire★, Spicy★, Diamond★, Spicy★ (all ability_rate mutation) | +10% Dark Flame Pollen. Dark Flames have a 5% chance to summon a Shooting Star when spawned | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fighter Jet | Vector★, Commander★, Carpenter★, Precise★, Vector★ (all movespeed mutation) | +10% White Pollen. +10% White Field Capacity. +10% Unique Instant Conversion. Triangulates lob Buzz Bomb+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Flames of Fury | Spicy★, Rage★, Spicy★ (all critical_chance mutation) | +10% Flame Pollen. Inferno lobs Rage. Rage grants +10% Flame Pollen per stack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fleeting Focus | Baby, Looker, Hasty (all ability_rate mutation) | +2 Max Focus Stacks. x0.5 Focus Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fleeting Marks | Carpenter★, Precise★, Hasty★, Vector★ (all movespeed mutation) | +2 Max Pollen Mark Stacks. +2 Max Honey Mark Stacks. x0.75 Pollen Mark Duration. x0.75 Honey Mark Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fleeting Tune | Hasty, Exhausted, Music | Melody grants an additional +50% Critical Power. x0.5 Melody Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Floating Wish | Tadpole★, Buoyant★, Bumble★, Shocked★ (all ability_rate mutation) | +10% Capacity. Hitting a Balloon with a Tidal Wave spawns a Shooting Star | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Flow State | Music★, Commander★, Looker★ (all energy mutation) | +10% Focus Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Flower Power | Shy★, Fuzzy★, Baby★, Fuzzy★, Shy★ | Blooms may summon a Shooting Star. Chance increases with Bloom level. | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Forest Fire | Demon, Bear, Fire | Bear Morphs grant +25% Unique Instant Conversion. Bear Morph grants +25% Flame Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Forever Young | Basic★, Baby★, Basic★, Diamond★, Basic★ (all ability_rate mutation) | Gifted Basic Bees with Ability Rate Mutations lob Inspire when gathering. x0.75 Pollen. x0.75 Inspire Duration. x0.75 Lob Size | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Frisbee Team | Bucko, Commander, Puppy | +20% chance for Blue Boost to lob Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Frog's Farewell | Tadpole, Tadpole, Tadpole, Bomber (all gather_amount mutation) | +10% Bubble Pollen. +10% Bomb Pollen. Frogs lob Blue Bomb+ when they despawn. Gifted Frogs have a 5% chance to lob Inspire when they despawn | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Furry Frenzy | Fuzzy, Bear, Lion | +20% chance for Buzz Bomb to lob Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Furry Friends | Tabby, Bear, Puppy | +10% Event Bee Pollen. +10% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Fusion Bomb | Bubble, Bomber, Fire | +20% Unique Instant Bomb Conversion. +20% Bomb Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Getting Revenge | Precise, Vector, Bucko | +15% White Pollen. +15% Red Pollen. +5% Unique Instant Conversion. -30% Blue Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Goo Unit | Honey, Brave, Gummy | +5% Honey Per Goo. +5% Honey From Tokens | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Gotta Go Fast | Hasty, Ninja, Lion (all movespeed mutation) | +1% Bee Movespeed. +5% Bee Attack Speed | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Greyscale | Brave, Vector, Shy | +10% White Pollen. +10% White Field Capacity. +10% Bomb Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Gummy Force | Commander★, Precise★, Bomber★, Gummy★ | +5% Honey Per Goo. Bombs lob Globs | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Happy Cat | Tabby★, Rascal★, Fuzzy★ | Scratch Pollinates flowers. Scratch lobs Inspire | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Hateful Heart | Bumble, Demon, Demon | +20% Red Field Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Hive Hustle | Honey, Festive, Basic (all convert_amount mutation) | x1.2 Convert Rate at Hive | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Honey Buds | Shy, Stubborn, Honey | +10% Honey From Tokens. Blooms lob Honey Gift | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Honey Fountain | Carpenter, Stubborn, Honey | Honey Marks lob Honey Gift when first activated | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Hot Air Balloon | Demon★, Fire★, Buoyant, Fire★ | Balloons over Flames lob 1 Buzz Bomb every 5 seconds. x1.2 Hive Balloon Convert Rate | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Hot Potato | Demon★, Fire★, Fuzzy★, Demon★ | Fuzz Bombs lob Inferno | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Hot Shot | Demon, Crimson, Precise | +5% Critical Power. +15% Unique Instant Red Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Hyper Pop | Tadpole★, Stubborn★, Music★ (all energy mutation) | +10% Bubble Pollen. Melody spawns 2 Bubbles on the field | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| I Want My Honey And I Want It Now | Honey★, Stubborn★, Diamond★, Gummy★ (all convert_amount mutation) | +10% Honey From Tokens. x1.2 Convert Rate | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Imploders | Bubble, Hasty, Commander | +10% Bomb Pollen. +10% Bubble Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Inciner-Hate | Demon, Demon, Photon | +20% Unique Instant Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Instant Gratification | Honey★, Vector★, Precise★, Demon★ (all instant_conversion mutation) | +10% White Pollen. +10% Unique Instant Conversion. +10% Honey From Instant Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Jugglers | Bomber, Puppy, Bomber | +1 Lob Bounce. Fetch lobs Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| King Of Fighters | Brave★, Rage★, Lion★ (all attack mutation) | +1 Bee Attack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Knock On Wood | Carpenter, Commander, Basic | +10% Bomb Pollen. Catching a Coconut lobs a Buzz Bomb+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Leader's Wish | Carpenter★, Bucko★, Commander★, Lion★, Riley★ | x1.2 Tool Pollen. Every 40th Collector Swing spawns a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Leafy Landmines | Bomber, Looker, Rascal | Leaves lob Buzz Bomb+ | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Legendary Squad | Music, Lion, Baby, Ninja, Carpenter | +20% Legendary Bee Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Lickity Split | Bomber, Tadpole, Demo, Buoyant | +25% Unique Instant Bomb Conversion. Frogs lob Buzz Bomb+ when they lick a Balloon | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Limit Breakers | Diamond, Windy, Shy | +1 Max Color Boost Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Liquid Gold | Diamond★, Tadpole★, Honey★ | +1 Lob Field Boundary Bounce. Golden Bubbles lob Honey Gift | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Little Legion | Stubborn, Brave, Hasty, Bomber | +1 Bee Attack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Lobbing Links | Rage, Exhausted, Music, Shocked | Token Link lobs Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Lobflation | Buoyant, Honey, Buoyant | +10% Capacity. +25% Lob Size | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Locked In | Looker, Photon, Precise | +1 Max Focus Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Loose Tooth | Shocked, Lion, Lion (all critical_chance mutation) | +1 Lion Bee Attack. Lion Bee has a tiny chance to lob a Stinger when attacking (increases with bee lvl) | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Lucky Stars | Diamond★, Festive★, Baby★, Honey★ | +10% Loot Luck | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Malice | Demon, Vicious, Demon | +25% Unique Instant Bomb Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Meal Replacement | Rad, Honey, Fuzzy (all convert_amount mutation) | +5% Satisfying Nectar | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Melting Malice | Demon★, Demon★, Demon★ | +20% Unique Instant Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Melting Point | Frosty, Honey, Demon (all convert_amount mutation) | +20% Unique Instant Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Microboosters | Cool, Basic, Rad | +5% Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Mischief Maker | Rascal, Rascal, Rascal | +1 Lob Bounce. Defeating an enemy on a field lobs a Red Bomb | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Molotovers | Rascal, Demo, Demon | +20% chance for Red Bomb to lob Red Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Money Mark | Honey, Stubborn, Honey | Pollen Marks lob Honey Gift when first activated | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| My Mixtape | Spicy, Fire, Music | Melody has a 5% chance to lob Inferno | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Myth-O-Logy | Precise, Tadpole, Fuzzy, Vector, Buoyant, Spicy | x1.1 Capacity. Mythic Bees have a 5% chance to lob copies of their ability when spawning an Ability Token | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Mythic Trio | Tadpole, Vector, Spicy | +5% Mythic Bee Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Natural Disaster | Demo, Demon, Windy | Tornado lobs Buzz Bombs+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Nectar Of The Gods | Shy★, Fuzzy★, Shy★ (all convert_amount mutation) | +5% Nectar | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Normies | Hasty, Stubborn, Bomber, Bumble, Brave | +10% Pollen. +10% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| On The Mark | Carpenter★, Carpenter★, Fuzzy★ | Hitting a Mark with a Petal Shuriken, Gummyball, or Tidal Wave lobs Buzz Bomb | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Out Of Reach | Shocked★, Exhausted★, Rage★ | +25% Lob Pollen. Token Link no longer collects Tokens. Token Link lobs Buzz Bomb+ twice | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Peekaboo | Shocked, Baby, Looker | Baby Love lobs Buzz Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Pentamarks | Vector★, Stubborn★, Basic★, Hasty★, Vector★ (all gather_amount mutation) | +5% Mark Ability Pollen. Catching 5 or more Marks in a Triangulate spawns a Shooting Star | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Petals in the Wind | Fuzzy★, Shy★, Windy★ | Blooms have a 5%-75% chance to lob White Boost. Chance increases with Bloom Level. | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Popular Pupil | Cool, Cool, Cobalt | +20% Instant Blue Bomb Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Prairie Dogs | Looker, Commander, Puppy | Fetch lobs Focus | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Pre-Workout | Fuzzy, Rage, Lion (all attack mutation) | +5% Invigorating Nectar | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Puddle Buddies | Bumble, Bubble, Tadpole, Cool | +10% Blue Field Capacity. +10% Blue Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Pyronado | Demon, Windy, Fire, Spicy | Flames hit by Tornado lob Red Bombs | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Quick Converters | Brave, Diamond, Honey (all convert_amount mutation) | x1.1 Convert Rate | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Rare Squad | Brave, Cool, Stubborn, Rad, Looker | +20% Rare Bee Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Rascal Traps | Rascal, Shy, Basic | +1 Lob Field Boundary Bounce. +10% Red Bomb Pollen. Blooms lob Red Bomb | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Ray Of Light | Fuzzy, Photon★, Fuzzy | Beamstorm fully Pollinates hit flowers | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Reaction Time | Looker★, Stubborn★, Bucko★, Hasty★ | x1.25 Capacity. x0.5 Ability Token Lifespan | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Red Buds | Riley, Rad, Shy | Blooms lob Red Boost | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Red Faction | Precise★, Riley★, Rad★ | +1 Max Red Boost Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Red Handed | Bumble, Shy, Shy | +20% Red Field Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Red Riches | Diamond, Diamond, Riley (all convert_amount mutation) | +10% Red Pollen. +10% Honey From Tokens. Honey Gift lobs Red Boost | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Red Team Go! | Rad, Rascal, Riley | +15% Red Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Rest Azured | Ninja, Diamond, Exhausted (all gather_amount mutation) | +10% Blue Pollen. +10% Blue Bomb Pollen. +10% Bee Energy | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Rock Star | Buoyant★, Spicy★, Vector★, Music★, Music★ (all critical_chance mutation) | Melody grants +25% Super-Crit Power. Melody has a 50% chance to spawn a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Safari | Hasty, Looker, Shocked, Lion | +10% Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Secret Assault | Ninja, Ninja, Ninja | Ninja Bees have a 50% chance to lob Blue Bomb when gathering | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Sensei's Speed | Brave, Ninja, Brave | +100% Brave Bee Attack Speed. +25% Brave Bee Movespeed. +2 Brave Bee Attack | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Shuriken Shards | Ninja★, Bubble★, Ninja★ | Popping a Bubble with a Petal Shuriken or Tidal Wave lobs a Blue Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Sillies | Rascal, Basic, Bumble, Bubble | +25% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Sip Of Life | Shy★, Gummy★, Shy★ (all gather_amount mutation) | +5% Honey Per Goo. Bees have a 10% chance to lob Inspire when sipping from Planters | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Sleepy-Time Tea | Baby, Exhausted, Fuzzy (all convert_amount mutation) | +5% Comforting Nectar | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Snowball Fighters | Bumble, Frosty, Ninja | +20% chance for Blue Bomb to lob Blue Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Soda Sippers | Bubble, Stubborn, Fuzzy (all convert_amount mutation) | +5% Refreshing Nectar | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Spelunky Pup | Honey, Puppy, Rascal | Puppy Love lobs Treats | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Sprout Slayers | Looker, Riley, Lion (all gather_amount mutation) | +10% Bee Gather Pollen. x2 Damage to Sprouts | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Static Fur | Lion, Fuzzy, Basic (all gather_amount mutation) | +25% Bee Gather Pollen. +25% Instant Bee Gather Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Stuck In Our Ways | Stubborn, Demo, Stubborn | Pollen Marks lob Buzz Bomb+ when first activated | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Super Rangers | Crimson★, Photon★, Cobalt★ | Photon Bee learns Colorless Pulse. Colorless Pulse lobs Red and Blue Pulse. +25% Instant Pulse Conversion | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Swift Scooper | Hasty, Hasty, Hasty | +10% Collector Speed | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| TNT Time | Bomber, Bomber, Demo | +20% Bomb Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Teddy Toss | Shy★, Exhausted★, Bear★, Baby★ | Bear Morph lobs Inspire | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Tenuous Collaboration | Bucko, Cool, Rad, Riley | Color Boosts grant +1% Pollen per stack. x0.75 Color Boost Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Accelerators | Rad★, Hasty★, Cool★ | Color Boosts grant an additional 10% Pollen of their color per stack. x0.5 Color Boost Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Defenders | Brave, Basic, Brave | +2 Rare Bee Attack | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Diligent | Fuzzy, Demon, Vector (all gather_amount mutation) | +50% Unique Instant Bee Gather Conversion | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Furious | Precise★, Rage★, Rage★ (all critical_chance mutation) | Rage grants +1% Super Crit Chance per stack | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Handsome | Honey, Honey, Honey | Honey Gift has a 75% chance to lob Honey Gift | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Infants | Puppy★, Tadpole★, Baby★ | +10% Baby Love Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Kindlers | Shy★, Carpenter★, Fire★ (all gather_amount mutation) | Catching a Bloom Petal has a 50% chance to spawn a Flame on the field | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Main Event | Gummy, Tabby, Bear, Photon, Festive, Puppy | x1.05 Event Bee Pollen. x1.05 Bee Gather Pollen. x1.05 Capacity. x1.05 Convert Rate | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Non-Chalanters | Bucko, Cool, Cool, Cool | +1 Max Blue Boost Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Observed | Basic, Looker, Looker | +10% Critical Power | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Overclockers | Hasty★, Digital★, Ninja★ | x2 Duped Ability Pollen. +50% Unique Instant Duped Ability Conversion. x0.5 Duped Ability Token Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Pluckers | Shy★, Tadpole, Tadpole, Stubborn★ | +10% Bubble Pollen. Catching a Bloom Petal spawns a Bubble on the field | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Radicals | Rad, Rad, Rad, Riley | +1 Max Red Boost Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Sprinters | Shy, Ninja, Hasty (all ability_rate mutation) | +2 Max Haste Stacks. x0.5 Haste Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Synthesizers | Digital, Music, Music, Cool | +20% Melody Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Three Kings | Lion, Lion, Lion | +10% Pollen. +10% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| The Undyed | Hasty, Brave, Bomber | +10% White Pollen | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Timmy's Wish | Lion★, Lion★, Lion★ | Lion Bees have a 10% chance to spawn a Shooting Star when gathering | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Tiny Dancers | Precise, Baby, Bomber (all gather_amount mutation) | +50% Lob Pollen. -40% Lob Size | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Tis The Season | Frosty★, Frosty★, Festive★, Frosty★ | Festive Gift lobs Snowflakes (during Beesmas Only) | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Tough Crowd | Looker, Commander, Rage | Focus has a 20% chance to lob Rage | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Traffic Jam | Rage, Stubborn, Stubborn | +1 Max Rage Stacks | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Traitor | Demon, Riley, Bubble | Bubbles have a 10% chance to lob Red Bomb | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Trampoline | Vector, Demo, Vector | +1 Lob Field Boundary Bounce. +10% Triangulate Pollen. Lobs bounce off of Triangulates | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Tri-Top Triad | Bucko★, Vector★, Riley★ | Triangulates spawn a Shooting Star for every Red or Blue Boost they collect | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Tri-Toss | Demo, Vector, Commander | +10% White Pollen. Buzz Bombs collected with Triangulate lob Buzz Bomb+ | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Triangle Trap | Vector, Vicious, Vector, Vector | Enemies caught in a Triangulate are Impaled | no | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| True Blue | Diamond, Frosty, Cool, Bucko, Ninja, Bubble | +10% Blue Pollen. +10% Blue Bomb Pollen. +10% Blue Field Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Unbelievable Bloat | Shocked, Bumble, Bumble, Shocked | +20% Capacity | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Unexpected Surprise | Shy★, Buoyant, Shocked★ (all critical_chance mutation) | +20% Capacity. Bombs have a 0.5% chance to lob Inspire | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Viscous Bee | Honey, Vicious, Honey (all attack mutation) | +1 Blue Bee Attack. Honey Mark lobs Blue Bomb+ | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Walk On The Wild Side | Vicious★, Lion★, Spicy★, Music★, Ninja★ | x1.2 Capacity. Haste grants x1.05 Pollen per Stack. x0.5 Haste Duration | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| White Out | Vector, Fuzzy, Bomber (all instant_conversion mutation) | +20% Unique Instant Triangulate Conversion. +20% Unique Instant Bomb Conversion. Catching a lobbed Bomb has a 5% chance to lob White Boost | partly | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Winds Of Wealth | Honey★, Windy★, Diamond★ | Honey Gift lobs White Boost | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Wish Upon A Star | Music★, Music★, Music★ | Melody has a 25% chance to spawn a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Wish Upon a Mark | Stubborn★, Shocked★, Cool★, Carpenter★ | +10% White Pollen. Standing in a Mark for 5 seconds spawns a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Wishful Wealth | Honey★, Honey★, Honey★ | Honey Gifts spawns a Shooting Star | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |
| Yellow Magic Orchestra | Hasty, Honey, Music | Melody grants +25% Honey From Tokens. Melody has a 25% chance to lob Honey Gift | yes | [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos) |

## Sources

- [Fandom wiki: Ability Tokens (datamined page, saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Ability_Tokens)
- [Fandom wiki: Buffs & Debuffs (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Buffs_%26_Debuffs)
- [Fandom wiki: Passive Abilities (saved copy)](https://bee-swarm-simulator.fandom.com/wiki/Passive_Abilities)
- [Fandom wiki: Dark Scythe (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Dark_Scythe)
- [Fandom wiki: Digital Bee and Passive Abilities](https://bee-swarm-simulator.fandom.com/wiki/Digital_Bee)
- [Fandom wiki: Flame (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flame)
- [Fandom wiki: Goo (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Goo)
- [Fandom wiki: Balloon (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Balloon)
- [Fandom wiki: Flowers (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Flowers)
- [Fandom wiki: Energy (read through search results only)](https://bee-swarm-simulator.fandom.com/wiki/Energy)
- [TechWiser bee mechanics guide, read Dec 26 2026](https://techwiser.com/bee-swarm-simulator-bee-mechanics-guide/)
- [Fandom wiki: Bond](https://bee-swarm-simulator.fandom.com/wiki/Bond)
- [Token timer datamine sheet (riot003)](https://docs.google.com/spreadsheets/d/1J_-839-bUuO9hUhTiBzkCQmBhMWAaBb9pqei3RUjTMg/edit)
- [TechWiser bee list, Jan 8 2026](https://techwiser.com/bee-swarm-simulator-all-bees-list-stats/)
- [TechWiser stats and mechanics, Jan 17 2026](https://techwiser.com/bee-swarm-simulator-stats-mechanics-guide/)
- [BSS Tools: Best Hive Combos by Color (saved copy, December 24, 2026)](https://bss-tools.com/hive-combos)
- [BSSMeta hive meta, checked Nov 20 2026](https://bssmeta.org/guides/hive-meta)
- [BSSMeta blue builds, Nov 21 2026](https://bssmeta.org/guides/hive-builds-blue)
- [BSSMeta red builds, Nov 21 2026](https://bssmeta.org/guides/hive-builds-red)
- [BSSMeta white builds, Nov 21 2026](https://bssmeta.org/guides/hive-builds-white)
- [BSSMeta red boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-red)
- [BSSMeta white boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-white)
- [Blue Honeyday Guide (undated)](https://docs.google.com/document/d/12LLSKMxFF0XK1nBVk4tEKEcrZVBlOmrdLGw-Q20Qwl4/edit)
- [BSSMeta Hive Combos, checked Dec 25 2026](https://bssmeta.org/guides/hive-combos)
- [BSSMeta hive catalog (bees, mutation ranges)](https://bssmeta.org/data/hive-catalog.json)
- [BSSMeta gear, items and fields](https://bssmeta.org/guides/gear)
- [BSSMeta blue boosting guide, Nov 21 2026](https://bssmeta.org/guides/boosting-blue)
- [BSSMeta planters and nectar](https://bssmeta.org/guides/planters)
- [BSSMeta mutations and gifted](https://bssmeta.org/guides/mutations-gifted)
- [BSSMeta glossary](https://bssmeta.org/guides/glossary)
- [TechWiser beequip list, Jan 6 2026](https://techwiser.com/all-bee-swarm-simulator-beequips/)
- [BSSMeta beequip pools](https://bssmeta.org/data/beequips.json)
- [BSSMeta amulets](https://bssmeta.org/guides/amulets)
- [BSSMeta leveling data](https://bssmeta.org/data/leveling.json)
- [CamBloxPlays capacity reading, Dec 14 2026](https://www.youtube.com/watch?v=ofktC9olqfM)
- [Rosenberry Rooms bee mechanics (low quality)](https://www.rosenberryrooms.com/bee-swarm-simulator-bee-mechanics-guide/)
- [Colodox, Dec 21-22 2026](https://www.youtube.com/watch?v=E_fYq8m8Zlc)
- One player's macro logs, Dec 2026 (summaries only, not included)
- Fuzzy Macro walking patterns (BSD 3-Clause license, Fuzzy Team)
- No source found: configurable assumption
