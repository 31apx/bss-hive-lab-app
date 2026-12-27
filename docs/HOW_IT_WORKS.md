# How the simulator works

## One run

The simulator plays one session, by a macro or by hand, as a list of timed events. Each of the 50 bees is separate: it has its own level, gifted state, mutation, beequip, energy, position and ability timers.

1. Bees fly to flowers near you, gather, lose energy, and go back to the hive to sleep.
2. After each gather, abilities that are ready roll their chance. A success drops a token where the bee is. A miss waits for the retry time.
3. You walk the macro's real path through the field (read from the pattern files, never changed). A token is caught if the path passes close enough before it disappears. A share of tokens can also be missed for reasons outside the model. When you choose **By hand**, you also walk to a share of the other tokens (60% unless you change it), choose which targets to touch, stay in marks, run to lobs, and with a full bag you go home only when the trip pays more than what you make by staying. That is checked every second against your honey over the last minute. You never leave while Scorching Star is up.
4. Tokens do what they do in the game: bombs take pollen from flowers, boosts add stacks with their own timers, Token Link collects the other tokens, Inflate Balloons makes balloons, and so on.
5. Flowers are a real grid with the size and colours of the field. A flower holds 30, 45, 60, 75 or 90 pollen at sizes x1 to x5, and bigger ones regrow faster. Gathering lowers a flower, sprinklers and frogs refill it, bubbles sit on it until you touch them.
6. The bag fills. Balloons hold their own pollen, and where they overlap the one with the least pollen collects. When the macro says so, you walk to the hive, convert the bag and the hive balloon, and walk back. The balloon adds to the blessing.
7. Hive combos change the rules for that hive: extra stacks, lobbed tokens, copies of abilities, better boosts.

Nothing is a fixed "average multiplier". Inspire, Melody, Focus, Bubble Bloat and the blessing rise and fall in the run, and bees that overlap waste each other's boosts.

## What is measured

- **A settled session.** Bubble Bloat needs hours to fill up or run out, and it changes honey a lot. Before anything is measured, a run watches how much bloat the hive earns per second, and goes straight to the level it can hold. The blessing is the best one the hive earned itself. So one hour of measuring gives the same honey as a very long session: the difference was at most about 1% in five test hives. Up to version 1.6 the starting bloat still counted, and a red macro hive looked three times too strong.
- **Whole hive trips.** Most honey is booked at the hive, so a run is measured from the start of one trip to the end of another. A field boost that comes and goes is measured over whole boost cycles. Each run starts at a random point of the cycle, and the pollen in the bag and the balloon counts at both ends. One hour is then within about 7% of a very long session.
- **A prepared run** (My account, Stacks and nectar) does the opposite: it measures the first hours with the blessing and bloat you have now.

## Many runs

- A **setting** (called a world in the code) is one full guess for every uncertain mechanic. Forty settings that fit your macro logs are kept.
- Every hive meets the same settings and the same random seeds, so the difference between two hives is much more certain than the honey number itself. That is why results are written as "×1.20 of your current hive".
- The 95% range says how sure the average is. "Worst 1 in 10 settings" says how bad it gets if the guesses go the wrong way.
- "If unconfirmed rules go the worst way" runs the hive again with every unproven combo rule at its worst: lobs bounce once, must land closer to touch you, and do not count as collected tokens. A lob only works when it touches you, so a macro misses most of them.
- Blue, red and white hives can make honey in more than one way (`data/ways.json`). Each way gets its own full search with its own bees and combos. The best hives are then tested on the same random seeds, and the one with more honey is recommended, whatever bees it uses. When the difference is not clear and at most 5%, the one that replaces fewer Mythic Bees is. The result names combos the lead depends on.
- Without a match to your real honey, the app uses the game's own stats menu, worked out once when Read my account finishes. Every stat that is higher in the game than your known gear explains becomes a bonus line, the way badges and stickers add up. A nectar that alone would push a stat above what the game showed was not running, so it is left out of that comparison. These lines stay when you change your hive or its color.
- A multiplier that nothing explains is treated differently, because that is what a potion, boost or event looks like. In the one account it was checked with, they did not match the logged honey. Such multipliers (pollen, honey per pollen, capacity, converting at the hive) only count when you tick "No potion, boost or event was running" under My account. The convert rate is tried from the gear's value up to the one the game showed.
- How close this gets without any match: in the one account it was checked with, the middle of the range was close to the average of the logged sessions. Which multipliers to leave out was decided with those same sessions, so this is not proof for every account.

## Matching your account

Three numbers per account are left open: what is still missing for pollen, capacity and convert rate after your gear and the bonuses the game showed. With complete gear they come out near 1. They are fitted to your macro logs together with the uncertain mechanics. Sessions marked "check" are kept back and only test the prediction.

A macro reads buff icons off the screen and misses many, so a logged uptime only counts as a minimum. How many stacks a buff has while it is seen says more: with real gaps, Blue Boost would never stand near 10 stacks. A fitted number is an estimate, not a confirmed formula.

## Searching for hives

1. Start from your current hive. No finished hive is built in as a target. If you ask for a color your hive does not have, the long-term goals start from random hives of that color.
2. Every combo you could build is tried alone first. Then six separate groups of candidates change bees, move them, or build in one or several real combo shapes. Each group may replace a different number of your plain Mythic Bees, from none to all, so you see what each step buys.
3. A small statistical model (Bayesian regression with Thompson sampling) guesses which change is worth simulating next. Every kept candidate is simulated, not guessed. For each simulated hive the model first improves several hundred drafts step by step. Since 1.7.0 this goes much deeper, so the same number of simulations finds far better hives.
4. Every candidate must obey the hive's hexagon shape, your locked bees, your budget, the bees you will not replace, and your hive color: at least 30 of 50 blue bees for blue, 25 for red and white (you can change this). A bee of the opposite color is only used inside an active combo, or once as a gifted bee for its hive bonus.
   Swapping a plain Mythic Bee counts as effort, so each one has to bring about 1% more honey.
   Hives are compared in many settings. How strongly a setting reacts to any change is measured and taken out, because it hid real differences between hives.
5. Every combo that was left out is built into the best hive and simulated once more. The ones that clearly help stay in. The rest are listed with the change they caused, or with what you would need for them.
6. The best different ideas are tested again on seeds the search never saw. Only those numbers are shown.

The tags "Creators pick it for blue" come from player guides (BSS Tools and BSSMeta, December 2026). They are opinions, shown for comparison, and the search never uses them.

The same settings and seed always give the same answer, also after stopping and continuing.

## Reading your account from the game

`packaging/mac/game.swift` takes pictures of the Roblox window with macOS's own screenshot tool, reads the text with Apple's text recognition on this computer, points at icons and scrolls. Before that it asks macOS to put Roblox in full screen (the `AXFullScreen` setting of the window, no key or click), and afterwards back into its window. A stopped reading leaves the window as it is. It has no way to read or change the game's memory, files or network traffic. What it may press is fixed in that file: the egg button (inventory) and the gear button (system menu) at the top left, and R while the game shows "View Hive". It stops when the mouse is moved, Esc is pressed, or another window comes to the front.
`crates/server/src/reader.rs` turns the texts into settings, and `ui/src/game.tsx` shows them for checking. Positions on the screen are in `data/reader.json`.

Run once on the real game (Dec 25, 2026, in an 800 by 923 window, hive not claimed). That run showed what the first version got wrong, and the places, words and rules were corrected from its pictures. The corrected version was checked against those same pictures and against a drawn stand-in with the same layout (`packaging/mac/test/run.sh`), not in a second live run. The full screen step (1.3.2) was tested on a small window made for it, not on Roblox. The positions fit both that run and the ones Fuzzy Macro uses in full screen. The hive picture has not been tried on the real game. If something is not found, open **Everything the app read** to see why.

The game shows worn gear and amulets either in the top bar or in rows of four right of the hotbar, so the reader points at both places. The menus never name the tool, the bag or the sprinkler. The bag is worked out from "Base Capacity" minus the capacity of all worn gear and is marked for checking. Tool and sprinkler have to be chosen by hand.

On Windows, `crates/server/src/game` follows the same rules: `mod.rs` decides what is looked at and pressed, `win.rs` does it. It maximizes the Roblox window instead of using full screen, takes pictures of the screen, and reads them with the text recognition built into Windows. The game may or may not follow the display scale of Windows, so the reader works that out from the height of the honey counter. It is tested on a drawn game in a real window on Windows (`tests/live/reader.mjs`), not on the real game. A few lonely numbers, such as a single "5%", can stay unread; the page names them. Numbers whose readings disagree are shown but not ticked.

## Where the code is

| Part | Folder |
|---|---|
| Game data | `data/` |
| Simulator, Monte Carlo, optimizer, planner | `crates/engine` |
| Reading the account from the game | `packaging/mac/game.swift`, `crates/server/src/game`, `crates/server/src/reader.rs` |
| Local server and the command line | `crates/server` |
| Reading a hive from a picture | `crates/scan`, `data/scan`, training in `tools/scan` |
| App pages and charts | `ui/src` |
| Your own hives, results and settings | `userdata/` |

The server listens on 127.0.0.1 only. It never contacts Roblox or any other site.
