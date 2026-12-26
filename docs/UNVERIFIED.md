# What is not verified

Nothing here was tested in the game by this project. Everything below has no solid source. The simulator uses the middle value, and every Monte Carlo test varies it inside the range.

## Mechanics without a source

| Mechanic | Value used | Range tested | Unit |
|---|---|---|---|
| Account pollen multiplier not modelled | 1 | 0.1 to 40 | x |
| Account capacity multiplier not modelled | 1 | 0.5 to 4 | x |
| Account convert rate multiplier not modelled | 1 | 0.3 to 20 | x |
| Flight to the hive and back when tired | 14 | 6 to 24 | s |
| How far from you bees pick flowers | 22 | 14 to 34 | studs |
| Extra pollen when a bee gathers its own colour | 1 | 1 to 1.5 | x |
| Share of tokens missed for reasons not simulated | 0 | 0 to 0.9 | share |
| Token pickup distance | 6 | 4 to 9 | studs |
| How far from you marks land | 30 | 15 to 50 | studs |
| Bubbles can land critical hits | 1 | 0 to 1 | 0 or 1 |
| Bubble touch distance | 6 | 4 to 9 | studs |
| Share of a flower a popped bubble regrows | 1 | 0.4 to 1 | share |
| Seconds between frog hops | 4 | 2 to 8 | s |
| Frog hop distance | 16 | 8 to 28 | studs |
| Frog token reach | 8 | 4 to 14 | studs |
| Balloon capacity per bee level | 0 | 0 to 0.05 | +% |
| How far from you balloons appear | 18 | 8 to 36 | studs |
| Balloon drift speed | 1.5 | 0.5 to 4 | studs/s |
| Hive balloon deflation at 1x bag | 5.65e-05 | 3e-05 to 0.0001 | per s |
| Deflation growth with balloon size | 1.155 | 1 to 1.3 | power |
| Tokens each balloon drops in a Surprise Party | 3 | 1 to 6 | tokens |
| Blessing curve exponent | 0.169 | 0.15 to 0.19 | power |
| Bubbles when Pop Star ends | 8 | 3 to 20 | bubbles |
| Bubble Bloat curve exponent | 0.7 | 0.4 to 1 | power |
| How far from you stars land | 28 | 12 to 55 | studs |
| Star catch distance | 8 | 5 to 12 | studs |
| Bee hits per Petal Storm | 25 | 10 to 60 | hits |
| Shuriken flight distance | 45 | 25 to 70 | studs |
| Bee hits per wand shuriken | 1.5 | 0.5 to 4 | hits |
| Coconut catch distance | 8 | 5 to 12 | studs |
| Natural regrowth per flower | 1 | 0.3 to 3 | base pollen/s |
| Regrowth per sprinkler power | 1 | 0.4 to 2.5 | base pollen |
| Flowers that start at tier 2 | 0.35 | 0.2 to 0.45 | share |
| Flowers that start at tier 3 | 0.15 | 0.05 to 0.3 | share |
| Old flat goo bonus | 0.25 | 0.25 to 0.25 | +% |
| Chance you run to a lob in time when you play by hand | 0.5 | 0.2 to 1 | chance |
| How far lobs land | 20 | 8 to 40 | studs |
| Share of lobbed abilities that count as collected tokens | 0 | 0 to 1 | share |
| Seconds for a star to land | 2.5 | 1.5 to 4 | s |
| Power of the small bomb copies (Boom, Boom, Boom, Boom!!) | 0.5 | 0.2 to 1 | x |
| Fuzzy Coat pollination chance | 0.5 | 0.2 to 1 | chance |
| Seconds before bees start converting | 4 | 2 to 8 | s |
| Stacks per second near a flame | 5 | 2 to 10 | stacks/s |
| Seconds near flames for full Flame Heat | 20 | 10 to 20 | s |
| How close to a flame counts | 8 | 5 to 12 | studs |
| How close a lob must land to touch you | 6 | 4 to 9 | studs |
| How close you must walk to touch a target | 8 | 5 to 12 | studs |
| Seconds until the targets are shot | 4 | 3 to 6 | s |
| Bee attack per bee level | 0.05 | 0.05 to 0.05 | per level |
| Any Boost token counts for Scorching Star | 0 | 0 to 1 | 0 or 1 |
| How long goo stays on a flower | 10 | 5 to 20 | s |
| Gummyball stacks from one fresh goo flower | 2 | 1 to 5 | stacks |
| How long a Gummyball bounces | 15 | 8 to 25 | s |
| Gummyball speed | 60 | 40 to 90 | studs/s |
| How close a Gummyball must pass to hit something | 8 | 6 to 10 | studs |
| Seconds of collecting goo until a Gummy Star is full | 30 | 15 to 45 | s |
| Flowers one Gumdrop covers | 30 | 15 to 50 | flowers |
| Account honey per pollen not modelled | 1 | 1 to 1 | x |
| Share of marks you stay in when you play by hand | 0.5 | 0.2 to 0.8 | share |
| How often you do what you want with the targets when you play by hand | 0.8 | 0.5 to 1 | chance |
| Field corruption without any drives | 0.05 | 0 to 0.2 | share |
| Field corruption from 500 Glitched Drives | 0.5 | 0.3 to 0.7 | share |
| Field corruption from 500 drives of the field's color | 0.45 | 0.2 to 0.6 | share |
| Flowers a Smile Token collects from | 29 | 13 to 49 | flowers |
| By hand: how long you watch your honey before deciding to stay with a full bag | 20 | 10 to 40 | s |

## Combos that are not (fully) simulated

155 of 204 combos are fully simulated. The rest only change fighting, looks or things outside field farming, or have an effect whose rule nobody has written down.

- **Aphid Hunters**: +5% Bee Attack. x2 Damage to Aphids. Aphids drop a Stinger
- **Balloon Barrage**: +10% Bomb Pollen. +10% Lob Pollen. Hitting a Balloon with a Tidal Wave always lobs a Buzz Bomb+
- **Battle Momentum**: Haste grants +2% Bee Attack Speed per stack
- **Blue Buds**: Blooms lob Blue Bomb+
- **Bluems**: Blooms lob Blue Boost
- **Brilliant Blend**: +5% Motivating Nectar
- **Bubblegum Grenades**: +5% Honey Per Goo. Bubbles popped over Goo are empowered. They consume the Goo to collect more pollen, lob a Buzz Bomb+, and deal damage to nearby enemies.
- **Buzz Buds**: Blooms lob Buzz Bomb+
- **Call of The Pride**: Scratch causes every Lion Bee to lob a Buzz Bomb+
- **Colors Of The World Unite**: Red and Blue Pulse each lob a Colorless Pulse. +25% Pulse Pollen. +25% Instant Pulse Conversion
- **Courage**: +4 Brave Bee Attack
- **Culling Polygons**: +20% Triangulate Pollen. Every Flame or Bubble caught in a Triangulate is consumed to lob a Buzz Bomb+
- **Degunkulation**: +10% White Pollen. Triangulates consume Goo to gain between x1.1-x2 Pollen
- **Duping Dippers**: Bees lob one of their abilities when sipping from a Planter
- **Floating Wish**: +10% Capacity. Hitting a Balloon with a Tidal Wave spawns a Shooting Star
- **Flower Power**: Blooms may summon a Shooting Star. Chance increases with Bloom level.
- **Gotta Go Fast**: +1% Bee Movespeed. +5% Bee Attack Speed
- **Honey Buds**: +10% Honey From Tokens. Blooms lob Honey Gift
- **Hot Air Balloon**: Balloons over Flames lob 1 Buzz Bomb every 5 seconds. x1.2 Hive Balloon Convert Rate
- **Leafy Landmines**: Leaves lob Buzz Bomb+
- **Lickity Split**: +25% Unique Instant Bomb Conversion. Frogs lob Buzz Bomb+ when they lick a Balloon
- **Loose Tooth**: +1 Lion Bee Attack. Lion Bee has a tiny chance to lob a Stinger when attacking (increases with bee lvl)
- **Meal Replacement**: +5% Satisfying Nectar
- **Mischief Maker**: +1 Lob Bounce. Defeating an enemy on a field lobs a Red Bomb
- **Nectar Of The Gods**: +5% Nectar
- **On The Mark**: Hitting a Mark with a Petal Shuriken, Gummyball, or Tidal Wave lobs Buzz Bomb
- **Pentamarks**: +5% Mark Ability Pollen. Catching 5 or more Marks in a Triangulate spawns a Shooting Star
- **Petals in the Wind**: Blooms have a 5%-75% chance to lob White Boost. Chance increases with Bloom Level.
- **Pre-Workout**: +5% Invigorating Nectar
- **Pyronado**: Flames hit by Tornado lob Red Bombs
- **Rascal Traps**: +1 Lob Field Boundary Bounce. +10% Red Bomb Pollen. Blooms lob Red Bomb
- **Ray Of Light**: Beamstorm fully Pollinates hit flowers
- **Red Buds**: Blooms lob Red Boost
- **Sensei's Speed**: +100% Brave Bee Attack Speed. +25% Brave Bee Movespeed. +2 Brave Bee Attack
- **Sip Of Life**: +5% Honey Per Goo. Bees have a 10% chance to lob Inspire when sipping from Planters
- **Sleepy-Time Tea**: +5% Comforting Nectar
- **Soda Sippers**: +5% Refreshing Nectar
- **Spelunky Pup**: Puppy Love lobs Treats
- **Sprout Slayers**: +10% Bee Gather Pollen. x2 Damage to Sprouts
- **Super Rangers**: Photon Bee learns Colorless Pulse. Colorless Pulse lobs Red and Blue Pulse. +25% Instant Pulse Conversion
- **The Defenders**: +2 Rare Bee Attack
- **The Kindlers**: Catching a Bloom Petal has a 50% chance to spawn a Flame on the field
- **The Pluckers**: +10% Bubble Pollen. Catching a Bloom Petal spawns a Bubble on the field
- **Tis The Season**: Festive Gift lobs Snowflakes (during Beesmas Only)
- **Trampoline**: +1 Lob Field Boundary Bounce. +10% Triangulate Pollen. Lobs bounce off of Triangulates
- **Tri-Top Triad**: Triangulates spawn a Shooting Star for every Red or Blue Boost they collect
- **Tri-Toss**: +10% White Pollen. Buzz Bombs collected with Triangulate lob Buzz Bomb+
- **Triangle Trap**: Enemies caught in a Triangulate are Impaled
- **White Out**: +20% Unique Instant Triangulate Conversion. +20% Unique Instant Bomb Conversion. Catching a lobbed Bomb has a 5% chance to lob White Boost

## Abilities that are missing

Red and white hives rest on more guesses than blue ones, so trust the order of hives more than the honey number.

- **Red:** the simulator has targets, Precision, Precise Marks, dark flames, Flame Fuel, X-Flame, Ignite and all of Scorching Star. How bee attack grows with level decides what targets collect, and no source says it exactly. One red hive makes 500 billion to 1 trillion an hour by hand; the simulator gives about 900 billion for it without drives. That is one hive, so other red hives can still be off.
- **White:** goo, Gummyballs, Gummyball Combo, Gummy Star, Gummy Morph and Coin Scatter are in. How fast the Gummyballer fills up is a guess, and white honey depends on it more than on anything else. The field boosts of Guiding Star are missing.
- **By hand:** how many tokens you walk to, how often you hit the targets you want and how long you stay in marks are guesses you can partly set yourself. Rare items are not included.
- **Digital Bee:** what each drive adds to the bee comes from the wiki. How much it adds to the field corruption is a guess, because no source gives a number. The game shows how strong the lowest and highest corruption are, and those are used. Map Corruption and the extra corruption after a Smile Token are left out.
- **Blue:** Bloom lobs (Bluems, Blue Buds).

## Reading the account from the game

Run once on the real game, in an 800 by 923 window with no hive claimed. The corrected version was checked against the pictures of that run, not in a second live run. Not tried on the real game: the hive picture, reading in full screen, a hive that is claimed, and gear shown next to the hotbar (its place was measured in a picture of the game, but how its text box opens there is not known, so two ways were tested on a drawn game). The bag is worked out from the base capacity, and part of that number can come from something the menus do not show.
