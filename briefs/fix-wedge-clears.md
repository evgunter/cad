# wedge-clears (PR 8359): the fix pass

Two reviewers read the frozen head `82b76ba8de` independently. Both: APPROVE-WITH-FIXES, the routing and the strip held against everything they built (no crossing or in-band body read `Embedded` on the head; no body the base certifies refuses). What follows is the adjudicated union of their findings. Their probe branches are `origin/embed/wedge-clears-review-1a7fe8` (P1 below: probe rows in `crates/topo/src/tongue_rows/rows.rs` and `crates/topo/tests/contact9_side_codes.rs`, mutant definitions in `probes/wedge-clears-review/`) and `origin/embed/wedge-clears-review-fa4ba3` (P2 below: probe rows in `tongue_rows/rows.rs`; its mutants are runtime switches in `clearance.rs` and `injective.rs`, NOT for merge). Take rows from them by cherry-picking hunks or re-typing; merge neither branch.

`docs/prompts/implementer-discipline.md` binds as before. Commit and push after each lettered item. Do not rewrite history. When done, send a report (at most 80 lines: per letter, what changed, the row names, the mutant results, and a NEW frozen head sha) with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then hold: both reviewers re-read the delta.

## First

**A. Merge `origin/main`.** The head conflicts with main in `.config/nextest.toml`, so hosted CI has not run on it (the only check is `merge ref: failure`). Merge main, resolve (both sides' slow-set entries stay; derive deletions from main), grep the whole tree for conflict markers, push, and confirm a hosted run STARTED on the merge commit by its jobs.

## MAJOR (both taken)

**B. The strip lands with no body that must refuse where it is live** (both reviewers, demonstrated). Every never-`Embedded` body in the PR is curved (`strip_rect` answers `None`) or refuses at a pair that holds the shared edge. Mutant "the grown rectangle is the edge's box alone" turns a true crossing between two PLANE faces `Embedded` while every body row stays green; "the routed pair certified unasked" does too. Land, as ordinary rows:
- from P1: `probe_a_face_through_its_neighbour_past_their_edge_is_never_embedded` (a face through its neighbour along the line of their edge, past its end) and `probe_a_far_corner_back_within_the_band_is_never_embedded` (refused from 0.5ε to 9ε, `Embedded` from 11ε to 50ε: keep BOTH sides in one row, so it is red when the arm degrades in either direction);
- from P2: `probe_dip_never_embedded` (two plane faces sharing an edge, one dipping through the other half a metre past the edge's end).
Rename them out of `probe_`. Each at both scalars and the poses the probe ran. Both mutants BUILT and red on these rows by name, the tree diffed clean after.

**C. The per-PR fast gate has no row red under "a routed pair certified unasked"** (one reviewer MAJOR, the other MINOR; demonstrated: with that mutant the whole fast set of topo and sweep is green, 7650 passed). The seam-cylinder and carvetail rows were the guard on main and are now slow rows, which a later edit to `clearance.rs` or `injective.rs` does not select. Put a guard back in the fast set: a row under 0.25 s alone in the gate profile that is red under that mutant. If no body-level setting of B's rows is that cheap (P1 gives the crossing's cheapest setting as 2 600 splits at `t = 0.5, y0 = 0.2, xt = 2.5`; time it), write it one level down: the routed pair of crossing cells from such a body, asked through `Bound::pair`, is not `Certified`. Say in the PR body which row it is and its time.

## MINOR (all taken unless marked)

**D. The carvetail row's arms are tied to nothing** (both). `Departure | SecondOrder` passes at any ε. Tie each arm to the ε it is measured at (`SecondOrder` at 1e-6; `Departure` at 1e-9 and 1e-12).

**E. The sliver row swallows what does not build** (both). `catch_unwind` takes any panic and `Err(_) => return None` any boolean error; the floor is 7 where 25ε builds 9, and 1 below 1e-10 where f64 builds 7 and 9. Catch only the escalation the doc names (anything else fails the row), set each floor to what builds at that depth, scalar and ε, and print which poses built. Fix the comment above the `catch_unwind` in `contact9_side_codes.rs` with it.

**F. Spec pins missing and not reported** (both): "a curl-back body standing clear `Embedded`" and "a curl-back body pinned at its refusal" have no row. Add them if the tongue fixture gives them cheaply (P1's and P2's height grids are most of the way there: `Embedded` nowhere with the far part at or under one band, from 1.1 band `Embedded` or refused by setting); otherwise say in the PR body that they are not built and why, and file the row. Also say in the body: `strip_rect` reads the edge's two ends, which is the edge's box only because the edge is a line (the spec asked for boxes); and that the first mutant is red on neither the carvetail fold nor the tipped base, as the spec expected, with your account of why (both reviewers confirm it).

**G. Two valid bodies are pinned at a refusal with nothing tracking it** (both).
- *The control tongue.* Its row asserts never `Embedded` and pins `Uncertified { Departure }` on B,G and B,F; the PR body says "filed separately" and no file under `work/` mentions the tongue. File it now, on EMBEDCORNER's slate (`work/embedcorner/`, P1, cost M), with this trace, taken today by another lane on your head (test profile, f64): the refusal on A,G is the walk's depth floor; G is never presented beside its corners. Of 171 `first_order` reads of the pair, 86 have A presented and G `Err(Local)`, 70 have G `Err(Structural)` (stuck at S1), 6 have both `Local`, 9 present both (all off the corners). Of 91 `Local` exits, all in `present_plane`: 64 at the corner cone's `positive((1−x)·l, SELF_INTERSECTION_SPAN)`, 35 at the three-line corner's sliver-triangle branch, 24 where the cell holds vertices other than the corner's. G is a plane needle: its far vertex stands 5 bands over the line S1–Ga, so its corners open about 5e-8 rad and 1e-8 rad. Neither the routing, the strip nor the distance asks is the cause. The row's doc then says the body is valid, that the refusal is a known wrong one, and names that row.
- *The flat cone, turned.* It `Holds` as built and refuses `Budget { Pairs 65536 }` turned, at both scalars: a verdict that depends on the pose, on a valid body. The residue lives only inside the row this PR closes. File it as its own row (EMBED, P1, cost H: a valid body refused by budget in some poses, cause not traced) and have the test's doc name it. In that row and in the closing row, do not give a causal account that was not traced: say what was read and what was not.

**H. Sentences the routing made false** (both). Reword each to what the head does; the smallest change that is true:
- `docs/ERROR-DESIGN.md`, E7's self-intersection paragraph: "(2) is the interval distance test" and "A non-touching pair at distance 0 is a violation, with a witness". Between two faces that share an edge a distance now only clears, and a pair of their cells that distance has not cleared is read by the local certificate (the owner's ruling on PR 7994). Change only what that ruling made untrue; quote the old and new sentences in your report, since this is ratified text re-worded for an approved change and I read it before merge.
- `clearance.rs`: the walk's doc ("A cell pair is decided by distance only where it does not touch"), `Sweep::run`'s ("about an indeterminate pair that does not touch…"), and the `unreachable!("a touching pair meets or is near")`.
- `crates/editor-core/src/clearance.rs`, `self_intersection`'s doc.
- `strip`'s doc: its first sentence ("neither of whose pieces holds it") is not the routing's condition (the two locals share no feature, so one piece may hold the edge); "levered at the edge's run" (the near set is `Near::of` on the grown locals: the least over every shared edge the grown ball takes in). Name where "every separator signs ψ over the whole presented rectangle" is established.
- `Near`'s doc says "those neither cell's ball is clear of"; `as_near` builds one of features the balls ARE clear of. Say what a `Near` is now, in one place.
- The clear tongue's doc ("at a sine of `5e-5`" is one of three settings).

**I. The routed fallback has no argument at the site** (one reviewer; by inspection it is sound on the paths read: `present_plane`, `first_order`, `sign_on`, `zero_of`, `second_order_edge`, `extent_of`). `certify_pair_in(&px, &py, sh.as_near(), ..)` hands the certificate a `Near` its two locals do not both hold, a state it never met on main, and it certifies there (34 of 73 routed pairs on the clear tongue, by the carrier arm). Write the argument at the call: why no arm takes a near feature the cell does not hold as a zero. The reviewer did not read `present_chart`, the curved presentations, `planes_through`, `graph_of`, `pencil` or `lens`: read those for such an arm and say what you found.

**J. `as_near` without the shared vertices survives every row** (both). Either a row goes red without them, or they are needed by nothing and come out. Decide by asking what breaks, and say which.

**K. PR body corrections** (I will make them from your report; send the facts): the class sweep's third item (a face against itself on an analytic carrier is discharged `by_kind` before the walk; only a free-form face's own pairs reach `Bound::pair`); the clear tongue at `xt = 1` (at `y0 = 1e-2` the head reads the pair `Embedded`); six slow-set entries, not four; a third receipt that rises (teapotlid 4486 → 4494); `shell::cavity_embedded` now answers `CavityUncertified` where it answered `CavityCrosses` for a cavity crossing between faces that share an edge; the base's red rows by NAME (the counts 30, 3, 11, 8, 7 cannot be checked); and what the fast gate lost and regained (C).

**L. A slow row of valid bodies got slower and the PR does not say** (one reviewer, measured side by side, each alone): `every_drum_of_the_ring_family_holds_in_every_pose` 31.3 s → 50.7 s with FEWER splits (21 572 → 21 093); `a_two_arc_lunes_hollow_holds_turned_six_ways` 49.6 → 55.5 s. Re-measure both in the gate profile, find where the time goes (the strip's grown-pair asks are the first suspect), and either cut it or report it in the cost table.

**M. Filings** (one reviewer): the flat-cone row was banded P1 where "a live wrong answer" is P0; it closes here, so set the band right as it closes. The crossing-without-a-witness row says the refusal is `Uncertified { Departure }`; it is also `SecondOrder` (carvetail at 1e-6) and `Budget { Pairs }` (9 of 54 crossings). The EMBEDCORNER acute-corner row's title claims "every cell down to the depth floor" from one traced pose.

## Style (taken unless marked)

- Two rows named `…reads_violated…` now assert a refusal: rename.
- The tipped base's `Violated` arm panics with "the base and the wall share the rim" whatever the witness names: say what it found.
- The routing at the call site: `routed` is set inside the expression that builds `near` and read thirty to forty lines on, and nothing there says the pair is asked twice (strip, then fallback). Make it legible at the call without the PR body. Keep the change small.
- `ball_over` (clearance) and `chart_ball` (injective) both make the ball of a chart rectangle, by different routes; `strip` reaches across the module for the new one. Use one; if they do not agree to the bit, say so and file it.
- `strip_rect` writes the plane's chart image of an edge end a fifth time (`present_plane` and three more sites have it). Use a shared reading if one of the five can serve; otherwise file the class.
- `Pose { map, mirrored }` has one value in the tree. With B's rows varying the pose the knob is used; drop what is still never varied.
- One row file compiled twice through `#[path]` under `#[allow(clippy::duplicate_mod)]` is the only use of that idiom in `crates/*/src`. Make the rows generic over the scalar like every other two-scalar row, unless that costs more than about thirty lines; then say why not.
- The Euler-op polyhedron builder in `tongue_rows/rows.rs` is self-declared as copied from a probe branch. File a row (the builder has no home; its copies live on probe branches).
- NOT taken: renaming `strip` (a fourth meaning of the word in the module; the reviewer was unsure it misleads, and the rename would touch every row and doc of the unit); the routing rule stated on `Embedding::Crosses` as well as on `embedded` (unsure; the variant's doc is where a reader of a verdict looks).
- Recorded, not this unit: the grown piece's ball reach levers `cusp` and the pencil's `wide` test on paths where tier 3 read no class; a design question now with the owner covers those sites.

## Mutants to report (each BUILT, red by row name, tree diffed clean)

The four of the PR body, plus from the reviews: the strip takes the grown pair's answer whatever it is; vertex-only pairs routed; `as_near` drops the edges; `as_near` drops the vertices (J); only the first piece grown; a routed pair the strip does not certify goes back to distance. For "routed pair certified unasked" and "the grown rectangle the edge's box alone", name the FAST-set row that is red (C) and the body rows (B).

## Then

Re-run on the new head what the PR body lists (the three ε, the tour walk, the timings of every row you added or edited, alone, gate profile; bars 0.25 s for an added or edited fast-set row and 1 s for any). No body main certifies may refuse. Report, then hold.
