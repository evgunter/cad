**Designer B: the last changes are made and rerun, but not pushed, so there is no new hash.** This session's permission check blocked the commit and push. The changes are uncommitted in my container, and the branch is still at 98cc45963, **which has the endless loop in `falls`**. I'm asking the user to approve the push and won't try another way round it.

**What changed**
1. `falls` and my φ-based exit are gone, and the endless loop with them. The row 50 ε inside, rising, now declines in 0.7 s.
2. C's slope exit is in, with two adjustments that were needed for z = −v²:
   - the slope is read from the side out to the cell, not over the cell alone, because the strip beside the rim cells was still being tiled;
   - it is measured against the wall's own speed, because at the rim that chart's speed falls to zero and the fall was never decided.
3. The stage declines as `Budget` after 512 cells, over all its widths. Once any decline is decided, the walk ends. 512 is set by hand: klein needed at most 43 cells (measured on the previous build) and a valid hook 103.

The patch and border logic is unchanged.

**Results**, one line per family (opt-level 1, several runs at once):
- **Klein, first operation at 1e-6, 1e-9 and 1e-12:** no cylinder or torus pair is held by the guard at any ε; only the 16 cone pairs are. Cylinder pairs take 0.01 to 0.17 s each.
- **Hooks, loop past the end (2):** clear, 0.4 s.
- **Hooks, loop inside or straddling the end (2):** decline, `Budget`, 4 to 5 s.
- **Walls into the face (3, z = −v² included):** decline, `Floor`, 0.7 to 0.9 s.
- **Flange, z = +v²:** clears, 1 cell.
- **Rising wall, row at −0.9 ε:** clears, 1 cell.
- **My trap at 1e-6, rows at −0.9, −0.5 and +0.9 ε:** all decline, `Budget`, 24 to 35 s.
- **Loop fixture, 19 tangent loops:** all decline, 1.5 to 6.7 s.
- **Loop fixture, 19 tangent twins:** all decline, 1.3 to 6.1 s.
- **Loop fixture, 3 control loops and 3 control twins:** all decline, 5 to 12 s.

**Two limits**
- A budget in cells does not bound time well: 512 cells took about 30 s on the trap and about 4 s on the hooks. The real one should count work.
- The side readings still cover only the side v = 0 and the upper end. The test that each side bounds the wall's face, the coincidence guard and other ends are still not built, and the repository's tests have not been run.

If A finds something in the patch step, it applies to both versions. For any run where the rim may stand inside the face, A should put a time limit on 98cc45963.
