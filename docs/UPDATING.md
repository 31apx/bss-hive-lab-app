# Changing the data or making your own version

Bees, combos, gear, fields and rules are data, not code. They are the JSON files in `data/`.

## Change a number

In the app: **Encyclopedia → Mechanics**. The app keeps your change on your computer and marks it as yours.

For everyone: edit `data/mechanics.json`. Each entry has a value, a lowest and highest value, a confidence and its sources. Use the confidence `assumption` for anything without a source and give it an honest range, because every test then varies it. Add new entries at the end: saved matches keep their values by position.

Then run `python3 tools/build_docs.py`, which rewrites `MECHANICS.md` and `UNVERIFIED.md`, and `cargo test --release`.

## Add a combo or a bee

- **Combo:** add it to `data/combos.json` in the same form. Its effects are small operations such as `{"k":"trigger","on":"baby_love","do":"buzz_bomb","p":1}`. `crates/engine/src/compile.rs` turns them into numbers and `crates/engine/src/sim.rs` plays them. An effect it does not know stays "Not simulated".
- **Bee:** add it to `data/bees.json`. The picture scanner must be trained again (`tools/scan/README.md`). Until then the build of the downloads stops.

## When the game moves its menus

`data/reader.json` says where the buff icons and menu buttons are, in points from the top left of the game. `packaging/mac/game.swift` and `crates/server/src/game/mod.rs` (Windows) accept only positions inside the row of menu buttons. Then run `packaging/mac/test/run.sh`, which tests on a drawn game. `.github/workflows/reader.yml` does the same on Windows.

## Make your own downloads

`packaging/build_mac.sh` first, then `packaging/build_windows.sh`. Both run on a Mac.

The Update button accepts only files signed with the key of this project, and that key is not public. For your own version, run `cargo run --release -p hive-lab -- update-key` and put the public half into `KEY` in `crates/server/src/update.rs`. Keep the secret half safe and out of the code. Give your version its own name too.
