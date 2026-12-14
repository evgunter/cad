# Delta review 2: PR 8359 `embed/wedge-clears` @ 20c227cfeb (the change of side)

**Verdict: APPROVE-WITH-FIXES.** I could not make the head tell a valid body `Crosses`, by reading or by building; the reading is the clause as far as I can check it. One MAJOR, a test gap: the lane's mutant b does not go red where its table says. The rest is words, one API narrowing, and style.

Probe branch: `embed/wedge-clears-review-fa4ba3-delta2` (3dfb18fbea, on the frozen head; beside the two earlier ones). Mutants are runtime switches, `WC_MUT=<id>`; `WC_SHOW=1` prints each witness; one probe row, `probe_c_a_wall_twisted_under_eps`. Unset, the tree is the head.

## MAJOR

**M1. "One side only past the band" is red on no row I ran, in either orientation** (claim 4; DEMONSTRATED; test gap). Definition: in `passes`' `side`, a station whose signed distance has one decided sign but is not past the band is taken as a side, on the negative side only (b) or the positive side only (b2); the other side still needs the band. Both leave green: the control tongue at f64 and Interval (the row the lane's table names for this mutant), the dip no deeper than the band (f64), the face-through and dip grids, both fast guards and the clear tongue at both scalars, the sliver, the mitre, the seam cylinder, the tipped base, the carvetail and the six flap rows. The switch is live: c, which is b and b2 together, is red on the dip no deeper than the band. So "the two sides are distances decided past the band" is guarded only where BOTH are inside it. The build brief asked that b convict a valid body on a named row; I found no such row, and did not build one. Not run under b: the far-corner grid, the revolved-notch rows.

## MINOR

- **e1. A sentence the change of side made false** (claim 8; doc). `crates/editor-core/src/clearance.rs:1353`, `self_intersection`'s doc: "A crossing between two faces that share an edge is refused, not told." On the head it is told, with a `SideChange`. The PR body lists this doc among those made true.
- **e2. The PR body's mitre witness is not the head's** (claim 2c; claim only). The body says faces (3v1, 1v1), path (1.5708, 0.327) → (1.178, 0.327), sides +0.027 / −0.076. The head here (f64) reports faces (1v1, 3v1): path (4.31969, 0.90855) → (4.31969, 1.21140) on the wall, sides +0.0583773 / −0.0289135, at u ≈ 1.17810, v ≈ 0.90513 on the band. I checked that one by hand: the wall's points against the wall's cylinder mirrored through the roof plane (θ = 0.4, h = 2) stand +0.05837728 and −0.02891349 off it. The second witness I checked, the seam cylinder's: path u 4.93119 → 5.08639 at v = 0.25, sides +0.0481837 / −0.0555329; by hand ∓0.04818372 and ±0.05553292 against the flap's plane, zero at u = 5. Both true.
- **e3. pncad and pncad-py drop where it crosses** (claim 7; API). The clause: "The body is told that it crosses, and where." `pncad::ClearanceOutcome::Crosses { sides }` keeps the two distances and drops the faces, the path and `at`; `pncad-py/src/py/value.rs:1491` maps `Crosses` to five `None`s, beside `Holds`. Editor-core's `PassageWitness`, its golden lines and its sentence carry all of it; the viewer's sentence names no faces.
- **e4. "A body the certificate certifies pays nothing" is not what the call does** (claim 5; doc). `clearance.rs:2721–2724`: the reading is asked on every pair of two faces the certificate SPLITS, which a body that ends certified also has on the way down. What is true: a pair that certifies pays nothing. The measured cost is small: drum, side by side under one load, head 79.3 s, merge base 74.6 s (1.06×).
- **e5. The tipped base is 1.6× slower than the merge base, and the body's "[1.8]" is not what I read** (claim 5; claim only). Side by side: head 18.7 s, base 11.8 s; alone on the head 22.1 s (this box is about 3.4× the author's by the drum: 89.8 s alone against 26.3). The body's table has head 12.2 [1.8] against main 6.5.
- **e6. What the reading leaves to the budget is wider than "free-form"** (claims 5, 8; filing). `passes` returns `None` unless the CROSSED face is a plane or a cylinder (`chart_placement`), so a crossing through a cone, sphere or torus face is shown only the other way round (the tipped base is: the wall's cell through the plane), and between two such faces not at all. The new P2 row says so in its last sentence; its title and the PR body's "Not built" say free-form only. Also by where it reads: a pair that reads `Cusp` is turned into a split after the reading's `matches!(read, Outcome::Split { .. })`, so it is not asked; only the shortest of the opposite station pairs is tried.

## NOTE

- **Claim 3, mutant c: not broken.** The lane's reason (an edge stored ε off crosses only the other carrier outside its trim) is not right as geometry: a chord lying in one face's plane and off the other's crosses that plane inside BOTH stored trims on one side of where they meet. I built it: the control tongue with `Te` moved 1e-6 to 1e-4 along B's plane, or `S1` moved 1e-5 or 1e-4 in A's (nine settings, each off the other face's Newell plane by under ε; all build, tier 3 passes). On the head and under c alike, at both scalars: B,F and A,B `Embedded`, B,G and the whole body refused, never `Crosses`. So c convicts none of them. I think what protects is that a cell decided Inside (`CellRegion::Inside`: the patch meets no boundary) cannot sit in a sliver that thin beside the edge, not the lane's argument; unsure.
- The dip no deeper than the band reads no setting at ε 1e-6 (census `read: 0`, pinned): the c and d guard is empty at that ε.
- z2 (below) is red only because the dip grid's shallowest setting stops being shown; no valid-body row moves under it.
- The three rows red on main since PR 8450 pass on the head and on the merge base `60b1bd3559` alike (3 passed each): nothing to refuse.
- check-slow-set-names on a topo + sweep listing: every entry it could check passes (mesh's seven unchecked, not listed).

## Claim 1: my delta report and fix pass 2

| item | now |
|---|---|
| d1 / A1 fast guard for a crossing through a face's inside | **fixed, run**: `a_face_through_its_neighbours_inside_is_told_it_crosses` red under y2 at both scalars; 0.038 / 0.047 s alone as the gate selects it; built from the grid's own setting |
| d4 / A5 skips by name | **fixed, run**: only three named build failures and tier 3's scaffold are passed over, anything else panics; the censuses match their pins at 1e-6, 1e-9, 1e-12, both scalars |
| d2 / B1 control tongue row's title | **fixed**: re-titled to what was read |
| d3 / B2 call-site comment | **fixed**: cut to the invariant |
| d5 / A4 notch row's three refusals | **overtaken**: the row is main's rewrite now; `steps_depart` is gone |
| A2 the edge's two ends | **filed** (P3), not built |
| A3 a crossing closing inside both faces | **filed** (P3); overtaken in part: the change of side convicts one where the crossed face is a plane or cylinder |
| B3 "(the strip is not needed here)" | **fixed**: "on the strip or on their own cells" |
| B4 nextest timing comment | **fixed** (1.3 / 2.1 s) |
| B5 `#[path]` reason | **fixed**: a reason at the site (names per scalar, no bound list) |
| C1 one builder, the Rodrigues copies | **fixed in part**: `polyhedron_by_euler_ops` is the one home; three `turned` remain (`tongue_rows`, `revolved_notch_bodies`, `contact9_side_codes`), in the row |
| C2 bands | **fixed** (P4) |
| C3 routed pairs' cost | **filed** (P4) |
| style: any `Refused(_)` accepted | **overtaken**: the crossing rows now pin `Crosses(SideChange)` |

## The other claims

2. **(a) Held: no valid body told `Crosses`.** Each quantity is an enclosure read behind `is_certified`: the stations' signed distances, each piece's value in `where_it_meets`, the hull's box, its place in the other chart. Existence is the intermediate value theorem on a path in a cell decided Inside its own face; the kept hull holds every zero (a dropped piece is decided past the band); its box is placed whole and must be decided Inside, which is the face's interior, so off every shared edge and vertex. Only opposite signs of ONE function are compared, so a seam or a reversed face cannot flip a side. The cylinder's angle is taken within half a turn of the crossed cell's middle; a wrong sheet can only fail Inside. Run: every valid row in the mutant set, the PR 9056 row, the nine twisted tongues. **(b)** `SELF_INTERSECTION_DEPARTURE` at the band: the band itself, a verdict. Nine stations, shortest pair first (an L1 length in chart units), plane-or-cylinder, the halving's two stops ("spans no more than the band", "parameters no longer halve"): each can turn `Crosses` into a split and a budget refusal, none can make a `Crosses`. **(c)** e2.
3. NOTE above.
4. **Mutants** (rows: control tongue (f64; both scalars under b and b2), dip no deeper (f64), face-through ×2, dip ×2, both fast guards ×2, clear tongue ×2, concession row, sliver, mitre, seam cylinder, tipped base, carvetail, six flap rows):

| id | definition | red |
|---|---|---|
| a | both placements taken as inside | control tongue, clear tongue ×2, far-corner guard ×2, dip no deeper, sliver, two flap rows |
| b, b2 | one side on its sign alone, the other past the band | **none** (M1) |
| c | both sides on their sign alone | dip no deeper than the band |
| d | the meeting set is one point, placed linearly | dip no deeper than the band |
| e | the meeting set's place accepted unless decided Outside | control tongue, dip no deeper |
| z1 (mine) | the path's own cell not placed in its face | control tongue, clear tongue ×2, far-corner guard ×2, one flap row |
| z2 (mine) | the crossed face's CELL placed instead of the meeting set | dip grid ×2 (its shallowest setting refused) |
| y2, a1 (routing) | routed pair discharged unasked (either cell bare; always) | new fast guard, face-through, dip, ×2 (a1 also the far-corner guard) |

5. e4, e5, e6. No crossing between faces that share an edge is left to distance: every pair distance does not clear is routed, and a routed pair that splits is asked.
6. **Held on what ran.** PR 9056's row passes on the head. The tour is NOT spot-checked: its release build had not finished on this box after 35 minutes and I stopped it; the lane's 83 of 86 at 1e-12 stands unchecked by me.
7. Every arm is reachable (`Outcome::Crosses` is made at the call, `Bound::pair`, not inside `injective`). `Refuse(EngineRefusal)` already takes a typed refusal, so typed-stuck fits without a new arm. The two names: a finding, in Style. e3.
8. E7's new sentences are true of the head. The carvetail's corrected doc is right: wall 1 is `(2 − 1.97s, 0.347s(1 − 2t), t)`, zero in y at t = ½, so it crosses wall 0 (y = 0, 0 ≤ x ≤ 2) along z = ½ from the seam at x = 2 to x = 0.03. Bands read right; e1, e6.
9. Run and green: `scripts/run-gates.sh` with `GATE_BASE=60b1bd3559`; `payload-rung-sweep.py --check`; rustfmt; `work.py lint`; the endpoint census (5 of 5, `--run-ignored all --ignore-default-filter`). The five moved rows are the edited file's own and read alike on both trees (0.31 to 0.38 s head, 0.26 to 0.37 s base, process start included). Not run: clippy, the doc gate, `check-fast-set-times.py`.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q8 not done.

- `crates/topo/src/clearance.rs:2316, :2775, :7059` with `:6934` — the type is `SideChange`, the field that holds it is `passage`, the verdict arm `Crossed`, the embedding arm `Crosses(Crossing::SideChange)`, editor-core's `PassageWitness { passage: SideChange }`. One concept, two nouns inside topo itself; the reason given (the trace engine owns `Passage`) explains the type's name, not the field's. **sure**
- `crates/editor-core/src/clearance.rs` `PassageWitness` — `sides` is the two bodies; `passage.sides` is the two signed distances. One witness, one word, two meanings. **sure**
- `crates/topo/src/injective.rs:17734` — `chart_placement` writes the plane's chart image again (`d.dot(frame.u_ref()), d.dot(frame.v_ref())`); the P4 row counts five sites and the head has eight. A sixth copy landed beside the row that files the class. **sure**
- `injective.rs:17606–17686` — legible without the PR body, and nothing routed-specific in the signature. `inside: &mut dyn FnMut(bool, …)` takes which face as a bare `bool`, and `x_is_b` threads it; `about_u`, `length` and the nine stations are unnamed choices in the body. **likely**
- `injective.rs:17696–17727` — `where_it_meets`' doc states the invariant (the hull holds every piece not decided past the band); the clause "halving it moves the hull's end by less than a band's worth" argues a cost, and is the one place a width in metres is compared with the band without a site. **unsure**
- `clearance.rs:2721–2723` — a comment that argues ("so a body the certificate certifies pays nothing"), and overstates (e4). **sure**
- `crates/topo/src/tongue_rows/rows.rs:594` — `assert_the_dip_crosses`' doc says "What the dip rows assert of one setting read: refused"; it asserts `Crosses(SideChange)`. **sure**
- `rows.rs:655` — the c and d guard is a body the clause says never resolves, read at the pair budget (about a minute per scalar on the author's box): a guard that costs a full budget walk to say "not `Crosses`". **likely**
- `crates/sweep/tests/self_intersection_proves_injectivity.rs:570` — the carvetail's title still says "refused on its two walls at their seam"; below ε 1e-7 it is `Budget { Pairs }` on the walls, as its own doc goes on to say. **likely**
- No temporary switch is left in `clearance.rs` or `injective.rs` (no `env::var`). **sure**

## Rubric

- Idiom and structure: **4**. One reading, one signature, one enum grown; two nouns for it.
- Test quality: **3**. Crossing rows pin the witness kind, censuses are pinned, guards are fast; b has no row, c and d share one that is empty at 1e-6.
- Doc and comment honesty: **3**. E7 and the carvetail are right; one false sentence, one stale witness, one over-claim at the call.

## Executed and read

Executed (gate env; this box about 3.4× slower than the author's): a head build, a merge-base build, three instrumented head builds; the fast tongue rows as the gate selects them; the drum, tipped base, seam cylinder and mitre alone; ten mutants on the row set above; the twisted-tongue probe on the head and under c; the census rows at 1e-6 and 1e-12; PR 9056's row; the three once-red rows on both trees; six rows timed side by side; the gates listed in 9. Read only: the clause on main, the PR body, both briefs, the unit's source diff, the consumers, the work rows. Not run: clippy, the doc gate, `check-fast-set-times.py`, sweep or topo whole, the tour.
Wall clock: about 2 h 45 min, most of it builds on a slow box. Tokens: not reported by my harness.
