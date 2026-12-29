# Review of PR 11582, head 89ed7a2ae against base e929596f3d

## Verdict: APPROVE-WITH-FIXES

I found no wrong body, and no loss against base on the poses I compared. Nothing below is MAJOR. The fixes are one false claim with a dropped row behind it, and the cost.

Opt level 1 throughout. ε is 1e-9 unless I say otherwise.

## Findings

### MINOR 1. A shared row can be dropped as "held already"
**DEMONSTRATED at unit level; no finished body reaches it. Sure of the mechanism, unsure it can be reached.**

- **Where:** `crates/topo/src/boolean/spline_known.rs:256` and `one_run` at `:555`.
- **Cause:** a run counts as held if its side of the SECOND wall's chart matches and its two END points meet. The first wall's side and the run between the ends are not compared. On a wall that closes in its chart, the two half rims share both ends and one side.
- **Pose:** two full-turn rational cylinders of radius 1, one net each, z in [0,1] and [1,2], two half-turn faces each, seams turned by π.
- **Measured on head:** two distinct rows over the face pairs, one gathered. The section with the gathered set gives `Err(Pinched, PairTangency::Boundary)`. With both rows it gives Ok, 2 components.
- **Outcome:** a refusal, not a wrong body.
- **Base:** by inspection, each face pair was handed only its own one row, so I count no loss.
- **Reach:** my attempts to finish a body with such walls failed on both trees (`LoopDiscontinuity` at the seam). Lofts split round sections into several walls, so none of my loft poses reached it.
- **Claims it breaks:** `Known`'s doc, "one reading of the walls takes them all" (`:112`), and the same sentence at `section_table.rs:411`.

### MINOR 2. Cost is well above the body's figure, and I found no row for it
**DEMONSTRATED. Sure of the size; single runs.**

One union each, with none of my other jobs running:

| pose | head | base |
|---|---|---|
| Two round lofts, radii 1, 1.3, 1 at z = −1, 0, 1, degree 2, second at (2.5, 0.04, 0.07) | builds in 145.6 s | refuses after 42.9 s |
| Two square barrels, second turned 0.3 rad and lifted 0.1 | builds in 51.9 s | 23.9 s (loaded box) |
| Cone loft (1.2 to 0.8) through a tapered rod (0.5 to 0.3) | builds in 43.6 s | refuses after 13.1 s |

- Uniting two cut halves of a drilled barrel took 377 s and 316 s, on a loaded box.
- The body says "up to 11.4 s for one operation". That may hold for its ten poses, but it is not typical.
- Release times are still unmeasured. The body promises a P1 row above about 5 s, and I found none.

### NOTE 3. The refusal table is incomplete
**DEMONSTRATED. Sure.** All are typed refusals:

- **A closed loop inside one wall of each solid:** `FallbackExtentUnsupported`, 6 of 6. Pose: round loft, radii 1, 1.3, 1, seams at π/4, against a flat lofted wall at x = 1.2. Base gives the same. Filed: `work/sectarms/a-section-loop-inside-a-spline-wall-is-not-cut.md`.
- **A closed loop plus an open arc on one wall pair:** `CurvedPairUnsupported { InteriorLoopGuard }`, 6 of 6. Base: `GermFrameUnsupported`. The loop is caught, not lost.
- **Results used again on a wall they already share:**
  - (barrel − rod) ∪ rod: `EdgeCarrierUnsupported`
  - (barrel − rod) − rod: `CurvedBooleanUnsupported`
  - (barrel − rod) with (barrel ∩ rod): `SectionLoopUndecided` for the unions, `ShellWitnessExhausted` for the other four ops
  - (barrel ∪ rod) with the barrel: `EdgeCarrierUnsupported` or `ShellWitnessExhausted`
  - (half barrel − rod) ∪ barrel refuses `EdgeCarrierUnsupported`; the other order builds, at 10.9333333
  - Base cannot make these operands. I did not trace whether each is filed.
- **Not this PR's:** a lofted block less a slab, united with a tall lofted rod, refuses `JoinedRestUnread { OutsideInventory }`. With a plain brick as partner, base and head give the same refusal.

### NOTE 4. Mutant "corners sort removed" stays green
**DEMONSTRATED on the 34 topo rows I ran; likely overall.**
`crates/geom-brep/src/pair_section/spline_pair.rs:258`. The rows sort (`:256`) and the stands sort (`:260`) each turn a row red. I did not finish the geom-brep rows, so one there may catch it.

### NOTE 5. No fast row holds "the read takes the gathered rows"
**DEMONSTRATED. Sure for the rows named.**
With `Held::read` handing in nothing (`section_table.rs:201`), those 34 topo rows stay green. Stacked lofts that build then refuse in my poses. One existing row does go red: `a_cut_loft_unites_again::a_cut_barrels_halves_hold_its_volume_and_unite_to_it`.

### NOTE 6. The new test file's header is untrue for two rows
**BY INSPECTION. Sure.**
`two_crossing_lofts_build.rs` says every shared volume is "a closed form or a one-dimensional integral of closed forms". The cubic rod row and the corner/thin-rod row sum a 300 × 300 midpoint grid.

### NOTE 7. The PR body is behind the head
**BY INSPECTION. Sure.**
"Still running on this head" lists loss against main, ten once-red sweep rows, mutants, clippy and release times as open. They need an answer before merge. I did not check the ten rows.

## Deviations from the body
- The dropped row (1), the cost (2) and the unlisted refusals (3) are not reported in it.
- The hand-fitted merge hunks it lists read as it describes them.

## Your ten questions

**1. Any wrong body? None found.**
- About 30 crossing pose pairs of my own built. They cover degrees 1 to 3, rational round walls, leaning, twisted, tapered, hollow and three-section lofts, through and blind, a 1e-2 rod, loops across a seam, a corner on a wall and U-shapes.
- About 20 of those had the full check: tiers 1 to 3, closed mesh, 24 points in or out, volume, sums and both orders. The rest had build and counts only.
- Volumes agree with my own integral to its error, about 1e-4 at worst. Two all-flat cases checked against exact polyhedra agree to about 1e-8: 0.41144302 and 0.23254814.
- Sums agree to about 7e-6 or better, inside the pads. Both orders give equal counts.
- Reuse builds right: a second rod through a drilled barrel or block; three results split by three planes each; two drilled halves holding one surface object reunite at 9.26336102 against 9.2633610.
- At 1e-6, four crossing poses had the full check in all six operations. The loft pairs that touch gave base's answers.
- At 1.37e-12, two crossing poses were complete, plus two stacked pairs.
- I did not re-run the author's ten poses as such. Two of the seven rows (square rod, clear rod) pass at 1e-9.

**2. A fact of the walls?** Yes. Walls with several faces, pieces far apart, U-shapes and shared surface objects all came out right. The exception is finding 1.

**3. A handed-in row still in the section?** I found no reader that silently takes it for nothing (by inspection). The guard sees a component reaching a side; the join refuses the whole pair by name. A stretch shared plus a crossing gave `Carry(Unminted(RowRegion))` in the two unions I ran on head, as the body says.

**4. Uncertified refuses its own pair only?** Right, by inspection. Ignoring `uncertified` turns two rows red. Where the guard is not asked, base did not ask either.

**5. Order?** None found beyond finding 1. By inspection no spline pair is read before `hold_landings` on the sweep path, and dropping its "read already" check turns a row red. I did not run dual or interval scalars.

**6. Record?** By inspection nothing is lost or counted twice. The door now also records decisions for pairs the guard would have parted, so an interval box may split more often. Not measured. Answering "clear" at the door turns `what_the_door_decides…` red.

**7. `pair_limbs`?** Equivalent by inspection: same limbs, order and widest value, with closure read once. The mutant run on it timed out, so I have no run behind this.

**8. Loss?** None.
- 1e-9: 22 touching, sharing or near poses, about 130 operations. Every answer base builds, head builds with the same counts. The only changes are refusals that now build.
- 1e-6: 61 operations on the sharing poses, identical.
- Time is about level on sharing pairs, and 3 to 4 times base's time-to-refusal on crossing ones.
- Loft against analytic: one brick pose, same answers. STEP: not run.

**9. Refusals listed?** The names I met match, except those in finding 3.

**10. Mutants**

| mutant | result |
|---|---|
| only the first face pair's rows kept | red |
| the first face pair's rows left out | red |
| landings not handed in | red |
| `uncertified` ignored | red |
| rows sort removed | red |
| stands sort removed | red |
| "read already" check dropped | red |
| door answers clear | red |
| `A`'s-edge preference dropped | red |
| handed-in rows not listed | red |
| corners sort removed | green (finding 4) |
| gathered rows not read | green in topo, red in one slow sweep row (finding 5) |

- Three rows at 1e-9 alone is acceptable for cost: they report standing down, and other rows ask every ε. The corner-of-a-wall case is then unpinned at the other two.

## Ratings
- **Idiom and structure: 4.** One table entry per wall pair and one read; the sharing key is looser than its doc.
- **Test quality: 4.** Volumes from outside the kernel, and 10 of 12 mutants red in the topo rows. The gaps are findings 4 and 5.
- **Honesty of docs and comments: 3.** Careful on the whole, but findings 1, 2, 6 and 7 are claims that do not hold or are out of date.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.
- **Q5, sure:** `spline_known.rs:112`, "takes them all" is not so for two runs with common ends.
- **Q4, sure:** `two_crossing_lofts_build.rs`, header on where volumes come from (finding 6).
- **Q1, likely:** `ops.rs:3320-3327` still gathers shared rows per face pair for an unheld pair, beside the table's gathering. Two routes to one fact.
- **Q3, likely:** `spline_pair.rs:258`, the corners sort has no row I could turn red.
- **Q2, likely:** the "what is it, why is it safe" prose on `hold_splines` and `hold_landings` is longer than the code and repeats across the two files.
- **Q7, likely:** `add_shared` nests three closures that mutate `found`, `known` and `refused`, with index-aligned `found` and `known.rows`. Hard to follow.
- **Q2, sure, trivial:** the doc of `every_op_builds` (`:101`) has a mis-wrapped line.

## Not covered
Interval and dual lanes by running; STEP; release times; clippy and gates; the full sweep and topo suites; the geom-brep rows (timed out on a loaded box); the ten once-red rows; blends or offsets of results; loft against curved analytic walls.

## Read and ran
- **Read:** the whole source diff, the tracker files, the PR body, the touched modules and their callers in `boolean/`, `ssi/certify.rs`, geom-brep README C3 to C5, the tolerance and conditioning clauses of DESIGN.md, and the style-lane page.
- **Ran:** my pose harness on both trees, a unit probe for finding 1, and the mutants above through one switch build.
- I did not read commit messages, and I came upon nothing of the other reviewer's.
- Nothing was pushed or posted. The tree is kept for the delta; it holds my uncommitted probes and mutant switches.
