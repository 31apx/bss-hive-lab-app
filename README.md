# BSS Hive Lab

A free hive simulator and optimizer for Bee Swarm Simulator, for Mac and Windows. Enter your bees, gear, buffs and field. The app simulates your hive, tries thousands of others of your color, and shows step by step what to change.

**Every honey number is simulated, not measured in the game.** Test a cheap change before you spend rare items.

## Download

Get the newest version under [Releases](../../releases/latest).

| File | For |
|---|---|
| `BSS-Hive-Lab-<version>-Mac.dmg` | macOS 12 or newer, Apple and Intel |
| `BSS-Hive-Lab-<version>-Windows.zip` | 64-bit Windows 10 and 11 |

The downloads have no paid certificate, so both systems ask before the first start. The read-me inside explains what to click.

## What it does

- **Hive Builder**: build your hive, or fill it in from a screenshot.
- **Simulation Lab**: honey per hour, a replay, and what each token and combo brings. By hand or with a macro.
- **Hive Optimizer**: searches for a better hive within your budget, and says for every combo why it is in or out.
- **Progression Planner**: the exact steps from your hive to the new one.
- **Comparison Lab** and **Research**: test hives in the same conditions, and match the model to your real honey.

Everything runs on your computer. The app has no account, no ads and no tracking. It uses the internet only when you press Update, to get a newer version from this page. It can read your account from the game's screen, only when you ask. Roblox does not allow every kind of automation, so using that is your own decision.

## Build it yourself

Needs [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 20.19 or newer.

```bash
cd ui && npm ci && npm run build && cd ..
cargo run --release -p hive-lab -- serve --open
```

The app opens at http://127.0.0.1:4747. On a Mac you can double-click `install.command`, then `Hive Lab.command`.

Run the tests with `cargo test --release`. The optimizer tests take a few minutes.

## Known limits

- Blue hives are modelled best. Red and white hives rest on more guesses.
- With a field boost that comes and goes, a 1-hour test can be up to about 7% off. Use 4 hours or more to compare close hives.
- Mutations and beequips cannot be read from a screenshot.
- The full list is in [What is not verified](docs/UNVERIFIED.md).

## Read more

- [How the simulator works](docs/HOW_IT_WORKS.md)
- [Mechanics database with sources](docs/MECHANICS.md)
- [Changing the data or making your own version](docs/UPDATING.md)

## License and credits

The code is under the [MIT license](LICENSE). Walking patterns come from Fuzzy Macro ([BSD 3-Clause](packaging/fuzzy-macro-LICENSE.txt)). Facts about the game come from the community pages listed in [MECHANICS.md](docs/MECHANICS.md#sources). The game, its names and its art belong to their owners and are not covered by the license.

This is a fan-made tool. It is not made or approved by Onett or Roblox.
