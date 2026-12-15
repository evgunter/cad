# Delta review 2: PR 8359 `embed/wedge-clears`, the change of side, at `20c227cfeb` (code `5cb1723f28`, merge base `60b1bd3559`)

Probe branch: `embed/wedge-clears-review-1a7fe8-delta2` (`036576a4d5`), beside `…-1a7fe8` and `…-1a7fe8-delta`. It holds my probes in `tongue_rows/rows.rs` and `revolved_notch_bodies/rows.rs`, and `probes/wedge-clears-review-delta2/` (every mutant's patch and the run scripts).

## Verdict: APPROVE-WITH-FIXES

No MAJOR. I could not build a valid body that is told `Crosses`, by probe or by reading, and the tour reads the same on the merge base and the head, body by body. The fixes are one row of the mutant table that I cannot reproduce (and the test gap behind it), one argument whose reasoning is wrong, and sentences that say more than the code does.

## MINOR

1. **"One side only past the band" survives every row; the PR body says the control tongue is red** (claim 4; DEMONSTRATED three ways; test gap). I built it as: the negative side accepted when merely certified negative; the positive side likewise; and the lane's wording exactly (either side loose, at least one past the band). Each leaves all 34 rows of my set green at both scalars, the control tongue included (set: every tongue row, the notch, sliver, strip concession, mitre, thin-face middle, seam cylinder, tipped base, seven flap rows, carvetail, my probes). Nothing on the tree pins that each of the two sides is past the band. The build brief asked for a valid body that b convicts, built if none exists; none exists.
2. **The argument that c cannot convict a valid body is wrong in its reasoning** (claim 3; DEMONSTRATED; doc). "An edge stored ε off at a shallow angle crosses only the other face's carrier, outside its trim" is false: `d2_probe_a_shallow_wedge_with_its_edge_stored_under_eps_off` builds a wedge whose face `B` is stored 0.8ε under or over its edge (it passes tier 3 once its edges are described as intersections; 3ε escalates `SurfaceResidual`), and `B`'s carrier then crosses `A`'s along a line 8e-7 to 8e-3 m inside both trims, no deeper than 0.8ε. What keeps c off it is that the certificate certifies the pair in 1 or 2 splits before any side inside the band is read: all 102 built settings and the notch with its cone stored ±0.8ε off stay `Embedded` under c. So the conclusion stands unrefuted (I found no valid body c convicts) but it is not shown, and the body says it is.
3. **A sentence the PR body says it made true is false on the head** (claim 8; sure; doc): `crates/editor-core/src/clearance.rs:1352-1353`, "A crossing between two faces that share an edge is refused, not told." It is now told, by `ClearanceVerdict::Crosses(PassageWitness)` in the same file.
4. **Which carriers still refuse is understated in two of three places** (claims 7, 8; sure; doc and filing). `passes` returns `None` unless the crossed face is a plane or a cylinder (`injective.rs:17627`), though `implicit_of` gives a side for sphere, cone and torus too. So a crossing where neither face is a plane or a cylinder (cone through sphere, torus through cone) walks to the pair budget as before. The PR body ("Carriers with no side (spline, fit) do not fire") and the closed row `a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness` say only free-form is left; only the last paragraph of `a-crossing-between-free-form-faces-that-meet-has-no-side-to-read` says the truth, under a title that hides it. `shown_to_cross`'s own doc is right ("no closed-form side or chart placement").
5. **`a-planes-chart-image-of-a-point-is-written-at-five-sites` is stale and this PR adds a site** (sure; filing): `chart_placement` (`injective.rs:17742`) is a new copy; `d.dot(u_ref), d.dot(v_ref)` now greps at eight places in that file.

## NOTE

- **The three rows red on main since PR 8450 pass on the head** (barrel 197 s, octagon 71 s, support face 39 s), and pass equally with the routing and the change of side both switched off in the head's source (190, 71, 39 s). They do not refuse on the head. I did not run them on the merge base itself, so I cannot say what turned them; it is not the routing or the change of side.
- **Cost (claim 5).** The change of side is read only in `Bound::pair`'s certificate branch, on a pair of two faces whose reading is `Split`. Alone on my box, twice each: drum 69.8 and 70.4 s on the head against 65.3 and 63.6 s with the routing and the change of side both off (head source patched, not a build of the merge base): 1.09×. I did not separate the two halves, and the lane's 26.3 s is its box's. Mitre 0.90 s, seam cylinder 0.07 s, fast guard 0.04 s `f64` and 0.05 s `Interval`. "A body the certificate certifies pays nothing" is true per certified pair; a body that certifies after splits pays the nine stations at each split of a two-face pair.
- **What a refusal now costs.** A crossing the side does not show, or a dip no deeper than the band, walks to the 65,536-pair budget: the dip row 86 s, the control tongue 105 s here. Only one path is tried per cell and way round (the shortest of the opposite pairs among nine stations); a longer pair that would place is never read. That changes `Crosses` against a budget refusal, never truth.
- **Pairs the certificate answers `Refuse` or `Cusp` never read the change of side**, so a crossing at such a cell is refused without a witness. Sound, and unsaid.
- **Under "x's cell not placed in its face" the sliver row was killed for memory** (SIGKILL at 184 s, kernel OOM on a 16 GB box). A mutant's behaviour only; I note it because that row then gives no verdict on the mutant.
- **The consumers thin the witness**: `pncad` keeps `sides` only, `pncad-py` maps `Crosses` to no witness field at all, and editor-core's sentence prints the negative side as a negative number "on the other" side. Nothing downstream can re-check a passage from what it is handed except in topo and editor-core.
- **Path and hull parameters are plain `f64`**, not rounded outward. I read this as sound: any polyline inside the placed cell is a path in the face, the sides are intervals at the stations, and the hull is enclosed by `rect_enclosure` before it is placed.

## Claim 1: my delta report and fix pass 2, one table

| item | now |
|---|---|
| my MINOR 1, A5: skips by predicate | fixed, run: `Unbuilt` names four failures, any other panics, each census pinned per scalar and ε; the 12 rows pass at 1e-6, 1e-9 and 1e-12 |
| my MINOR 2, A4: the notch's loose alternative | overtaken: the row now asserts `Embedded` for the body in every pose, which is stronger; passes at both scalars |
| my MINOR 3, C1: the builder's second copy | fixed: one home, `polyhedron_by_euler_ops.rs`; the row lists what is left |
| my NOTE (a), A2: the edge's two ends | not fixed, filed (P3 row); the reason holds, nothing in this round touches it |
| my NOTE (b), A1: a crossing through a face's inside | fixed, run: `a_face_through_its_neighbours_inside_is_told_it_crosses` in the fast set, 0.04 / 0.05 s; under y2 (either cell holding no boundary certifies unasked) it is red at both scalars, with nine other rows |
| A3: no crossing closes inside both faces | not fixed, filed (`no-row-has-a-crossing-close-inside-both-faces-of-a-routed-pair`); the reason holds |
| my NOTE: the ε ≥ 1e-7 skips' reason | fixed with A5 |
| my NOTE, B1: the control tongue's row traced the wrong pair | fixed: retitled to what was read |
| my NOTE, B4: the notch's timing comment | fixed (1.3 s and 2.1 s) |
| my style 1 (two builders), 2 (`poses()` cause), 4 (two spellings of a skip) | fixed by C1 and A5 |
| my style 3, B2: the routed arm's fourteen lines | fixed: five lines, the invariant only |
| B3: "(the strip is not needed here)" | fixed: gone from the doc and the body |
| my style 5, B5: the `#[path]` double compile | fixed: the reason is written at `tongue_rows/at_f64.rs` |
| my style 6, C2: bands | fixed: both P4 (MINOR 5 on the first row's count) |
| my style 7: `departs_in`, `steps_depart` | overtaken: gone with the notch's alternative |
| C3: the routed pairs' cost | filed: `a-routed-pairs-cell-is-presented-against-its-shared-edges-afresh-at-every-pair`, P4 |
| not taken: "never embedded" rows accept any `Refused(_)` | the reason holds; the crossing rows now pin `Crosses` by name |

## Claims 2 to 9

2. **Held.** (a) No valid body told `Crosses`: the tongue at 0.9 and 5 bands (`Budget { Pairs }`, `Embedded`), the 102 shallow wedges with the edge stored off, the notch with its cone stored off in four poses, the clear tongue, far-corner guard, sliver and notch rows at three ε. By reading: a conviction needs a point of `y`'s carrier, inside `y`'s trim (strictly, for a trimmed window), on a path inside `x`'s face, with both ends past the band; that is an interior-to-interior meeting deeper than the band. One thing it leans on, unsaid: `Region::Whole` answers `Inside` for any cell, one holding the face's boundary included (`RegionMemo::ask`, `clearance.rs:4082`). As I read it that is sound only because the crossed face is always a trimmed plane or cylinder, whose placement is strict. (b) Constants: `K = 10` and the site `SELF_INTERSECTION_DEPARTURE` decide which crossings are told (verdict, by the clause); nine stations and the L1-shortest pair decide `Crosses` against a refusal, not truth; `where_it_meets`' three stops (`injective.rs:17716-17718`: value within the band, span under it, parameters that no longer halve) only widen the hull, so cost and refusal; `about_u` picks the cylinder's lift and a wrong lift is placed outside, so refusal. (c) Three witnesses checked by hand and true: the through tongue (`B` over `A`, sides +0.021739 / −0.0078125, crossing at (3.2552, 0, 0), inside both trims), the dip at t = 5e-5 (+7.8e-7 / −3.9e-8, at (2, 0, 0) in the dip), the mitre (recomputed from the fixture: +0.0271 / −0.0756, the body's figures).
3. **Not held as argued** (MINOR 2).
4. a: 16 red. **b: none red** (MINOR 1). c: the dip no deeper than the band, both scalars, only. d: the same, only. e: 18 red. Mine: "x's cell not placed" is red on the clear tongue, control tongue and far-corner guard at both scalars, the thin face's middle and one flap row; "the meeting hull not placed in y" is red on the dip no deeper than the band and the control tongue, both scalars. So each placement is pinned by a valid body; the band on the sides is not.
5. NOTE above.
6. **Held.** The tour walked whole at 1e-9, at release, on the merge base and on the head: the same verdict on all 84 bodies (80 `Embedded`; the three benches `Crosses` on both; `teapot/teapotvessel` refused `Uncertified { Departure }` at its faces 17, 18 on both), receipts differing on three bodies by 2 to 4 splits, summed walk 75.4 s on the merge base and 72.2 s on the head. The lane's walk was at 1e-12, where the teapot's union does not join and the stop is four other bodies (86); at the default ε it joins, and that refused body is main's too. The PR 9056 row (`the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`) passes. The three rows: NOTE above.
7. **Held**, with the NOTE on the consumers. A typed stuck would fit as `Outcome::Refuse(EngineRefusal::…)`; nothing in the outcome's shape blocks it. `SideChange` in topo and "passage" / `PassageWitness` above it are one concept under two names; the stated reason (the boolean trace owns `Passage`) explains topo's name, not why editor-core did not take it.
8. E7, `Embedding::Crosses`, `shown_to_cross` and the carvetail's geometry (wall 0 is y = 0, wall 1's y changes sign at t = ½, crossing along z = ½ for 0.03 ≤ x ≤ 2) are true as read. False or stale: MINORs 3, 4, 5. The carvetail row is still named "refused at its seam" while below 1e-7 it is `Budget { Pairs }` on the walls.
9. On a clean worktree of the head with `GATE_BASE=60b1bd3559`: `scripts/run-gates.sh` rc 0; `payload-rung-sweep.py --check` rc 0; `work.py lint` 0 problems; rustfmt clean; `check-slow-set-names.py` rc 0 (17 of 17 checked in topo and sweep); geom-core's `certified_endpoint_census` 5 of 5. No leftover switch in `clearance.rs` or `injective.rs`. Not run: clippy, the doc gate, `check-fast-set-times.py`, the fast set whole.

## Style

Exercised: Q1 (greps for the chart image, the Rodrigues copies, `band.escalate()` outside the funnel, leftover switches), Q2, Q3 (mutants), Q4, Q6. Read in full: `shown_to_cross`, `passes`, `where_it_meets`, `chart_placement`, `implicit_of`, the call in `Bound::pair`, `SideChange` and `Crossing`, the tongue rows, the five work rows. Not read: the viewer's and pncad-py's tests, the flap rows' bodies.

1. `crates/topo/src/injective.rs:17716-17718`: three raw comparisons against `band.escalate()` decide what the hull keeps, beside a function whose sides go through `decide`. They only widen the hull, but a reader has to prove that alone; nothing at the site says it. `likely`.
2. `crates/topo/src/injective.rs:17627`: the plane-or-cylinder test sits after `implicit_of` has already answered for five carriers, so the function reads a side it then discards for three of them. The restriction is `chart_placement`'s, stated a function away. `sure`.
3. `crates/topo/src/injective.rs:17742`: one more copy of the plane's chart image, written in the PR that re-bands the row counting such copies. `sure`.
4. `crates/topo/src/clearance.rs:6934` and `crates/editor-core/src/clearance.rs` (`PassageWitness`): one witness, two names, and the doc of `Embedding::Crosses` uses both in one sentence ("a change of side (a passage)"). `likely`.
5. `crates/sweep/tests/self_intersection_proves_injectivity.rs:590`, `the_carvetail_fold_is_refused_at_its_seam_and_never_holds`: the name states a place the row's own arms deny below 1e-7. `sure`.
6. `crates/topo/src/tongue_rows/rows.rs` (`the_pair_read`): failures are named by substring of a panic message (`"SurfaceResidual"`, `"dihedral_wedge"`); a reworded message turns a named skip into a red row, which is the safe direction, and the comment does not say so. `unsure`.

## Rubric

Idiom and structure 4. Test quality 3 (both placements and the meeting set are pinned by valid bodies and by name; the band on the sides is pinned by nothing, and the table says it is). Doc honesty 3 (the clause, E7 and the witness are true; one claimed-fixed sentence is false, one argument is wrong, the carriers left out are understated).

## Executed and read

Executed: everything under claims 2(a), 2(c), 4, 5, 6, 9 and the table's two "run" rows; ten mutants built and run on 34 rows (a, b three ways, c, d, e, two of mine, y2). Read only: claims 2(b), 7, 8, B- and C-letters, the consumers. A walk of the tour with the routing and the change of side switched off I stopped at 48 bodies (I mistook the teapot's own 20-minute boolean for a hang); the merge-base walk replaced it.

Wall clock about 4 h 50 min for this round, most of it builds and the two tour walks. Tokens: not reported to me.
