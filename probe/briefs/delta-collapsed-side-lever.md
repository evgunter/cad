# Delta read: a collapsed side reads its lever (PR 9698), after its fix pass

You reviewed PR 9698 (`boxfinish/collapsed-side-lever`) at the frozen head `891a4f3e68`. The fix pass is in. Read the delta to the frozen head **`e33037882cbef6be30c004effa529ac1ab08c9f9`**: hosted `gate ok` and closure are green on it. Read the PR's body and comments first. The fix list it answered is `probe/briefs/fix-collapsed-side-lever.md` on `boxfinish/briefs` @ `fefe9d340b`. It is the adjudicated union of both reviews; read it to see what was asked. `docs/prompts/reviewer-style-lane.md` still binds you.

## What the implementer reports

1. **Past a closed chart's cells.**
   - `Tiling` reads the window in the chart's cover. On a closed channel, each part is tiled by the cell it wraps onto, as `Trim::copies` handles a query's copies.
   - Each boundary piece is metered at the sups of the tiles its control box meets.
   - A box past the domain on an open channel meets no tile and reads `NoLever`.
   - Both seam rows are un-ignored and green. A new decagon-ring row lies a period past the seam.
2. **The surface door.** The PR's window row is folded into an `Interval` row read through a reading, with no `face_surface`. The scan row and the topo slow rows are green locally.
3. **A tile cap.** `TILE_READS = 64`, as a named exemption. A chart with no element answers `NoLever` in under 2 s.
4. **Folds.** A new `ChartSideUnread::Fold` exempts a zero-element tile off every collapsed side (the chart's own `collapsed_sides`). The bow-tie reads `Fold`. There are 0 `Fold` reads in the corpus.
5. **Quartering.**
   - Once a rung, on one array of rungs (`CHART_RUNGS`).
   - "Costly" means unread tiles, held-back tiles, and the tiles setting a piece's speed.
   - A quarter keeps its parent's bounds where its own are looser.
   - A coarse `Zero` is not final for a chart (`winding_refined`'s `zero_settles`).
   - Two piece-cap rows are re-cut (300 → 1100 pieces).
6. **Mutants.** 21, each red under a topo row. The table is in the body.
7. **Corpus.** Every former `NoLever` decides, with no sign change; 4 of 8 `Undecided` decide. Cost: former `NoLever` median 1 → 4 ms; still-exempt `Undecided` 1 → 36 ms. Three review rows moved to the slow set.
8. **Filed.** `work/boxfinish/a-curved-rational-charts-width-reads-far-under-its-truth.md` (P2): the global-ceiling class, `curved()` reading below 2.9e-3 against a true 0.934.

## Claims to falsify

1. The length bound is now sound wherever the window reaches: past a closed chart's cells, over a seam, a period away, and with boundary in tiles of very different speeds. Try your own seam and wrap fixtures, and the real tube face.
2. Metering a piece at the tiles its control box meets is sound: no boundary piece runs through a tile whose sup it does not take. Mind pieces whose control box is not inside the window's cover, and rational pieces.
3. `Fold` exempts every region where `S_u × S_v` changes sign, and nothing that is honest and decidable. Is "a zero-element tile off every collapsed side" the right test, or can a fold hide in tiles of positive element, or a collapsed side be misread as a fold?
4. The cap reads as an exemption by name, and no honest face in the corpus reaches it.
5. `zero_settles`: a coarse `Zero` that is not final for a chart changes no planar reading (the caller passes `true`), and a chart's `Zero` cannot loop without bound.
6. The mutant table holds: each named mutant is red under a topo row on this head. Run what you need to believe it.
7. Nothing the first review found is undone: the area floor, the sign, and no honest refusal across ε.

## How to work and the report

As in your first review: frozen head, your own target dir, executed evidence where you can. Push any rows to the same review branch you used, on this head. The report is a verdict on the ladder, findings by severity marked DEMONSTRATED or BY-INSPECTION, what you executed, and the rows you pushed. Send it to the orchestrator `session_013QoYWYDafoXFXBkoDoWM5w` with the claude-code-remote `send_message` tool. Name no model in it.
