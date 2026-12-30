# The cavity gate at f64: what it refuses, what it catches, what it costs

Main c1501b05d47, ε 1e-9, `topo::clearance::embedded` at 65,536 pairs and depth 40, asked of every shell at `f64` through a local
switch (`CAVITY_GATE=off|log|on`). Libraries at opt 1 and test binaries at opt 0, as CI builds them, three tests at once, unless
said otherwise. "With the fix" is with PR 12383's scope. Nothing in `clearance.rs` or under it was changed.

## In short

- **With the fix the switch refuses two shapes of valid body**: 20 asks of 4,005 in `sweep`'s shell rows, none of 74 in
  `step-import`'s. Without it, 64 asks over all suites. The tour, the viewer and the Python suite: none of 1,487.
- **It catches all 17 bodies that shell silently wrong on main**, 15 of them in words that say what to do.
- **I would build the switch so that a crossing that is found refuses, and an answer that is not reached builds as today**, with
  16,384 pairs at `f64` in place of 65,536. That refuses none of the valid bodies seen, catches 15 of the 17, and needs no other PR
  than 12383. Whether a shell may pass unproven at `f64` is a choice of policy, though it is what main does now for every body.

## 1. Valid bodies refused

| Shape | Asks | Refusal | Faces | s each |
|---|---:|---|---|---|
| a round wall whose seam was laid again | 44, **0 with the fix** | an unreadable face | gone from the cavity | |
| a drafted cup with a rounded floor (drafts -5 and 15; 0.06, 2, 60) | 12 | `Uncertified`, departure, depth 40 | corner ball, drafted flat, one vertex shared, tangent there | 1 to 2 |
| a rim's round that the wall all but uses up | 8 | `Budget`, pairs | torus, the flat it runs into | 21 to 34 |

The 44 are of the first run (all suites); the fix's run is `sweep` and `step-import` alone.

**The cup is an ordinary part**: a tray with drafted sides and a filleted floor. PRs 10175, 12061 (15af22d12c7) and 10475 (137098921cd)
were each tried on it: twelve refusals on each. 12121, 12119, 12081, 12006, 12167 and 12159 conflict with main and were not tried;
by their text none is this pose. Row: `a-drafted-cups-corner-ball-is-not-parted-from-the-drafted-wall-it-touches-at-one-vertex`.

**The rim, in a user's terms**: a turned part whose flat floor runs into an upright wall by a fillet, shelled by a wall a hair thinner
than the fillet's radius, so that the cavity keeps a round of almost no radius. Probed on a floor of radius 1.4:

| Round left on the cavity | Upright wall | Wall leaning 70° |
|---|---|---|
| 0.005 and 0.003 (1/280, 1/470 of the floor) | passes, 5.4 to 7.4 s | passes, 0.01 s |
| 0.002 (1/700) | passes, 0.004 s | passes, 0.01 s |
| 0.001 and 0.0005 (1/1,400, 1/2,800) | refuses, 21 to 23 s | passes, 0.01 s |

On a floor of 28 mm radius that is a fillet between 0 and about 20 to 40 µm larger than the wall. A fillet equal to the wall is
another case. So: a dimension set to 2.02 mm beside a wall of 2. Rare, but not out of reach. No open PR; row
`a-micron-fillet-along-a-bosss-foot-spends-the-pair-budget-against-the-flat-face`.

**The dense spline wall** is not a refusal: it passes, in 25 to 34 s. PR 12156 takes it from about 30 to 25 s, so it does not cure it. The
wall is reached only at twice the default work allowance (`an_evaluation_reports_the_factor_it_needed`, and two Python asks).

## 2. Bodies known to be wrong

| Body, wall | Main | Gate |
|---|---|---|
| ball void under an opened top, 3.1 and 4 mm | shells wrong | `CavityCrosses` |
| cone under an opened top, 2.95 and 4 mm | shells wrong | `CavityCrosses` |
| turned outline of arcs, sealed, 0.12; and opened at its floor (FiioS) | shells wrong | `CavityCrosses` |
| FloF, opened at its top, 0.12 | shells wrong | `CavityCrosses` |
| coin r 0.9 in a rod, upright, leaning 0.06 and 0.1 | shells wrong | `CavityCrosses` |
| vessel with a coaxial void of 0.95 | shells wrong | `CavityCrosses` |
| blind hole in a rod, its floor through the far wall | shells wrong | `CavityCrosses` |
| `clear`, `z8_1`, the leaning hole (8.3 and 6.3 mm) | shells wrong | `CavityCrosses` |
| **two off-axis coins** (r 0.7 off 0.2; r 0.713 off 0.185) | shells wrong | refused, but as `Budget`: no advice that helps |
| ring opened at its top (2), dumbbell, blind hole down a ball, `h12`, `z22_2` | refuse already | refuse |

Each has a sound twin by a thinner wall or a smaller void, and each twin run shells with the gate on. None was run for `h12`, `z22_2` and `z8_1`.
The two off-axis coins are the only ones not found as a crossing.

**Where 12256 and 12299 stand to it.** 12256 (landed): its rule, that a slot's air is no wall, stays needed. Its `CavityGate::asked`
is not needed once the gate asks everywhere. 12299: catches the two blind holes sooner (0.02 s a loop) and at every offset door, and
reads only faces that share an edge. The gate reads the rest. Each is worth having with the other.

## 3. Time

Added to a shell that passes: median 0.027 s, nine in ten under 0.11, one in a hundred over 2.5. All suites together: 888 s in passes and 255 s in
the refusals (first run). The question is 55 to 85% of a shell's time by carriers.

| Carriers (first run, passes) | Shells | Added s | Median | Worst |
|---|---:|---:|---:|---:|
| spline and planes | 22 | 369 | 26.5 | 33.7 |
| cylinders and planes | 2,774 | 277 | 0.043 | 8.7 |
| with a torus | 175 | 78 | 0.116 | 8.5 |
| cones, planes, tori | 383 | 52 | 0.099 | 3.4 |
| planes | 1,628 | 38 | 0.003 | 31.4 |

The rest is in `times.txt`. With the fix the drilled rods are asked in full: 0.05 s in the median, the worst 16.3 of 28.9 s (two crossed holes).

- **Many faces**: a plate of 1, 4, 16 and 36 holes, without and with: 0.02 and 0.03, 0.06 and 0.12, 0.37 and 0.77, 1.1 and 2.8 s.
- **CI**: one row that is not on the slow list crosses 1 s, `a_frustum_much_wider_at_its_base_hollows`, 0.6 to 2.4 s.
- **What a user sees**: the tour's 80 shells add 3 s together, the worst 0.6; the viewer's 1,357 add 4 s.
- **Opt 0**, the known-wrong set alone: the off-axis coins take 179 and 198 s to refuse (24 and 32 at opt 1), the rest under 20.

**The work that an answer takes**, in splits. The 15 crossings: 13 in under 400, the ball void in 7,671 and 15,371. The 4,057 passes with the fix: 46 past 1,024 and 4 past 8,192,
none past 16,384; the first run's 5,579 and the 1,487 of the tour, the viewer and Python: none past it either. The answers never reached: 65,510 and more. So 16,384 pairs loses no pass and no crossing seen, and an answer that is not
reached costs a quarter. The margin over 15,371 is thin.

## 4. What I would build

1. **PR 12383 first.** It is needed whatever is decided.
2. **The switch, where only a crossing refuses** (above). `CavityUncertified` at `f64` passes, as every shell does now; `Interval` and `Sym`
   refuse it as before. The words of a crossing are right already. What it gives up: the two off-axis coins stay wrong and
   silent. To be loud, the shell can carry "the cavity was not proven clear" in its evidence.
3. **Otherwise wait on the cup's row.** No PR exists to name, so this has no date. The rim alone I would accept as a refusal, but not at
   20 s and in words that name a budget.
4. **Leaving carriers out by name** does not fit: the cup is balls and planes, which also holds the ball void under a mouth.

**A cheap decided first answer**, not built or tried: walk each edge of the cavity against each face it shares nothing with, and refuse on a
sign change inside that face. By my reading it convicts both off-axis coins at once. It proves nothing about a body it passes.

## Not run

- The asks at any ε but 1e-9. The whole suite with the fix: `editor-core`, the tour, the viewer and Python ran before it.
- The proposed switch itself: item 2 is read off the recorded answers, and no build at 16,384 pairs was made.
- Receipts on 12061 and 10475 (the refusals were counted), and the six PRs named above as not tried.
- Whole suites at opt 0, and shells of `demos/wild`, which makes none.
- Seven tests fail in these runs, off and log not compared for each: three spiric pads (red on main), two `shell_tolerance_chain` rows (the instrument's
  own read of ε), one step file that refuses to import (it has a row), and the viewer's `every_surface_names_the_row`, not looked into. The tour's `bearingplate` gap row fails with and without.

Tables: `asks.tsv.gz`, `refusals.tsv`, `times.txt` (first run); `with-the-live-faces.tsv` (the fix); `wrong-*`, `plate-*`.
