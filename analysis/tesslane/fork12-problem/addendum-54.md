# Fork 12 — addendum 54: the tube sweep (2026-12-15)

The same for both of you. Data only, to read with addendum 53; if
your answer to 53 is already sent, say only what this changes. The
implementer's three reports are below, word for word; its figures.

In short (one rim, ring 1, the end inside the 45° division point,
δ 1e9; main meshes every cell with no round):

- Under the agreed rule (the fraction or K), a window of gaps folds.
  Its lower edge falls as the tube thins: about 0.038 of a step at
  tube 0.01, 0.0127 at 0.003, 0.0064 at 0.001. Its upper edge sits
  near 0.06 to 0.08 of a step at every tube. Inside it the thinnest
  tube refuses; the thicker ones take up to 23 rounds and up to 30
  times the triangles.
- Under a sixteenth, tube 0.01 only so far: every gap up to a
  sixteenth meshes with no round (the division point is dropped); at
  0.076 of a step, just past it, the point is laid and the same fold
  costs one round; from 0.10 to 0.25 of a step it meshes with no
  round.
- With the end past the division point, everything meshes with no
  round in every state.

One prediction to hold against it: B's answer to 49 put the refusing
tubes at this gap (1e-2 rad) under about 0.0055. Measured: 0.01
meshes clean; 0.003 folds and the cure converges in 7 rounds; 0.001
refuses.

Still out: the dense sweep round a sixteenth at tube 0.001 under all
three, tube 0.0003, the slanted cells, the count, and c-iii.

---

## Tube 0.01, the agreed rule against main (01:07Z)

Item 2, first tube, measured (the probe is at 4d40724f68; my last message gave the wrong hash). Tube 0.01, State 3 corrected against main, δ 1e9; gaps of 1e-3 to 6e-2 rad (fractions of the step: 1.27e-3 to 0.076), both sides.
- main: all 16 mesh (108 triangles), no round, nothing under 1e3.
- State 3, end INSIDE the division point:
  - 1e-3, 2e-3, 5e-3 and 1e-2 rad: mesh, no round, nothing under 1e3. So at tube 0.01 the 1e-2 cell is fine.
  - 3e-2 rad (0.038 step): meshes after 23 fold rounds, with 580 triangles against 108.
  - 4.9e-2 rad (0.0624 step, just under 1/16): meshes after 14 fold rounds, 536 triangles.
  - 6e-2 rad (0.076 step, PAST 1/16): meshes after 1 fold round, 144 triangles. The first-attempt fold is reversed: dot ≈ −3.8e12 × the bound.
- State 3, end PAST the division point: all mesh, no round, nothing under 1e3.

Inferred, pending item 1's State 2 runs: at tube 0.01 the fold window moves outward with the tube, from 0.0127 step (refusing) at tube 0.001 to 0.038–0.076 (fold rounds) at tube 0.01. The 6e-2 cell lies past 1/16, so State 2 would lay that division point too and should take the same fold round. Whether 1/16 is a cure or a moved window is what item 1 (tube 0.001, State 2 vs State 3, dense around 1/16) and this sweep under State 2 will show. Tubes 0.003 and 0.001 are next in this sweep.


## Tube 0.01 under a sixteenth (01:07Z)

Tube 0.01 under State 2 (1/16, K 1024, corrected clause), δ 1e9, gaps 1e-3 to 0.2 rad, both sides. Measured.
- End inside, up to 4.9e-2 rad (0.062 step): the division point is dropped. Meshes, 108 triangles, no round. So State 2 cures the 3e-2 and 4.9e-2 cells that cost State 3 23 and 14 fold rounds.
- 6e-2 rad (0.076 step, just PAST 1/16): laid. ONE fold round on 8v1, then it meshes (144 triangles). It is the same cell and the same fold as under State 3 (first-attempt dot ≈ −3.8e12 × the bound).
- 8e-2 rad (0.10 step) to 0.2 rad (0.25 step): laid. Meshes, no round, nothing under 1e3 (140 triangles).
- End past the division point: everything meshes with no round.
- main: everything meshes with no round (108 triangles).

So at tube 0.01, 1/16 moves the window rather than curing it: the fold persists just past the threshold (0.076 step, 1 round), and it ends somewhere before 0.10 step. Under State 3 the same body takes rounds from about 0.038 step to 0.076. Item 1 (tube 0.001, dense around 1/16, main / State 2 / State 3) will show whether State 2 refuses there or only takes rounds.


## Three tubes under the agreed rule (01:08Z)

Item 2, all three tubes, State 3 corrected against main. δ 1e9; end INSIDE the division point (past it: everything meshes with no round in every state). Gap in rad, then as a fraction of the step. Measured.
| gap (rad) | fraction | tube 0.01 | tube 0.003 | tube 0.001 |
|---|---|---|---|---|
| 1e-3 | 0.0013 | ok | ok | ok |
| 2e-3 | 0.0025 | ok | ok | ok |
| 5e-3 | 0.0064 | ok | ok | REFUSES (32 rounds) |
| 1e-2 | 0.0127 | ok | 7 rounds, 180 tris | REFUSES |
| 2e-2 | 0.025 | ok | 22 rounds, 3252 tris | REFUSES |
| 3e-2 | 0.038 | 23 rounds, 580 tris | REFUSES | REFUSES |
| 4.9e-2 | 0.0624 | 14 rounds, 536 tris | REFUSES | REFUSES |
| 6e-2 | 0.076 | 1 round, 144 tris | ok, 140 | ok, 140 |
- "ok" means it meshes with no round and nothing under 1e3 × the bound. Refusals are FoldedTriangle on 8v1 after 32 rounds.
- main meshes every cell on all three tubes (108 triangles, no round).
- State 2 (1/16), so far only tube 0.01 is run: the division point is dropped up to 0.0624 step (all ok), and 0.076 takes the same 1 round; 0.10–0.25 step is ok.

Read (measured): the window's lower edge falls as the tube thins (about 0.038 step at 0.01, 0.0127 at 0.003, 0.0064 at 0.001). Its upper edge sits near 0.06–0.08 step at every tube (0.076 still folds at tube 0.01; 0.076 is clean at 0.003 and 0.001). On these three tubes, 1/16 covers all of the window except a sliver just above it at tube 0.01, which costs 1 round and does not refuse.
Inferred, not run: the upper edge looks tied to the step and the clearance rather than to the tube. A thinner tube (0.0003) and the dense points around 1/16 at tube 0.001 under State 2 (item 1, running) will test that.
