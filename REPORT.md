# Review of PR 12256 at c0b00c0a0db

**Verdict: APPROVE-WITH-FIXES.** The rule is right. I found no flat-faced body that shells wrong, and no
narrow pair within one solid that lets a wrong body through. To fix or answer before the merge: MINOR 1 (a wrong
body that main refused, from a second solid) and MINOR 2 (a refusal that takes minutes). No MAJOR.

"Main" is `shell.rs` of 71771332ab5 under the head's tests. All times are dev builds at opt 0 on a shared, busy box.

## MAJOR

None.

## MINOR

**1. A body of two solids that main refused now shells silently wrong.** `shell.rs`, `wall_clearance` and
`cavity_embedded` (`across_air`). DEMONSTRATED, sure (`table_two_solids`, both binaries, 1e-9, wall 0.15).
- Solid A is a rod of radius 1 with a flat round void of radius 0.6, 0.1 high (sound). Solid B is the PR's own bad
  coin, radius 0.9 and 0.35 high. Main: `WallClearance`. Head: `Ok`, volume 6.8036, B's rim running through its rod.
- B beside a flat block with a narrow slot: the same, main refuses and head shells wrong.
- Alone, B shells wrong on main too, so the root is the P0 row's. But the PR holds itself to not uncovering such a
  crossing ("With those cleared, it would have shelled silently wrong"), and here it does.
- The PR's own argument reaches further than its key. Main refused the whole body, so asking every solid of a body
  that has any narrow pair loses nothing main built. I ran that as the mutant `allair`: both bodies refuse
  `CavityCrosses`, the sound pair still shells, and the PR's seven rows stay green.

**2. The new question can take minutes where main refused at once, and the PR states no cost.** `cavity_embedded`
to `clearance::embedded`. DEMONSTRATED at opt 0, sure; what a release build takes is not measured.
- Rod of radius 1, height 2; void of radius 0.7, 0.2 high, its axis 0.2 off the rod's; wall 0.2. The grown void
  crosses the rod's wall. **209 s**, then `CavityUncertified` (not `CavityCrosses`).
- Void r 0.71258, high 0.20361, off 0.18477, tilt 0.00056, wall 0.22267: **330 s**, then `CavityCrosses`. With tilt
  0, and with tilt 0.01, over 240 s (stopped). A stack taken in the run stands in
  `cavity_read` > `embedded` > `apart_about_loci`.
- Main refuses these in `wall_clearance`, before any cavity is built (by inspection). Every slow case I saw is a crossing with the
  void off the axis; the sound ones took 0.3 to 1.4 s.
- Sound bodies pay a factor, narrow slot against a wide one: plate with 1, 4 and 16 holes 0.31/0.16, 1.16/0.65 and
  6.9/3.9 s; grooved rod 2.0/0.21 s; grooved cone 5.0/0.8 s. A plate of 64 holes (138 faces) took 99 s under load
  with the narrow slot; its wide twin was not reached.
- Wanted: a measured release figure, and a tracker row (the P0 switch will meet the same case).

**3. The random row cannot go red for a wrong refusal.** `a_slots_air_is_no_wall.rs`,
`cut_blocks_shell_to_the_grids_volume`. DEMONSTRATED, sure.
- Main's `shell.rs` passes it: `13 served of 63 parts, refused {("WallClearance", false): 103,
  ("WallClearance", true): 73}`, `ok`. That is 73 refusals with room, the defect that the PR fixes. The head with
  the sign turned passes it as well.
- `has_room` of a refusal is computed and only printed. The doc comment says "one that is refused for its walls has
  a wall thinner than two, or has faces whose boxes face each other ..., which the sweep counts": nothing asserts it.
- `catch_unwind(|| part.body(tol)).ok()` drops every panic of the builder uncounted.

**4. Eleven of fourteen mutants live on the PR's rows.** DEMONSTRATED, sure (table under claim 7).
- "The whole of the box" is not pinned: any one corner left out, the *farthest* corner in place of the nearest, or
  `b`'s origin alone, all stay green. Nor is "asked both ways round".
- Two bodies that kill some of them are in `p12256_probes.rs`:
  - *An undercut slot* (one side upright from 30 to 5, the other leaning from 0.21 to 0.01 between 30 and 20, then a
    ledge into a pocket 8 wide; wall 2) shells right on the head, and refuses with either way round left out.
    Mirroring it kills the other way.
  - *A void with a leaning floor* (0.03 to -0.02 over a stepped foot, wall 0.25) refuses `WallClearance`, and
    `OffsetsCross` with the farthest corner.

**5. The answer still turns on how a plane's frame is stated, and calls air material.** `lies_outside`,
`PlanarFace::corners`. DEMONSTRATED, sure (`p12256_step.rs`).
- The PR's leaning slot (mouth 1, floor 0.1), written to STEP with each PLANE's reference direction turned 0.3,
  0.785 or 1.2 about its own normal, is the same solid. Unturned it shells at 3, 4 and 4.8 mm. Turned it refuses:
  "across 0.0005498608 m of material". At 2 mm every turn shells, so here the thinner wall is no safer guess.
  Mouth 0.5, floor 0.1 behaves alike; mouth 3, floor 2 shells at every turn.
- The turned box reaches below the floor, past the line where the two planes meet. Main refuses too, so this is no
  regression, but "however narrow the air" and the closed row promise more. The face's own extent along `a`'s normal
  would not depend on the frame. It deserves a row or a *Not yet*.

**6. The text says that every curved solid with a narrow slot is asked, and one whose sides lean past the drift is
not.** Module docs ("in any other"), `cavity_embedded`, `CavityGate`, the P0 row. DEMONSTRATED, sure
(`table_wedge_coin`).
- Rod of radius 1, void of radius 0.9 between ends leaning 0.06 to 0.1 apart (0.060 to 0.240 high, so under two
  walls of 0.15 everywhere): shells, volume 3.602 to 3.604, with r + t = 1.05 against 1 - t = 0.85. At a lean of 0.03 it
  refuses. By inspection main serves these too, since the pair never reaches the changed code.
- So the P0 row's "One coin says what is left" leaves this out. The condition is "a narrow pair *that
  `wall_clearance` reads*".

**7. Texts that the change made stale.** BY-INSPECTION, sure.
- `crates/geom-brep/README.md:1700`, *What refuses*: "two parallel planar walls closer than `2t`", with no word of
  air; and line 1708, "the last is asked only in the interval lanes".
- `crates/topo/src/boxes.rs:147`, the register of who reads boxes and which way is unsound: it says that the gate
  refuses "a pair whose planes stand closer than twice the offset", and does not list `lies_outside`, a new reader
  that a tighter box would make clear wrongly.
- `cavity_embedded`'s doc says "It asks where `CavityGate::at` says it does", and the next paragraph says otherwise.

## NOTE

1. **The ladder does not follow the rule of the type that it declares.** `wall_clearance`, `Answering::First`.
   `geom-core/src/ladder.rs` says that where several rungs can answer and the consumer reads which one did, "the site
   refuses at its first kept rung, which is the plain `?`, not a climb". Here rung 0 and rungs 1 and 2 can all
   answer. The result is harmless, since taking the later rung only asks more. But rung 0's escalation stays live on
   a record whose answer does not rest on it, so a box over a slot whose width straddles two walls would carry an
   open reading for nothing. BY-INSPECTION, likely; no box was run.
2. **For flat bodies this gate is not the last defence.** With the sign turned, 122 random shells were all right by
   the polygon oracle, and the thin leaning walls refused `OffsetsCross`. That is good for claim 1, and it is why
   the mutants live. DEMONSTRATED, sure for the cases run.
3. **A sheet thinner than the band could not be made by the boolean.** At 0.5 and 0.9 eps (and at 1 eps, at 1e-9) it
   comes out as a wide slot (10 faces) and shells, its volume off by the sheet, under 1e-6 m3; a sheet a little
   thicker does not build. So the reason for "coincident planes are material" has no witness, and the P1 flange row
   pays for it. unsure whether another door makes one.

## Claims

1. **No wrong body: held** for every pair that `lies_outside` clears.
   - *Leaning, bent and staggered slots* in all directions, one or no face open: 481 shells at 1e-9, 240 at 1e-6 and
     242 at 1.37e-12, none wrong by `flat_parts`' polygon oracle.
   - *Random cut blocks with a random plane opened* (slot sides and floors included, so depth zero on one side of a
     narrow pair): 304, 271 and 246, none wrong by the grid.
   - *The argument*: only the two planes are used, so an L or U shaped face or a box that says too much cannot clear
     wrongly. The overrun at concave edges matters only for a tilted pair, which `moved_walls_cross` reads.
   - Two solids are never paired. MINOR 1 is about the cavity question, and not about this clearing.
2. **Still refuses: held.** On the shells above no refusal went missing. 154 standing rows pass on the head
   (`verbs_shell`, `shell5_*`, `torax_axial`, `offd2_r1`, `an_opened_face_is_no_wall`, `shell8_r1`,
   `verbs_shell_r2`, `shell_smooth_joints`, `shell_rounded_box`; 1 ignored).
3. **Coincident planes: held, no wrong answer from this gate.** Slots and voids under 10 eps do not build at 1e-9
   (100 eps at 1e-6 is the first of my steps that does). From there they shell to rounding. A sheet of 100 eps
   refuses. For thinner ones see NOTE 3.
4. **Fell in part.** Nothing that main shells is lost: a solid gets into `across_air` only where main refused or
   escalated. Every sound ball, rod and cone I tried with a narrow groove or void shells, but for a groove in a ball
   or a torus, which the offset door refuses at a slot of any width. The key is too narrow (MINOR 1), and the text
   claims too much for a tilted pair (MINOR 6). A slot beside a drilled hole: 178 shells,
   the 165 that I could judge all right (in 13 of the first run the hole ran into the slot, which my reference then
   did not handle).
5. **Cost: not stated by the PR, and it can be minutes** (MINOR 2). A flat body does not pay it.
6. **Fell in part.** The volume and `has_room` are right: over 361 served and 281 refused, `has_room` agreed with the
   shell every time. A wrong volume and a wrong pass go red. A wrong refusal does not (MINOR 3).
7. **Mutants**, on the PR's seven sweep rows. `topo`'s own unit rows and the STEP row were not run against them.

   | mutant | PR's rows |
   |---|---|
   | main's `shell.rs` | dies, 6 of 7 rows |
   | sign turned | dies, 6 of 7 rows |
   | `across_air` empty | dies, one row (`a_round_wall_too_near...`) |
   | one way round only, either way | **lives** (2) |
   | a corner left out, each of four | **lives** (4) |
   | farthest corner for nearest; `b`'s origin alone | **lives** (2) |
   | coincident planes cleared | **lives** |
   | every solid asked; a wide slot marks its solid too | **lives** (2) |

8. **Held.** The PR's seven rows and the STEP row pass at 1e-9, 1e-6 and 1.37e-12. Combs of 10 and 40 slots (46 and
   166 faces) shell to the grid's volume, the larger in 25.5 s. 100 slots did not finish in the time I gave it.
   Read back from STEP: MINOR 5.
9. **Fell in part**: MINOR 6 and 7. The audit row matches the code. The P1 flange row is honest and well written.
   `work.py lint` passes.
10. **Structure.** Three rungs in one climb are compact, but the rung's *index* carries the meaning
    (`Answers(rung > 0)`), and the declared rule does not fit (NOTE 1). Two readings would say it: does the wall hold
    two offsets, and if not, is there air between. Handing "across air" out of a gate named for clearance is
    tolerable as a stopgap that goes with `CavityGate`. With MINOR 1's change it shrinks to a yes or no.

## Deviations from what the PR and its rows say

- *Reported*: the 0.35 coin; the flange foot.
- *Silent*: the cost; two solids; slots leaning past the drift; frames as stated; that wrong refusals are counted
  and not judged. The body says how many refusals had room in its longer run, but not that the row passes on main.

## Rubric

- Idiom and structure: **4**. Small, in the right place, reuses `climb` and factors `corners`; the index as meaning
  and the set handed out cost a point.
- Test quality: **3**. The fixed rows have closed forms and do pin the fix; the random row passes on the unfixed
  code, and the predicate's own shape is unpinned.
- Doc and comment honesty: **4**. Open about what is left; "in any other" and "however narrow" go too far, and two
  registers were not swept.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `shell.rs` round the gates. **The first three matter most.**

- **Q3, `a_slots_air_is_no_wall.rs:329`**: a tally printed where an assertion belongs (MINOR 3). `shell_flat_parts`
  also leaves `WallClearance` unjudged, so no random sweep in the tree judges this gate's refusals. sure
- **Q1, `sweep/src/test_support/cut_block.rs` beside `sweep/tests/flat_parts/mod.rs`**: a second oracle for shells of
  flat parts. `flat_parts` already draws blocks with slots and thin voids, leans them, opens faces, and reads the
  cavity with nothing of the kernel's but corners, planes and loops; now that slots shell, its sweep covers most of
  what the new random row does. The grid is simpler and gives volumes. Neither file mentions the other. likely
- **Q7, `shell.rs:5103`**: `match rung { 0 => .., 1 => .., _ => .. }` over `0..3`, then `rung > 0` as "air". The
  reader decodes a number that the code could have named. sure
- Q4, `boxes.rs` and `geom-brep/README.md`: registers kept by hand that a new reader of a box has to find for itself.
  Probably a class: I would look at every prose list of who reads what. likely
- Q2, `shell.rs:175`: "it does not yet ([`CavityGate`]), but of a curved solid with a slot ..., and there **a curved
  crossing shells silently wrong** in any other" took me three readings, for the most important warning on the page.
  sure
- Q5, `CavityGate::WaitsOnTheEngineRows`: the name and `CavityGate::at` say "not asked", and the arm now asks
  sometimes. The exception lives in the caller's match, and not in the type that owns the policy. likely
- Q7, `cavity_embedded`: the `retain` closure re-aims `scope` as a side effect while it filters. It works, since
  `cavity_read` aims it again. likely
- Q2, `shell.rs:143-147`: the paragraph was edited without re-wrapping, one line far longer than its neighbours. sure
- Q6: "`across_air` goes with `CavityGate`" is scheduled on the P0 row, which is good. sure

## Executed, not executed

- **Executed**: head, main and mutant builds of `topo` and `sweep` in one target tree; the head and main probe
  binaries differ (sha256 `d79398f1...` and `a8adf75d...`). The probes `crates/sweep/tests/p12256_probes.rs` and
  `crates/step-import/tests/p12256_step.rs`; the mutants, `review-12256/mutants.patch`, picked by `P12256_MUT`.
- **My own method slips**: main's side was built in the same tree by swapping `shell.rs`, and not in a second
  worktree. The volume probe for a hole beside a slot reported mismatches where the hole swallows an end of the slot:
  its reference kept a corner that the part no longer has. Computed again without it, the four on record agree to
  2e-6, and the probe on the branch still reports them.
- **Not executed**: `topo`'s unit rows, `shell_cavity_embedded` and the other shell suites, the demos, any
  `Interval`, `Probe` or `Sym` run, a release build, clippy and the gates. The round-void fuzz ran whole only at 1e-9
  (33 served, 20 refused, none wrong with a narrow void): at 1e-6 and 1.37e-12 it ran out of time, on the 1e-6 seed
  at a case of MINOR 2.
- CI ran no test on this head (its jobs are `skipped`).
- Isolation: I listed file names in my own session's subagent folder and opened none, and opened no other review.
- Start 18:41 UTC, end about 20:50 UTC, 2026-12-29.
- Tokens (input, output, cache write, cache read): missing.
