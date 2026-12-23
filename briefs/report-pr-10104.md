# Review: PR 10104, a run that folds back is known by its edges

Head reviewed: `002fc531f97`, against main at `05d1cfe405c`. Rows: `scalar/review-folded-run` (one commit on the frozen head).

## Verdict: NOT-MERGEABLE-AS-IS

The change refuses valid Booleans that main builds correctly. Claims 1 and 2 are both false, through the public ops, on simple bodies. No wrong body was found: every difference from main is a new refusal.

## Findings

**1. MAJOR, DEMONSTRATED (red rows; base against head), `sure`. Runs that a record used to order are now refused `JoinDesync`, where main builds.**
`folds_back` (`crates/topo/src/boolean/join.rs`) misses runs that do go back along their chord. They take the area path, read Zero, and `ring_winding_order` refuses them with "a ring run reads no area and does not fold back on itself".

Smallest scene: the slab `[−1,3]×[−1,5]×[−0.5,1]` less a prism whose edge lies in its top over x ∈ [0.5, 1.5] (a zero-area ring of the top), against two lumps that touch along the same line over x ∈ [0, 0.5].
- Main builds all six ops at the closed-form volume, tier 3 and 3′, at rest and turned.
- The head refuses at the first union that meets it (`lumps ∪ slab`).
- The same result at ε `1e-6` and `1e-12`.

Three kinds of run are missed. All three came out of public ops:

- **a. The operand's own two slit edges are both on the run.** Step 3 cancels only `twins`, chords that one join minted. A slit's two coincident edges belong to the operand, so they stay. This is the scene above, row `two_lumps_touching_up_to_a_slits_end_build_in_every_op`.
- **b. One place on two point keys.** Lumps that stop inside the slit divide each of its two edges there, and the two new vertices hold different point keys. The PR body lists this as a choice that does not occur. Row `two_lumps_touching_from_inside_a_slit_past_its_end_build_in_every_op`: green on main, red on head.
- **c. Two collinear edges out and one chord back.** Fuzz seed 5086 reaches it (run 1.5 → 1.0 → 0). Main refuses that op too (`LineWedges`), so I have no body that main builds and the head refuses for this kind. On a planted ring with a tie, the head refuses the run; main's rule (Zero, then the tie) orders it.

How often: a fuzz of slabs with slits against lumps touching along one line, 1722 ops compared.

| main | head | ops |
| --- | --- | --- |
| builds, tier 3′ | the new `JoinDesync` | 26 |
| `LineWedges` | the new `JoinDesync` | 4 |
| `CarryRefused` | the new `JoinDesync` | 2 |
| the same answer on both | | 1690 |

Two trials on the head, for whoever fixes it:
- Cancelling *any* two straight edges run opposite ways between the same two point keys turns row (a) green and gives main's answer on the 6 seeds of that kind that I compared. Row (b) stays red.
- Sending every Zero to `folded_order` turns both rows green. That is main's rule again, and this unit exists to remove it.

So (b) needs its own answer. The brief's "same place is decided from keys" does not cover it.

**2. MINOR, DEMONSTRATED (mutants stay green), `sure`. Parts of the change are unpinned.** Each mutant below left `boolean::join::` (63 unit rows) green:

| mutant | what it shows |
| --- | --- |
| A Zero that does not fold back answers `FoldsBack` | the new refusal has no row |
| `folds_back` never true on a wall; or true on any wall surface | the wall lane has no row |
| twins cancelled whichever way they run; or without `from != to` | the direction test has no row |
| any ends accepted for the edge left over | the ends test has no row |
| the `chord == (to, from)` arm dropped | see finding 4 |
| the slit asked before the tie | the order of the records has no row |

The direction, ends, dropped-arm and slit-first mutants also stayed green on three real-body tests that hold folded runs. The direction and slit-first ones stayed green on the two `a_flush_partner_over_two_lumps…` tests as well.

**3. MINOR, BY-INSPECTION, `sure`. Three texts say what finding 1 disproves.**
- `loop_winding.rs`, module doc: a run that goes back along its chord "is never asked of here", so a Zero "is a region too thin to read and not one with no inside".
- `ring_winding_order`'s doc says the same.
- The refusal tells the author that the run "does not fold back on itself". In the scenes above it does.

**4. NOTE, BY-INSPECTION, `likely`. Two pieces of code cannot run.**
- `RoleLane::FoldedWall` in `resolve` and in `curve_order`: both callers run `wall_ordered` straight after `choose_roles`, which turns it into `Decided` or an error.
- `chord == (to, from)`: the cancelled pairs run there and back, so the one edge left must run from the chord's end to its start.

**5. NOTE, BY-INSPECTION, `unsure`. The wall argument is stated too strongly.** "The plane holds both ends of a ruling, so it … cuts the wall in rulings alone" is exact geometry. The ends are on the plane within ε, and a short ruling with a slightly tilted plane is cut in a long ellipse. The arc should then lie within ε of the ruling, except perhaps where the plane is nearly tangent. I built no such body.

## Claims

1. **No run a record ordered is refused: FALSIFIED** (1a, 1b).
2. **Same for more than one edge: FALSIFIED** as a claim about runs (1c). No built body lost for that kind.
3. **A folded run encloses nothing: held** where tested. All 164 folded runs that the fuzz logged on the head read Zero area. By reading, a twin pair is cancelled only if its current ends still match, so a split twin falls through to a refusal and hides nothing.
4. **Opposite from alike: held** by reading, since `from != to` separates them. Unpinned (finding 2).
5. **The chord is straight: held by reading for planes and a chord with no spec**; for walls see finding 5. No wall run was folded in anything I ran.
6. **No definite run changes: held.** 0 of 3662 definite runs folded back.
7. **The tie answers right for a folded run: held.** No built volume differs from main's. Flipping the tie reddens the planted row and two real-body tests.
8. **Order of refusals: held by reading** for recognised runs. For the missed runs it changed: `PinchRaysInAFace` and `SlitFaceGlued` can no longer be reached, and the author is told of a desync.
9. **`FoldedWall` cannot reach `resolve`: held.** Both arms are dead and do not say so.
10. **Suites outside `topo` and `sweep`: NOT SETTLED.** The PR body still lists them as not run, so there was nothing to sample. The author's run on the fixed head settles it.
11. **The rows can go red: held in part.** Steps 1, 2 and 3, the tie, the arc chord, the pinch refusal and the slit's arc each redden a row. The rest are in finding 2.
12. **Docs say what the code does: FALSIFIED in part** (finding 3). The names that went are gone from `crates/`. They remain in tracker rows: `slit-face-glued-has-no-witness` and `pinch-rays-in-a-face…` still give the old names in their bodies, with a dated note below. The HONE row's title still quotes the old refusal's words.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The first two matter most.

- **`join.rs`, `folds_back`: one function holds two rules for "same place".** (Q1, Q7) `sure`. The last step says two straight edges between the same two points are one segment. Step 3, a few lines above, does not use that rule and asks a list of minted chords. Finding 1a is the gap between them.
- **The body's "do not occur" is a statement about suites, used as a reason.** (Q6) `sure`. Coincident points on different keys are disclosed as a choice, with no tracker row and nothing that goes red if one occurs. One did, on simple bodies. The other two disclosed choices (a Zero that does not fold back, a curved edge left over) rest on the same count.
- **`join.rs`: the walk from `h1` to `h2` is written again.** (Q1) `sure`. `folds_back` and `folded_order` each do `loop_cycle(h1)`, find `h2`, and carry the same two desync texts. `chart_island_winding` and `IslandReading::closed_by` in `chord_join.rs` do the same. Probably a class; I would look at every `position(|&he| he == h2)`.
- **`ring_run_ccw` and `tie_winding` keep names that no longer say what they return.** (Q5) `likely`. The first returns a `RunTurn`. "About twenty citations" is a reason to sweep, not to keep.
- **`SliverLane` and `FoldedWall` carry one fact twice.** (Q7) `likely`. A folded wall is the only `Unread` caller, so the variant and the flag always move together.
- **`Twins` beside `along`.** (Q1) `unsure`. `SolidJoin` now keeps two lists of which edges lie on one place. Neither covers a chord that copies an operand's edge when both are on the run: `join` mints one chord there, so there is no twin.
- **`loop_winding.rs`, module doc: the new sentences sit inside a list of callers** and split it, with one line left unwrapped. (Q8) `sure`.
- **`JoinDesync` for a valid input.** (Q5) `likely`. The kernel's own error class now answers ordinary bodies. The HONE row already asks about this for short rulings, and this change adds a second way in.

## What I executed

- Built `topo` (lib tests and the `all` binary) for both trees, opt-level 0, debuginfo off. The head's build held a local, env-gated probe: it logs each run's fold answer beside its area, and turns on 19 mutants and the two trial fixes. With the switches off it changes no answer. It is not on the rows branch.
- The two new rows: green on base, red on head at the default ε. An earlier one-scene form of row (a) ran at `1e-6` and `1e-12` as well: green on base, red on head.
- Two random families on the head: lumps along one line against flush slabs (about 4200 ops, 41 folded runs, none missed; not compared with base), and slit slabs against touching lumps (1722 ops compared with base).
- Main's volumes for the slab scenes checked against closed forms.
- 19 mutants on `boolean::join::`; nine of them also on three real-body tests, and five on two more.

Not executed:
- The author's `topo` and `sweep` count, fmt, clippy and gates on the head. On my rows I ran only `cargo fmt --check`.
- Any crate that depends on `topo`, and the parity rows (claim 10).
- `a_box_at_the_rings_tip_builds_in_every_op` under the mutants: it met my time cap.
- A wall, quadric or carried folded run, and the interval scalar.

One gap in the rows branch: it was not itself compiled. The same row file ran in both trees with its `mod` line at another place in `all.rs`.

## Deviations

- **Different point keys not recognised** (disclosed): worse than the brief intends, since it loses bodies. Fix it in this unit.
- **Zero that does not fold back is refused** (disclosed, and the brief asks for it): right in principle, wrong while `folds_back` misses runs that do fold back.
- **Curved edge left over takes the area path** (disclosed, and the brief asks for it): fine. It owes a tracker row.
- **Names kept** (disclosed): see Style.
- **The brief itself:** its three steps are not enough. They leave out the operand's own coincident edges, and "same place from keys" misses one place on two keys. The measurement behind it (170 of 170) holds for the suites and does not reach these bodies.
