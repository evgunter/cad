# Review: PR 8189, `embedcorner/arc-overlap-tie` (frozen head `c421de8cca`), single FULL
**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, DEMONSTRATED. A wrong-side body whose two coincident
arcs carry a truthful, complete record certifies at tiers 3 and 3′, and `∖` builds it through public
doors. Main refuses it at tier 3. The PR's subset claim holds; the blocker is CENSUSREAD's P3, which
this PR reopens.

Probes: `embedcorner/review-arc-overlap-tie` (never merge), dev profile. Toggles in `settle`:
`MAINSETTLE` = main, `PRE8097` passes every curved `HigherOrder`, `REVIEWLOG` logs each `OneCurve`.

## MAJOR-1 (DEMONSTRATED): a wrong-side coincident-arc body certifies; main refuses it

The body: the curved-keel slit half (`a_curved_keel_in_the_plane.rs` `keeled(0, turn)`, split at `y
= 1`), grafted reversed into a brick (`test_support::grafted_reverted_unrefused`, the line keel's
twin). Each keel arc then bounds 2π less its own wedge, so the two wedges overlap. At all six slit
poses (turn −20°, 160°, −160°; normal ±y): tier 3 is `Ok`; tier 3′ unrecorded gives
`UnrecordedContact { EdgeEdgeOverlap }` alone, on the two tied edges; tier 3′ with that one true
record is **`Ok`**. Under `MAINSETTLE` the same bodies refuse at tier 3, e.g. `TiedVertexUnread {
19v1, [30v1, 31v1], HigherOrder }`. The line twin refuses `CoincidentWedgesOverlap`. Nothing
downstream catches the curved one: check 7's volume is box minus cavity; arm 2 has one solid;
`pair_curved_edge_edge` returns at `ee_recorded` without reading a side. **A public door builds
it.** `Body::revert` refuses the line slit (`CoincidentEdges`) but reverts all 12 curved halves.
`subtract(brick, slit half)` builds the cavity body at all 6 slit poses, with the same edge keys and
witness as the graft. It ships 0 records; tier 3 is `Ok`; tier 3′ is `Ok` once the true record is
added. On main the half is no finished operand (`NotFinished { TiedVertexUnread HigherOrder }`).
**P3 `tier-3-prime-reads-no-side-between-coincident-curved-edges` → P1.** It is a demonstrated false
`Embedded`, reachable through `∖`, and after this PR it is the only check on those wedges. Either
land the curved `ee_overlap_sides` with or before this PR, or get Ev's ruling accepting pre-8097
parity with the hole open.

## MINOR-1 (DEMONSTRATED): an unlisted move

`a_curved_keel_in_the_plane::…splits_sound_and_sections_with_no_spur` (slow) fails under
`MAINSETTLE`: the split refuses `ResultNotAtRest { TiedVertexUnread HigherOrder }` at every pose. It
passes here. It was silently red on main since 8097, and the PR's move list and sweep pattern miss
it. The split's tier-3-only gate now ships these ties unread by any census (heldrecords
`the-splits-at-rest-gate-reads-tier-3…`). My sweep, shaped differently from the PR's: 608
`sweep::all` rows matching
`keel|slit|revert|void|graft|lune|lens|tang|kiss|crescent|double|osculat|ellipse|conic|arc_`, less
the PR's pattern, logging each `OneCurve`, 240 s cap. Only the keel row logs any. Four rows fail
with none, so they behave as on main: `germ_coplanar_conic::every_op…`, two `pi_seam_and_kiss…`, and
`quad_frame_remeasure::row4…`. Nine hit the cap with none logged (batteries and four
`self_intersection_proves_injectivity` rows), so coverage there is partial.

## MINOR-2 (BY-INSPECTION + arithmetic): claim 6's "no row can red the overlap flag" is false

The argument holds for circle–circle pairs. For an ellipse and its osculating circle at a non-vertex
point it fails: they meet with multiplicity 3 there and cross once more. For a = 2, b = 1 at θ =
π/4, the second meeting is θ = 5π/4. Their bends are equal, so the tie reads `HigherOrder` at any
arm, and arms past that point meet on both interiors. For NURBS (`meet`) nothing bounds re-meetings.
The guard needs a row, and its doc should drop "no row can red".

## Claims

1. **One predicate. HOLDS.** `OneCurve` requires `curved_overlap` = `ends_on_carrier` ×2 ∧
   `interiors_meeting` read `overlap: true`. Pass 5′ runs the same reading on every pair whose
   padded boxes meet, and a shared vertex guarantees that. Executed: in every keel body, the pair
   `MAINSETTLE` refuses (29v3/31v3, 33v1/34v1, …) is the pair pass 5′ reports. Caveat: "read" only
   where the census runs. Tier-3-only gates now ship such ties read by nothing (MINOR-1), as
   `StraightPair` already does. Reverse: none found (an escalated corner normal would refuse first;
   not built).
2. **Coincidence. HOLDS** where built. The PR's rows cover cases 1–4. Mine: coaxial circles `δ`
   apart in height flip at 9.999964472863194e-10 / …196e-10 (the band zero). Tier 3 passes below and
   refuses `HigherOrder` above. At δ ≥ 1.5 zero, `mev` refuses to build the pair. Ellipse against an
   osculating circle: not built (no wire ellipse door found). UNSURE.
3. **Witness. HOLDS.** Passes here; fails under `MAINSETTLE` at `:1580` with the row's message.
   `probe.yml` green at all three ε (two on `0a01b0e4f`, code-identical). The record owed is the
   hole's shared arc against the boss rim's two edges, as in the heldrecords TANGRIM section.
4. **Territory. HOLDS.** Dated notes on CENSUSREAD, HELDRECORDS, CIW, LATHE logs; `census.rs` change
   additive; no owner row reds.
5. **Nothing passes that should refuse. FALSIFIED.** MAJOR-1 moves from a tier-3 refusal to
   `Embedded`; MINOR-1 is unlisted. The PR's listed moves reproduce.
6. **Mutants. HOLDS.** M1 (pass every curved `HigherOrder`) reds the PR's three rows and my coaxial
   row. M3 (any non-escalated reading) reds `…touching_only_at_the_vertex…`. M5 (`ends_on_carrier`
   dropped) panics the all-pending prism. M3+M5 reds both. The overlap-flag mutant is green, as the
   PR says (MINOR-2). M2 and M4 not re-run.
7. **CI. HOLDS.** Gate run 47305949836: kernel red only on the cone-legs row (`30 / 29`, main's), at
   all three ε. The witness is not in the gate (NOTE-1).

**The new P1 (`a-rim-fifteen-zeros-off-a-node-…`).** Its witness reproduces, both here and under
`MAINSETTLE`: four `HigherOrder` at 9v1, 11v1, 15v1 and 17v1, as `ResultInvalid`. But it is
**incomplete**. Under `PRE8097` the row clears 15 zeros and fails at "one cap, 30000 zeros off" with
`TiedVertexUnread { InBand(tied_vertex_parting, 1.8e-9) }`. Clearing `HigherOrder` alone does not
make it pass; the row's question should name that refusal (NOTE-2).

## Findings
MAJOR-1, MINOR-1 (both DEMONSTRATED), MINOR-2 (BY-INSPECTION) as above. NOTE-1: the per-PR gate
did not run the witness; only `probe.yml` did. NOTE-2: the new P1 omits the `InBand` refusal.
NOTE-3: `Body::revert`'s coincident-edge refusal is line-only, which is how `∖` reaches MAJOR-1.

## Style
Exercised: Q1, Q2, Q4 and Q5 over the diff; Q3 through the mutants. Q8 not done. S1. `census.rs`
`curved_overlap` doc ("every pair it passes is one this pass reads") and the `tied_vertex.rs` module
doc hold only where the census runs. The split's and the boolean's gates are tier 3 only. (Q4/Q5;
sure.) S2. Those docs say pass 5′ checks "its record, or a declared face pair". They never say it
reads no side, which is the fact a reader of `settle` needs. (Q5; sure.) S3. `curved.rs`
`ends_on_carrier`'s `is_none_or` passes a distance with no point value as on-carrier: the guard
fails open. (Q7; unsure.) S4. `interiors_meeting` runs once per tie at tier 3 and again in pass 5′:
two call sites kept one predicate by the ulp row. (Q1; unsure.) S5. The overlap flag's justification
lives only in the PR body, not at `curved_overlap`. (Q6; sure.)

## Appendix: delta review `c421de8cca..6f5c8c2424`

**Verdict: fixes owed (one MAJOR, DEMONSTRATED).** The side reading is sound: every wrong-side
body I built refuses at tier 3′, and every right-side one passes. The one thing 8097's refusal
stopped that nothing stops now is `∖` shipping the wrong-side keel cavity.

**MAJOR-2 (DEMONSTRATED): `∖` ships a wrong-side body that main refuses.**
- `split(keeled(0, t), y = 1)` gives a slit half. `subtract(brick, half)` returns `Ok(Body)` at
  every slit pose: 6 witness poses, plus my 12 (turns −60° and 130°, tip ±0.6 ε, turned over).
- Its tier 3 is `Ok`; only tier 3′ refuses (`CoincidentWedgesOverlap`).
- On main the half is no finished operand (`TiedVertexUnread HigherOrder`), so `∖` never runs.
  The line twin refuses at `revert` (`CoincidentEdges`).
- The lane filed the root at P2 (`work/topo/revert-refuses-coincident-lines-but-reverts-coincident-arcs.md`)
  and says `∖` "still builds it and ships it".
- Owed: `revert`'s coincident-edge refusal over arcs, read pairwise through
  `curved::one_curve_overlap`, in this PR; or the row raised to P1 with an explicit ruling that
  `∖` may ship it.

**MINOR-3 (DEMONSTRATED): the `answered` branch of the side gating has no row.** Mutant S5
(sides read only on a record) is green on every topo census, curved and tied row, both
witnesses and all my probes. A wrong-side pair answered by a confirmed face pair alone is
unpinned.

**NOTE-4:** two guards no topo row pins.
- MO (tangent reversed at the meeting) reds only sweep's keel witness. It flips every verdict:
  my 12 right-side halves refuse and my wrong sides certify.
- MA (arm halved) is green everywhere: no row reads the arm near the band.

### Claims
1. **Witness, both ways: HOLDS.** The row passes here and in CI.
   - My wrong-side keels refuse `CoincidentWedgesOverlap` alone at all 12 new halves
     (turns −60° and 130°, tip ±0.6 ε, the body turned over about x so the arc runs the other
     way), both grafted and through `∖`. Their right-side halves pass, records complete.
   - Partial overlap: the shared-rim union (θ, ρ = 0.5, 0.1 and 0.8, 0.15; boss vertex at 0 and
     at θ), reversed as a cavity, refuses `CoincidentWedgesOverlap` on each rim edge against the
     hole arc. The right-side unions pass with records complete.
   - None certifies.
2. **One wedge test: HOLDS.**
   - `wedges_overlap_at` is the one test, and lines go through it.
   - The tangent is `carrier().deriv(t)` at the meeting's own parameter, on the same `carrier()`
     `meet` read. Params run `he_plus` forward (check 2), so the plus direction holds at any
     interior point.
   - Reversed edges: the reverted bodies read correctly, and MO flips every verdict.
   - The arm is `edge_extent_inf` over the edge's span (from below), never a cell's.
3. **Gating: HOLDS.** An unrecorded, unanswered overlap is refused at the `confine` site; an
   aligned pair is reported as its interference; an escalated `interiors_meeting` stands. I found
   no path that certifies an unread overlap. The S5 inverse is green (MINOR-3).
4. **Relaxed-refusal class: HOLDS but for one item** (MAJOR-2).
   - Wrong-side coincident arcs at the census door: stopped by the side reading.
   - The pending-face move: fail-closed (`Undecided{PendingFace}`).
   - The ellipse–osculating triple contact: still refused `HigherOrder`, since `meet` escalates in
     band.
   - Tier-3-only doors: `validate_geometric` and split ship the pair unread, as with
     `StraightPair`.
   - `∖` builds and ships the wrong-side body: not stopped (MAJOR-2).
5. **Mutant table: HOLDS as claimed** for S1, S2 and S4 (the PR's runs; not re-run). Mine: MO
   reds the keel witness only; S5 and MA are green (above).
6. **The sweep's 10: HOLDS, partially.** I re-ran the 13 matching names with a log of every
   `OneCurve`, `REFUSED_HIGHER` and side reading, capped at 1500 s.
   - Four lune rows and `a_cone_cut_out…holds_in_every_placement` now complete and pass.
   - Six fail. Five give the same first panic under `MAINSETTLE` as here. `ellipse_torus`, at
     317 s, has no main run, and nothing was logged before its panic.
   - `a_rim_arc…bent_spline_wall` and `a_tube_through_a_ball…wrap_edge` hit 1500 s.
   - Only `bisector_nodes` logs anything: `REFUSED_HIGHER`, no `OneCurve` and no side reading.
     None of the others touches a curved tie or a side reading before it stops.
   - A failed row says nothing past its first panic, and the two capped rows stay partial.
7. **CI: HOLDS.** Run 47333913939: kernel red only on cone-legs (all ε); both witnesses passed.

### Style (delta)
- `curved_edge_at` checks `speed.is_bounded()`; a zero speed passes it and leaves a NaN
  direction for the sector rungs. `Vec3::checked_direction` is the stated home for "no
  direction" (`vec.rs` doc). (Q1; likely.)
- `Declared::confine`'s doc: "a lane reads one touch: a point, or a run of two straight edges on
  one line … so its middle answers for it". Pass 5′ now reads a curved run at its first meeting
  point, not its middle, and the doc does not cover a curved run. (Q4; likely.)
- The sides of a curved run are read at one point (`met.point`). For a line the sheets are
  constant along the run; for a curve they turn with the faces. Whether two wedges can be
  disjoint at that point and overlap further along without a face crossing another pass sees, I
  could not tell. (Q7; unsure.)

## Appendix 2: delta check `6f5c8c2424..d33045a414`

**Verdict: LAND once (b) has Ev's sign-off; no correctness fix owed.** (b) is a design question
for Ev (below). Owed with it: the README text, a dated row for the residue, and the `answered`
branch's disclosure. No new MAJOR; every claim below was run on the frozen head.

1. **MAJOR-2 (a): HOLDS.**
   - `∖` refuses `CoincidentArcs` at all 12 of my keel halves (turns −60° and 130°, tip ±0.6 ε,
     turned over), on top of the witness's 6. It also refuses the rim union and the curved pinch.
   - Right sides: every slit half passes tier 3′ with its records complete.
   - `edge_box` is sound: a cover's bracketed box holds the whole locus, and a missing cover is
     the poison box, which overlaps everything.
   - The only escape is a pair whose one-curve reading escalates in band. `∖` reverts it, and
     tier 3 refuses it only where the two tie. NOTE-5.
2. **(b), tier 3 reads a one-curve tie's wedges.**
   - **Sound: HOLDS.** It calls the same `curved_overlap_sides` pass 5′ calls, one spelling read
     twice. It refuses a subset of what main refused (main refused every curved `HigherOrder`)
     and certifies only one-curve ties whose wedges read disjoint: my 12 keel halves and the 4
     rim unions, right side. All 12 wrong-side grafts and all 4 rim grafts refuse
     `CoincidentWedgesOverlap` at tier 3.
   - **It is Ev's call.** `crates/topo/README.md` (companion row Ratified #178/#965) gives tier 3
     "the material sectors on one line are disjoint" as the rule. It gives the reading to tier 3′:
     "Tier 3′ reads every touch for sides, the coincident edges on one piece included."
     - (b) puts a side reading into tier 3's local battery. It reads at the run's meeting point
       and far ends, not at the vertex, so it is not local.
     - The split becomes shape-dependent: two tied lines leave their sides to 3′ (`StraightPair`),
       while two tied arcs are read at 3.
     - The PR does not edit the README, so the page no longer says what tier 3 reads.
     - It is load-bearing (`∖`'s joined path and `Body::revert` rely on it for tied pairs). Send
       it up as an `[ev]` question with the README paragraph edited; it is conservative.
   - **Residue: not a regression, but a public door builds it.** `insert_voids` with a reversed
     curved pinch (cylinder r 1 under annulus r 1–2, touching only along r = 1, seams 0°/50° apart,
     untied) builds; tier 3 passes; tier 3′ refuses `CoincidentWedgesOverlap`; `∖` refuses
     `CoincidentArcs`. Main read these sides nowhere. The residue sits only under "Left" in the
     *closed* TOPO row; it owes an open, dated row.
3. **MINOR-3: still not met. The lane's line claim is FALSIFIED.**
   - The mutant `certified && …` in pass 5 reds
     `coincident_line_wedges::a_pinwheel_resting_on_confirmed_face_pairs_refuses_its_doubled_core`
     and `…_beside_an_escalation_…`. The line lane's `answered` branch *is* pinned.
   - Its curved twin: I revolved the pinwheel (both profiles, x + 4, 1 rad and 1.25 rad from
     0.25). Its four corner arcs refuse `CoincidentWedgesOverlap` with records complete. Without
     the edge-edge records they stand `UnrecordedContact`: no confirmed pair answers a curved run
     (the cross-solid curved pairs are `CensusUndecidable`).
   - So the branch is unreached, not dead. Dropping it would skip sides wherever a pair answers
     (fail-open). Keep it, disclose it at the site as unpinned, and file the curved pinwheel twin.
4. **Run ends: the doc's residue HOLDS by inspection; caught elsewhere only partly.**
   - For wedges disjoint at three points to overlap between them, a sheet of one must enter the
     other's wedge and leave again: two faces crossing, or tangent, along a curve off the edge.
   - Cross-solid curved pairs refuse `CensusUndecidable`. But the README says same-solid
     distinct-key curved crossings "stay undetected until C9/C6". The residue inherits that gap.
   - RE reds only `a_curved_runs_sides_are_read_at_its_ends`, which pins that the ends are listed,
     not a body whose overlap shows only at an end. NOTE-6.
5. **Mutants and moves: HOLDS.** Run singly (topo `tied_vertex`, `census::curved*`, the keel
   witness, keel split row, rim witness, `bool5r1`), each reds as the table says: MO the
   plus-tangent row and all four sweep rows; MA that row and `bool5r1`; RE the ends row; TS 3 tie
   rows, the keel witness and `bool5r1`; NU the keel witness.
   - **M3's retirement is true.** `curved_overlap` now flattens the reading, so `Some(_)` acts as
     S3 and reds only `a_meeting_of_two_curves_that_are_not_one_is_no_overlap`.
   - **bool5r1:** the same body (blind window, 2π − 6.0e-9) and the same pair (1v1, 7v1) refuse at
     tier 3. Here it is `CoincidentWedgesOverlapUndecided{InBand}` twice (once per pole, identical
     witness); under `MAINSETTLE` it is `HigherOrder` at 1v1 and 2v1. Same set; nothing moves to
     `Embedded`.
6. **CI 47368670209: HOLDS.** Kernel is red on cone-legs (all ε) and `offer_rows::every_offered_
   tolerance_passes_just_below_it`. Probe 47373089483 on main `9c83233b1f` (newer than this PR's
   base) fails that row with the same message (5.5e-9 quoted, −5.5e-9 computed): main's.

**Style (delta).** S6: `bool5r1` shows two identical `CoincidentWedgesOverlapUndecided` findings,
one per pole, both at `met.point`; a tie finding names no vertex (Q7; likely). S7: `no_unjoined_line`
now raises `CoincidentArcs` but still says "line" (Q5; sure). S8: `curved_overlaps` is an O(n²) box
loop beside pass 5′'s candidate trees, a second candidate loop (Q1; likely).

## Appendix 3: delta check `d33045a414..4388426bb6` (+ `dd305ee7ef`, head `348320a4c1`)

**Verdict: FIX, text only.** Two work/ notes still credit the dropped tier-3 half (item 6). The
code, the rows and CI hold; the code lands as is.

1. **Revert clean: HOLDS.**
   - `tied_vertex.rs` against base `4ef0e25e4` differs only by
     `an_ellipse_and_its_osculating_circle_tie_at_higher_order`, which asserts main's `settle`.
   - `OneCurve`, `Sides`, `curved_tie` and `ends_on_carrier` are gone from `crates/`.
   - `validate.rs`, `bool5r1_probes` and `bool5r2_wedge_reach` are identical to the base.
2. **What stays is self-standing: HOLDS.** Every added doc or line that names a tie says that
   tier 3 refuses it `HigherOrder` (`curved_overlaps`, `revert.rs`, the keel row, the pinch
   row). No surviving path reads a fact only (b) produced.
3. **The pinch row pins its three doors: HOLDS.** It passes on the head. Spot-checked on it:
   - S1 (pass 5′ reads no sides) reds at the void: tier 3′ `Ok(())`, the false certificate it
     stops.
   - MO (tangent reversed) reds at the right side: `CoincidentWedgesOverlap` on (4v1, 7v3).
   - NU (`∖` skips the arc refusal) reds at `∖`: `Ok(())`.
   - The keel row stays green under all three.
4. **The renamed keel row: HOLDS.** It asserts `ResultNotAtRest` whose findings are all
   `TiedVertexUnread{HigherOrder}`, at 9 poses × 2 normals: main's refusal, nothing from (b).
5. **CI 47394617759 on `4388426bb6`: HOLDS.**
   - Kernel reds are cone-legs, `offer_rows`, the keel split row and the rim witness.
   - The last two fail with the same first panic as main's probe 47387882535 on `ec63a40f7c`
     (an ancestor of main): `bores.rs:99` `TiedVertexUnread{21v1,[29v3,31v3],HigherOrder}`, and
     `:1580` `TiedVertexUnread{7v1,[4v1,27v1],HigherOrder}`.
   - The pinch row passed at default, 1e-6 and 1e-12. The keel row passed in the slow-set step.
   - The merge head `348320a4c1` (run 47397821233) was still running when I checked.
6. **work/ notes: FALSIFIED for two programs.**
   - CIW, LATHE and HELDRECORDS each end on a withdrawal or correction.
   - **CENSUSREAD:** the closed row keeps its dated section headed "Tier 3 now leaves coincident
     curved ties to this pass", which is no longer true, with nothing marking it withdrawn. Its
     log's second line says "PR 8189 lets tier 3 pass a coincident curved tie to pass 5′".
   - **TOPO:** the log's "Closed" line says "tier 3 refuses a reversed one-curve tie on its
     wedges". That was (b), and no line withdraws it.
   - `dd305ee7ef` fixes the unit row (parked on `tier-3-hands-a-coincident-tie-to-the-gate`, which
     exists; `work.py lint` ok). Other notes saying "the tier question went to Ev" now predate
     8208's ruling.
   - Owed: a withdrawal line on each of the CENSUSREAD and TOPO logs, and a one-line
     "withdrawn, see Closed" on the CENSUSREAD row's section.

**Style (delta, light).**
- S9: the pinch row's right-side assertion ("every finding is `CensusUndecidable`") reds when a
  side is misread, not when it goes unread. Only the void half pins that the sides are read. (Q3;
  sure.)
- S10: the pinch runs at one turn (50°). The 0° pose, with the seams' vertices on one point,
  untied, is unpinned; my probe found it alike. (Q3; likely.)
