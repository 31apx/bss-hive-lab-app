# The picture scanner

Reads a hive from a screenshot: the bee in each slot, whether it is gifted, and its level. It runs on the user's computer. No picture leaves it.

| Step | What happens | Where |
|---|---|---|
| 1. Find | A small network marks the middle of every slot at five sizes. Linked middles give the exact placement of the hive, also at an angle | `grid.bin`, `crates/scan/src/lib.rs` |
| 2. Read | Each of the 50 places is cut out straight and read five times by a second network. The answers are averaged | `slots.bin` |
| 3. Check | Levels in one hive are usually close, so clear ones help with blurred ones. Unsure answers get a question mark in the app | `view` in `lib.rs`, `ui/src/scan.tsx` |

The app contains only the two trained networks (1.2 MB) and the list of bee names. There are no game pictures in it.

## How it was trained

Only on hives drawn by `render.py`, never on real screenshots. Each drawn hive gets random bees, levels, gifted linings, combo outlines, beequips, light, camera angle, blur and compression. Real screenshots are used only to measure how well it reads.

`work/` holds the material. It is on this computer only: it is not in git and not in the downloads, because it contains parts of the game's look and other players' pictures.

| Folder | Content |
|---|---|
| `faces/` | One picture per bee face, named by bee id |
| `clutter/`, `backgrounds/`, `fonts/` | Things drawn around, on and behind hives |
| `real/` | Labeled real hives, `answers.json` holds the answers |
| `slots.pt`, `grid.pt` | Training state, to continue from |

## After a game update with a new bee

1. Add the bee in `data/bees.json`, and put its face in `work/faces/<id>.png` (transparent around the face).
2. A new bee changes the number of answers: raise 46, 47 and 48 (bees, empty slot, no slot) by one in `make.py`, `train.py`, `crates/scan/src/lib.rs` and `net.rs`. Then delete `work/slots.pt`, because the old one no longer fits.
3. Train and export. Needs Python with `torch opencv-python numpy pillow scipy`:

```bash
python make.py slots 72 60 1
python train.py slots 20
python export.py
```

   `python make.py grid 36 80 5000` and `python train.py grid 5` do the same for the first network. That is only needed if the shape of hives changes.
4. Measure it: `cargo build --release -p bss-scan --examples`, then `python score.py -v`. Add a real picture of the new bee to `work/real/`.

`packaging/stage.py` stops the build if the bee list and the scanner do not match.

## Measured accuracy

Version 1.1.0, 11 real hive pictures, 536 slots, `python score.py -v`:

| | Right |
|---|---|
| Bee | 529 of 532 |
| Gifted | 428 of 435 |
| Level | 535 of 536 |

11 slots had a mistake, and the app put a question mark on 10 of them. It also put one on 49 of the 525 slots that were right. Slots that nobody can read by eye are not counted, so the totals differ.

| Same pictures, made worse | Bee | Gifted | Level |
|---|---|---|---|
| 60% size | 529 of 532 | 426 of 435 | 510 of 536 |
| Strong JPEG compression | 527 of 532 | 425 of 435 | 531 of 536 |
| Like a photo of a screen, 7 hives | 341 of 342 | 252 of 258 | 331 of 346 |

How far to trust this:

- 11 pictures is a small test. Three of them guided changes to the drawn hives, so they are not independent.
- The other eight were labeled by eye while the scanner's own reading was visible.
- The photo row is simulated. No real phone photo was tested.

## Known limits

- Mutations and beequips are not read.
- Gifted is the weakest answer. The gold rim is hard to see under a combo outline or on a bright yellow floor.
- Blurred or covered slots are mostly guesses and get a question mark.
