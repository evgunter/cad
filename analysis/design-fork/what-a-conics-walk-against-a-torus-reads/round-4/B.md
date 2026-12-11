## For Ev

**The question.** The readers that certify where a circle or ellipse meets a torus, sphere, cylinder or cone: what should they read, now that nothing may charge or pad rounding?

**Where this now stands.** After four rounds the two designs agree on the answer. I withdraw the distance walk I recommended last round.

- **Torus:** the walk reads the torus's quartic, set up about the nearest point of the core circle (`TorusPose`, already in `geom_core::spline::compose`). A cell's bound comes from the amplitudes of the quartic's two simple forms (the squared-length form `A` and the height `z`), multiplied out by the product rule. Nothing is charged.
- **Sphere, cylinder, cone:** the walk reads the quadric's own degree-two form along the conic, bounded by its amplitudes.
- **The distance in metres** is how a clear margin and a root's slack are stated, through the positive cofactor. It is not the function walked.

**What decided it: main answers the winding carriers today.** I ran main's own circle × torus door on 66 carriers, at stand-offs and crossing depths of 1e-7 to 1e-5 m (band 1e-8, whole turn). "Winding" is a circle going round the tube: round a meridian, in its plane or turned 1e-3 out of it, and Villarceau circles. "Along" is a circle running along the tube.

| main today | R=1, r=0.25 | R=0.05, r=0.005 | R=100, r=0.001 |
|---|---|---|---|
| winding, no crossing (9 each) | 8 Miss, 1 refused | 9 Miss | 9 Miss |
| winding, crossing (3 each) | 3 certified | 3 certified | 2 certified, 1 escalated |
| along, no crossing (4 each) | 4 Miss | 4 Miss | 4 Miss |
| along, crossing (6 each) | 4 certified, 2 refused | 6 certified | 1 certified, 5 refused |

Main answers 57 of the 66, and every answer I checked by hand is true. The refused winding row at R=1 is in fact four crossings 2.5e-8 m deep. The other seven refusals are all shallow crossings along the tube, refused by the root-slack meter.

**The same 66 rows in a prototype of each candidate** (cells used; the walk's budget is 4096):

| | quartic, two-factor bound | distance, as I amended it last round |
|---|---|---|
| along, 30 rows | 1 to 27 | 7 to 59 |
| winding, R=0.05 and R=100, 24 rows | 19 to 161 | 59 to 2,047 |
| winding, R=1, at 1e-5 off | 127 | 1,403 to 1,445 |
| winding, R=1, at 1e-6 off | 183 to 257 | 4,095 three times; 32,763 once |
| winding, R=1, at 1e-7 off | 255 to 673 | 16,383 twice; over 400,000 once |

- The distance walk would refuse three carriers main answers today (two Miss, one certified with 2 roots), and sits one cell inside the budget on three more.
- The quartic stays inside the budget on all 66 and finds the same roots, including the four on the row main refuses.

**Why the distance cannot be read so as to credit winding.** Its second-order bound is `speed²/ℓ + bend`. My amendment took the speed in the direction the distance measures, which fixes carriers along the tube. A winding carrier moves at full speed in exactly that direction, so the cell width goes as `√(stand-off / r)`, and the walk runs out at about `r / stand-off = 250,000`. A higher-order bound on the distance has to bound the polynomial under its square root, and that polynomial is the quartic's factor.

**The cone shows the same thing** (prototype only; main was not run on it). An ellipse standing 1e-7 to 1e-5 m off a cone along one of its oblique sections takes 31 to 47,421 cells by the distance (4 of 18 rows over budget) and 3 to 21 by the cone's degree-two form. On a sphere or cylinder the distance depends on one squared length, so the two readings coincide.

**Who makes a winding carrier.** By reasoning, not by finding one in the repository: the end rim of a bent tube, tested against a second torus that differs from it by a coating or a clearance. A 1 µm coating on a tube of 0.25 m radius is the 1e-6 row above. No pinned test row holds one.

**What the agreed answer costs.**

- Two functions kept in step on the torus: the quartic for cells, and metres through the cofactor's lower bound over the cell.
- A ring torus only, which is what main's walk reads today.
- The two-factor bound's own rounding. I measured it at up to 14 units of rounding in any cell that could clear, against the admission floor's 16. That is a short chain's rounding, with nothing cancelled, and I accept it as within the principle.
- One rule comes with that: on a whole-turn cell the same figure reached 366, so the walk's first cells must be a quarter turn or narrower. The cut is finer; nothing is charged.

**What is left for you.**

1. **Keep the winding answers, or not.** I recommend keeping them; the alternative is a class of refusals main does not make today.
   - Keep: the answer above.
   - Give them up: the distance alone is simpler. It is one function in metres on any torus, and it refuses a winding carrier closer than about `r / 250,000`.
2. **The half-angle ladder.** The other report leans to removing it. I agree, and did not re-examine it this round.
3. **The wording.** PR 7523's sentence on what a walk reads would become "values and derivatives at a point, and the amplitudes of its simple forms round the turn".

## For the orchestrator

**What moved.** I withdraw the distance walk (my round-3 state A) and agree with the other report's state A, which is my own round-2 answer: the quartic about the nearest core point, two-factor remainder.

- What moved me is the one measurement asked for. Main answers the winding carriers today, and the distance with half-plane rates refuses some of them.
- A second measurement moved me further: the cone has the same hugging case, and only the form credits it. So "the quadrics take the distance with radial rate" from my round 3 is wrong for the cone.

**What did not move.**

- The half-plane-rate amendment is sound, and it answers the other report's stated reason for withdrawing the distance. Its over-budget rows are speed-in-space rows; with half-plane rates the 30 along rows take 7 to 59 cells. It does not reach winding.
- The quartic's own amplitude sum stays out, because its amplitudes cancel.
- The speeds bound stays out.

**Question 1: is my round-3 argument answered?** Yes.

- Its reason for accepting the two-factor bound's rounding is that conditioning is the test and each amplitude is a short chain with nothing cancelled. That is consistent with my round-3 figures: at most 14 u·size in any clearable cell, at most 33 u·size per rad⁴.
- The check it lists as owed against `SHORT_CHAIN_ULPS` comes out as follows. A raw whole-turn cell reached 366 u·size, which does not fit. A quarter-turn cell is about 1.4 u·size by the `w⁴` scaling. That scaling is derived, not separately measured.
- So "first cut finer" is a required rule of the unit, not an option.

**Question 2: the winding case.**

- **Is it a need?** Yes, because main answers it. The figures are in the first table of the Ev section: 26 of 27 no-crossing rows Miss, 8 of 9 crossing rows certified.
- **Which rung answers?** By reading `pose.rs::conic_torus` and `circle_torus.rs::torus_method`, not by instrumenting. These carriers are `CircleTorus::Other`. The ball cull cannot decide them, because the ball about the carrier's centre contains the tube. `unless_lies` hands them to `circle_walk`, which is the half-angle walk on the quartic's degree-two harmonics with its noise charged. So main answers them through the quartic.
- **Can a reading of the distance credit it?** Not at second order. The second table of the Ev section has the figures; the fourth over-budget row (over 400,000 cells) is one main also refuses.
- **Whose is it?** The quartic's. The two-factor prototype took 19 to 673 cells on all 36 winding rows.

**The final state.**

- **Torus doors (circle and ellipse).** One walk on `F` set up by `TorusPose`. The fourth-derivative bound is the two-factor `M4` from `a₁`, `a₂` and `a_z`, as in my round-2 report. The first cells are a quarter turn or narrower.
- **Clear margin.** Read in metres through a lower bound of `2r·Q` over the cell. The prototype used the middle value, so the cell bound is owed.
- **Signs and slack.** The sign at a cell's ends and a root's slack are read from the distance at the point.
- **What goes.** `ConicTorusHarmonics` as a walked object, `rounding_charge`, the `16·dropped` charge and the half-angle ladder.
- **What stays.** `ring_floor` and the F-to-metres ratios, as bounds computed per cell.
- **Quadric doors.** The form's degree-two harmonics with the amplitude sum, set up about a point of the carrier. `quadric_harmonics` is kept and its noise charges go.

**Refusals to report before landing.**

- On the 66 rows the agreed state refuses nothing main answers.
- That holds in the prototype only, which has no tangency reading and no root-slack meter. It therefore does not show that the nine rows main refuses would be certified.

**Measurements this round.**

- **Crate probe.** A test appended to `circle_torus.rs`'s test module in a detached worktree at `origin/main` b513b6bb3c. It called `circle_torus_roots` on three tori with 22 carriers each, band `(1e-9, 1e-8)`, arc `0..TAU`. It was built and run through `local-scripts/with-build-slot.sh` in the foreground and passed.
- **Torus prototype (Python).** The same 66 rows through the two-factor walk and the half-plane-rate distance walk. Counts are in the Ev section.
- **Cone prototype (Python).** Half-angles of 5, 30 and 70 degrees.

| cone rows | distance, cells | form, cells |
|---|---|---|
| coaxial circles, 18 rows | 7 | 3 to 15 |
| oblique sections 1e-7 to 1e-5 off, 18 rows | 31 to 47,421 | 3 to 21 |
| crossings, 3 rows | 17 to 421 | 13 to 21 |

Of the oblique rows by the distance, four are over budget and one is at 4,095.

**Not checked.**

- Which lane ran inside main for each row, and main's cell counts.
- Main on the ellipse × torus door, on the cone, and in the interval lane.
- The cone form's conditioning at needle and flat half-angles. A hugging ellipse cancels three products there; I expect about `u·size / sin 2α` in metres, and did not measure it.
- The far-centred conic, which is the existing debt the other report names.
- The spindle torus.
- Whether any body the modelling API builds today makes a winding carrier.
- The arc-held ellipse, and the crate's own `half_angle::subdivision` under the new bound.

**Housekeeping.**

- The worktree `~/.local/share/cad-work/designer-conic-r4-h3k9w2`, its `-target` build directory and a `-scratch` directory are removed, and the worktree entry is pruned.
- `/home/user/cad` has an empty `git status`.
- I made one stash entry in my worktree and popped it at once, to read main's unmodified test names. The repository's stash list is shared and is empty now.
- Nothing was committed or pushed. I read no `analysis/*` branch, and no `designer-*` directory other than the one named.
