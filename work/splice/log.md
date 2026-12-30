# SPLICE — the log

## 2026-10-25 — opened

Opened by a refold approved in chat, before any orchestrator started on
ORBIT or SECT. Twelve rows moved by `git mv`, ids and bodies unchanged,
each with a dated Moved note: the gate deletion from ORBIT; the sites it
waits on from ROOTS and GAUGE; the crossing rung from REACHHOLD and the
spline join from HONE, both un-parked (their parks waited for a first
producer of spline edges between faces, and every loft and sweep is
one); two touch and walk rows from CLEAVE (P3, taken on request); one
touch row from APEX; two flush rows from SEAMRANK; two GAUGE test rows
that go live with the deletion. Every row is P0 or P1: the work here is
what blocks the klein, lily and teapot joins. 29 budget points.

## 2026-10-25 — orchestrator picks up the track

The SPLICE orchestrator (`session_016P4GehXjm4s8N46wtAg2FB`, a cloud
session) holds the track from here.

**Overlap with INTENT / D10.** SPLICE's work is kernel-side (operand
edges, crossings, the join, the flush readings) and does not touch
dependency, placement or intent, so the D10 refactor hold
(`d10-one-way-to-say-intent-is-unbuilt`, DESIGN.md "State of the
build") does not hold any row here. Two seams to watch:
- D′3 (PR 5636, `intent/dprime3-assemble-product-slot`, unmerged)
  edits `crates/editor-core/src/names/emit_union.rs`, on this track's
  ground. Its change is additive (`repeated_member_view`) and does not
  touch `Flush`, so it does not collide with the two flush rows; the
  flush unit, dispatched last, takes whatever main carries then.
- Stage 4 E and F are built: booleans glue on a Zero verdict and the
  boolean declare surface is retired. So no lane here declares a
  contact on a boolean. Where a row's prose says "a declared `Rest`
  contact would have to accept" (the klein rims, in
  `delete-the-boolean-operand-edge-gate`), it is read as a coincidence
  decided from values under `[coincidence]`.

**Dispatch.** Lanes run as their own cloud sessions: this container is
4 vCPU and builds one heavy cargo job at a time, and every unit here
seeds topo. Three run in parallel:
- `splice/gate`: the sites typed, both sector walks' NURBS
  departure, and the gate deleted, in one PR (the sites are only
  reachable, and their rows only red, once the gate is gone; PR 3984's
  attempt took the same shape). Tier: **dual**, because it is new
  incidence under every boolean (plan, "Review posture"). The two
  split-side P1 rows (`section-area-skips-…`,
  `split-section-boundary-…`) sit behind the SPLIT gate
  (`splitting::classify::gate_operand`), not this one; the lane
  measures whether the boolean reaches them and takes them only if it
  does.
- `splice/touch-doors`: `the-touch-and-cross-doors-…` and
  `a-touch-beside-a-spline-…`, both in `carrier_touch` /
  `carrier_cross`. Tier: single, full (certified distance bounds).
- `splice/carrier-walk-spline`: `carrier-walk-has-no-crossing-row-…`.
  Tier: single, full (a certified crossing count).

Held for the gate: the crossing rung, then the spline join, then the
two flush rows.

Lane sessions: `splice/gate` `session_01P78fY3Hgsq13g359bgcNLP`;
`splice/touch-doors` `session_01V5dB8mxDac8zAFBWSEmdT7`;
`splice/carrier-walk-spline` `session_019eib6yHkmVaSGLLzEVtvhK`.

## 2026-10-25 — the SECT seam gets a row

Agreed in chat: SECT gets its own orchestrator rather than SPLICE moving
rows across. SECT's ownership ruling forbids a stopgap, and the arm is
built on SECT's critical path. Filed SECT's
`a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`, parked on
SECT step 1 and on `delete-the-boolean-operand-edge-gate`. Lily wall 8
stays this track's first demo witness.

## 2026-10-25 — PR 5719 (carrier walk) reviewed

Single full review (`session_01WJhm39zKSMKSiECpcoahqv`, on c2e7a187):
MERGEABLE, no MAJOR. Every claim held, and the reviewer measured each
one. The spiric differential against main is byte-identical (2400
rows). A random-spline crossing fuzz ran 5680 queries per scalar with
0 wrong, and goes red 149 times with the monotone gate removed. The fix
list went to the lane: route the window net through
`SpanLocate::restrict_window`, drop zero-width end pieces, move the
on-point to mid-piece, adopt the fuzz as a row, and fix three stale
prose sites.

**Class noted at adjudication:** a hand-rolled homogeneous window net
(`span_row` divided per channel) beside the certified per-scalar door
`SpanLocate::restrict_window`. The new copy bypassed the door's
argument contract and its [0,1] clamp at Interval. The one other
`span_row` caller outside geom-core is `derivative.rs`. Any lane that
needs a spline window's Bézier net reads it through `restrict_window`.

## 2026-10-25 — PR 5715 (touch doors) reviewed: NOT-MERGEABLE

Single full review (`session_01TKt5dMsxyqRwbeLAunJLcm`, on f4fcf1ec).
It found two MAJORs from one root cause, both shown by rows that are red
on the head and green on main (branch `splice/review-5715`, 1499d787):
- `NurbsCurve3::accel_upper_bound` is a per-open-span sup of C″, so a
  spline with a C0 interior knot (multiplicity ≥ p, which clamped-v1
  admits) reads `accel = curvature = 0`;
- the PR's newly wired second-order bounds then certify across the
  corner. `off_face` answers OffFace for a real crossing of the face,
  and `curve_pair::walk` (CPAIR) misses a spline crossing a line.

Main is sound today because the bound was `None` for a spline there.
The fix list went to the lane: the bound is either window-scoped and
non-finite across a non-C¹ knot, or the piece walks split there. Also:
a curvature floor that is not definitely positive gives a non-finite
bound; one home in `geom` for the point-vs-span reach walk, now on
its third copy (`Curve3::clear_of`, `walk::near_pieces`,
`ArcPieces::clear`); and the cell-door pin gets its own looseness
guard. The re-review runs on the fix pass's head.

**Classes noted at adjudication:**
- **A second-order (Taylor) bound read across a tangent discontinuity.**
  Any consumer of `accel_upper_bound` / `accel_hi` / `curvature_hi`
  assumes C¹ on the piece it bounds. A lofted operand with a polyline
  or C0 section reaches these doors once the operand gate is gone. The
  lane sweeps the consumers; a symbol sweep cannot see a site that
  assumes smoothness without naming these bounds.
- **The point-vs-span reach walk is copied**, not shared: one
  `geom_core::bisect` driver, three loop bodies. The lane gives it one
  home and lists the `census/curved.rs` and `shell.rs` reach sites.

## 2026-10-26 — the demo joins' first refusal has its own row

The gate lane measured, on PR 5723, that klein wall 3, lily wall 8 and
teapot wall 3 all refuse at their contact once the gate is gone. In
each, an analytic edge of one operand is read against a NURBS wall of
the other (`CurvedBooleanUnsupported { kind: Nurbs }`). No row owned
that: the crossing rung composes along a NURBS edge, and SECT's new row
is the face × face section. Filed
`an-analytic-edge-against-a-nurbs-face-has-no-crossing-lane` (P0 H,
design open). The plan's "lily wall 8 needs no curved section" still
holds, but lily also needs this row. Designers weigh it once 5723 is
in review.

## 2026-10-26 — PR 5719 (carrier walk) merges

The fix pass (77e42f67, 732ff87f) answered the review:
- each piece's net now goes through `piece_controls` over
  `restrict_window`, and `SpanNet` is gone;
- roots are cut only at knots strictly inside the window;
- the contact on-point is mid-piece (refusals at 0.9·z dropped from
  1135 to 30 of 3000);
- the review's fuzz is adopted as `spline_arc::fuzz::random_splines_at_*`.
  Its first CI run found an oracle miscount, not a row one: an
  8000-step polyline missed a narrow rational excursion. The oracle now
  bisects to 2e-4 chords, and 11,981 + 2,395 rays came back with 0
  wrong.

Orchestrator's read of the delta (no second review: the delta changes
certified decisions only within the items asked). One comment-only
drive-by: a history line in the fuzz header removed. Merged on green
`gate ok`.

## 2026-10-26 — PR 5723 (the gate) goes to review

Green at b0860ea4 (main b6588d2c merged; the render moved no cell,
since all three walls refuse before and after, at different sites).
Tier: dual, letter M (both main rows cost M). Arm drawn at dispatch:
`/dev/urandom` byte 169, mod 3 = 1, so **SEQUENTIAL**. One review now
(`session_01XsRqThr5DVNjqpXVWs9hj7`, dispatched 01:28Z); a second runs
on the fix-pass head only if this one raises a MAJOR.

## 2026-10-26 — PR 5715 (touch doors) re-reviewed: one MAJOR, a pin

Re-review of the whole unit (`session_01YLh5gFkY6a5rytfMtr81zz`, on
9fbe827e). NOT-MERGEABLE on one MAJOR, a slow-set red the PR gate does
not select: a new test-side `edge_box(` caller missing from
`boxes::tests::every_door_that_reads_a_box_is_inventoried`'s pins.
Every soundness claim held:
- the crease rule is exactly `m ≥ p`;
- the near-crease bounds are tight to about 1e-12 at both scalars;
- `point_walk` reproduces the old walk bit for bit;
- the cornered rows read a real meeting.

The fix pass goes to the lane:
- the pin;
- the reviewer's negative-floor row, re-written rather than
  cherry-picked, since its commit message names a model (at f64 the
  `max(floor, 0)` clamp is load-bearing: a spline floor reads negative
  on 205 of 4000 random nets);
- an Interval creased-touch row for the `is_finite_length(bend)` guard;
- the crease cost filed on this slate. A creased spline, which includes
  lofted nets, loses the second-order clear, so a `PIECE_BUDGET`
  refusal is expected back once the gate is gone.

The orchestrator reads the delta.

**Class noted at adjudication:** a slow-set row that inventories the
tree is not run by a PR that changes what it inventories. Evidence
added to `ciw/a-diff-that-moves-corpus-ids-runs-none-of-the-slow-set-id-pins`.
From here on, SPLICE implementer briefs say to run the touched crates'
slow set (`cargo nextest run -p <crate>`) before reporting green.

## 2026-10-26 — PR 5715 (touch doors) merges

The second fix pass (d8d52d0d) answered the re-review:
- the boxes inventory pin;
- the reviewer's negative-floor row, re-written without the commit;
- an Interval creased-touch row, red without the `is_finite_length`
  guard;
- the cornered meet row asserts exactly one meeting;
- the prose for Interval's straddling floor.

Filed on this slate:
- `a-creased-spline-gets-no-second-order-clearing` (P1 M). The lane
  measured no crease in the klein loop's or the lily sheath's NURBS
  edges (all interior multiplicity 1);
- `the-touch-floor-reads-a-curved-arc-apart-from-the-pieced-arc`
  (P2 M), the fourth point-against-arc walk, left apart because folding
  it would move certified decisions.

After main (with PR 5719) merged in, the cell-door pin moved to
(121, 407), with `wrong` 0: the in-plane walk now crosses the spline
edge and the touch floor clears the cells beside it. The S4 guard
still reds under an always-clear floor.

The lane's topo slow set had one red, the lattice discard pin, which is
main's: it was bisected to PRED 5724 meeting FLUSH 5706, and is filed
in `work/issues/` (PR 5735). The orchestrator read the delta and merged
on green `gate ok`.

## 2026-10-26 — C5 gains the curve × face clause (PR 5727)

Ev took the converged design (fork log row 198) after asking about
dimensionality. Answered on the PR: a span × face meets in isolated
points; A and B differ only in eliminating the curve parameter; and a
boundary meeting is non-generic, so it is a coincidence. Ev's reply:
"if it is actually for the point then it's fine".

Filed on this slate:
- `a-span-is-read-against-a-faces-boundary-edges-first` (P0 H);
- `a-point-has-no-place-in-a-nurbs-faces-trim` (P1 M);
- `the-side-of-a-spline-face-is-read-by-no-dihedral` (P1 M);
- `curved-boolean-unsupported-names-no-edge` (P3 E).

The crossing rung is now an arm of the same table. SECT's row got a
correction: klein's join pair is cylinder × NURBS, tangent along the
rim.

Lily wall 8's path is now:
1. the boundary-first reading;
2. the dihedral side reading;
3. the two flush rows.

No interior arm is needed for it.

## 2026-10-26 — PR 5723 (the gate) merges

The operand edge gate is gone: a body built by loft or sweep now enters
every boolean, and each site refuses a spline or spiric edge typed. The
review (sequential arm, no MAJOR, so it was the unit's only review)
found no wrong reader. Fix pass `7b654b1100`:
- the census pins its builds, on fresh-keyed bodies;
- `face_of` is carried on the refusal;
- the refusals name the operand's own edge;
- the emit e2e obligation and the `NoSoundBox` finding moved to the
  crossing-rung row;
- the teapot's contact edge is the belly's meridian seam.

The dual-review row is `docs/dual-review-log/rows/PR-5723.md`.

The lane's slow sets found 16 rows red on bare main, none of them this
PR's. A nightly triage lane took them
(`session_014vYCa4XAZmPgeKRwfJrvFt`, run 40274924857).

Next on this track: `a-span-is-read-against-a-faces-boundary-edges-first`
(P0 H), lily wall 8's first step.

## 2026-10-26 — lily wall 8's first two steps dispatched

- `splice/boundary-first` (`session_01FNsFT2VKj6yRjpeBz5nY9P`):
  `a-span-is-read-against-a-faces-boundary-edges-first`. This is the
  curve × face table's skeleton, its ends, and its boundary pass through
  `curve_pair`; a shared rim glues at the coincidence door. Tier: dual,
  letter H, so a concurrent pair (the table's first pass is new
  incidence under every boolean, and the table's shape is hard to change
  later).
- `splice/spline-dihedral` (`session_01PXJ7h4STwjpmR9pXfHA6KH`):
  `the-side-of-a-spline-face-is-read-by-no-dihedral`. Tier: single,
  full.

Held until boundary-first lands, since they build on the table:
- the interior arm (`an-analytic-edge-…`) together with the converse
  rung (`nurbs-edge-crossing-rung-…`), as one brief;
- point-in-face for a spline chart;
- the two flush rows, which lily reaches after the side reading.

Lane briefs now ask for the touched crates' slow set before green, with
every red split against `origin/main`. Editor-core is the exception:
its full slow set takes hours on a 4-vCPU box, so lanes run only the
rows their diff can move.

## 2026-10-26 — PR 5764 (spline dihedral side) reviewed: one MAJOR

Single full review (`session_01QgwBdDPBpAwPsCKJFCbcHZ`, on 39e05242):
NOT-MERGEABLE. The MAJOR, shown by a red row, is a face trimmed along
an interior C0 knot line of its carrier. The foot lands on the knot,
the derivative is evaluated on the span convention's side, and the
door reads the other half's normal, deciding a wrong side.

The sign convention held under mutation. The other findings: the κ
fold and `FootUndecided` are unpinned; the walk direction is a bare
`Vec3` held by convention; `splitting::rules::edge_wedge` is an analytic
copy of the door; and there are three spellings of "into the face =
n × t". All of it went to the lane. The same tier re-reviews the fix
pass.

**Class, the second instance in one day:** a derivative read across a
spline crease (an interior knot of multiplicity ≥ degree). The first
was PR 5715's curvature bound across a C0 curve knot; this is a surface
normal at a foot on a C0 knot line. One statement of where a spline has
no derivative (`KnotStructure::crease_runs`) must be consulted by every
reader that takes a derivative at a point on a spline. The
boundary-first lane was told while still building.

## 2026-10-26 — PR 5764 re-reviewed: a foot on the wrong sheet, down-rated

The re-review (`session_01JTtugdpZZVE2CKi7NHrnKA`, on ecfc622d)
confirmed the crease fix. It raised one MAJOR, shown by a red row: a
hairpin carrier folds back over itself within the band, `project`
returns a foot on the other sheet, and the door decides a wrong side.
The class is "a foot on another sheet of the carrier": the door never
reads the face's trim, which C5's curve × face clause requires. The fix
is point-in-face for a spline chart
(`a-point-has-no-place-in-a-nurbs-faces-trim`), which is unbuilt.

**Orchestrator's call (unilateral, logged): down-rated to a scheduled
row rather than blocking the PR.** Nothing calls the door yet. Its
contract will say the foot is decided on the carrier, not the trim.
The wiring row is parked on point-in-face, and the hairpin fixture
becomes point-in-face's witness. The alternative was holding the PR
until point-in-face lands. That buys nothing while the door has no
caller, and it leaves the fixes below unmerged.

Fixed now, because they make false decided answers:
- an `OffFace` decided at an irregular (zero-speed) foot;
- an irregular chart point that escalates only by accident.

Also in the fix pass:
- the `EdgeWalk` public mint narrowed;
- the seam-continuity over-escalation and the foot-reader class
  (`.project(` then `.ders(`) filed.

The orchestrator reads the delta.

## 2026-10-26 — PR 5768 (boundary-first) dual-reviewed

Concurrent pair (letter H), both on 98ee1373, dispatched together at
11:29Z with identical briefs:
- R1 `session_01QGkdu4DiX62671SWzvo6iZ`, evidence `splice/review-5768-r1` @ c4e4fad;
- R2 `session_01DAybgkUR3a16QpYg3izStL`, evidence `splice/review-5768-r2` @ b27f4c5c.

Both read APPROVE-WITH-FIXES, and both report no glimpse of the other.

**Correspondence pre-note** (DUAL-REVIEW-PROTOCOL rule 7):
- Bilateral:
  - `twin_edge`'s validity premise is assumed, not checked
    (`validate.rs` defers clearance);
  - `twin_edge`'s gate survives mutation;
  - the `MintedRule::Along` / `read_lying_in` arms and the Along split
    are unreached;
  - an ellipse `param_near` may misplace on the new split path;
  - `twin_edge` swallows kernel faults;
  - the shared-run predicate and the span closure are duplicated;
  - `route()` is a table, not a dispatch;
  - the `boundary_spans` precedence changes.
- Unilateral R1:
  - `BoundaryCrossing::Clear` conflates Along;
  - "readings disagree" is a frontier refusal, not an invariant;
  - the coincidence door is unbuilt;
  - `census::boundary_crossings` is a third reader;
  - the sweep row cannot tell the paths apart.
- Unilateral R2:
  - the vertex reading has no row that reds without it;
  - C5's ends-first order;
  - `twin_edge` deciding a Clear span from topology as a possible C5
    departure.
- Tally candidates: none. Neither review raised a MAJOR.

The union fix list went to the lane. The orchestrator reads the
fix-pass delta. **Open to Ev:** whether `twin_edge` (deciding a Clear
span's interior from y's topology under the boolean's
non-self-intersection precondition) is consistent with C5's "only what
the boundary leaves undecided is read against the face's interior", or
needs a sentence in C5.

## 2026-10-26 — PR 5768 (boundary-first) merges

The fix pass `76d5bbcfd5` answered the dual pair's union. The
orchestrator read the delta: no second review, since the pair is
concurrent and raised no MAJOR. Dual-review row:
`docs/dual-review-log/rows/PR-5768.md`.

The curve × face table now exists in geom-brep, with its boundary
pass. Where the demos stand:
- lily wall 8: reaches the converse arm (a blade NURBS seam against the
  sheath's planar base cap);
- teapot wall 3: reaches `PointSplitCarrierUnsupported` on the spout's
  NURBS seam (`a-meeting-on-a-spline-boundary-edge-has-no-split-parameter`);
- klein wall 3: unchanged, behind the cap tilt.

Next on lily's path: the table's interior arm together with the
converse rung, as one brief. `twin_edge`'s fit with C5 is put to Ev in
chat. The code is kept, and its premise is stated as the boolean's
non-self-intersection precondition.

## 2026-10-26 — PR 5764 (spline dihedral side) merges

The second fix pass, `49e19569`:
- the door's contract now says the foot is the CARRIER's, and a caller
  may consume the side only once the foot is placed in the face; the
  wiring row is parked on point-in-face, with the hairpin fixture as its
  witness;
- a regularity check (`irregular_reach`) runs before any side, so a
  foot near an irregular point (a kink or a pole) escalates `Crease`;
- `EdgeWalk`'s public mint takes an `EdgeHalf`.

Filed:
- the zero-speed foot in geom's `project`;
- seam continuity (P3);
- the foot-reader class `a-derivative-is-read-at-a-foot-no-one-placed`.

The orchestrator read the delta. It merged after main's RESTREAD red
was fixed (ATREST PR 5779).

## 2026-10-26 — the converse arm dispatched, stacked

`splice/converse-arm` (`session_01GJUH1SbY5bRWRdPiwDHdvq`):
`nurbs-edge-crossing-rung-is-the-ring-composite`. This is the
curve × face table's spline-span × analytic-face arm, with the edge's
control-hull box, the end-to-end crossing row, and the crease rule.
Tier: dual, letter H.

It is **stacked on `splice/boundary-first`** (PR 5768: reviewed,
accepted, held only by main's RESTREAD red). Stacking was chosen over
waiting, because lily wall 8's next refusal is exactly this arm and
5768's table is final. The PR targets main and merges main once 5768
lands. The interior arm (`an-analytic-edge-…`) follows on the same
table after this one, rather than in parallel, so two lanes don't
collide in the new module.

PR 5764 (spline dihedral) and PR 5768 are both read and accepted, and
both wait only on RESTREAD's main red
(`work/restread/main-red-coincident-wedges-overlap-refuses-flush-copies.md`).

## 2026-10-26 — two rulings for the converse-arm lane

- **Witness 3** (the far loft prism against the `[5,6]^3` brick)
  stops past the hull at two more refusals. One is
  `sphere_extent_scan`'s NURBS re-gate. The lane scopes it
  reach-first, in ops.rs, on this PR, as an announced seam. The other
  is `point_in_solid`'s `KindUnsupported`. A box exit rides this PR
  only in its sound form: q outside the selection's overall certified
  box. "Outside every face's box" is unsound, since a box solid's
  centre is outside every face slab yet inside the solid. A row must
  pin that. If the sound form does not build the far case, the exit is
  filed on the owning slate and the rows are re-pinned.
- **The end-to-end row** stops at `sectors.rs`'s `sector_face::resolve`,
  which has no NURBS arm. The lane pins a tripwire there, adds a
  sweep-level witness, and files
  `the-sector-walk-reads-no-nurbs-face-at-a-crossing-vertex`, which
  carries the owed ranking row and the spline-crease caution.
- 2026-10-26 — **Seam (CLEAVE):** filed `main-red-the-teapot-north-star-test-expects-the-old-spline-face-refusal` (P1 E) on your slate. Since the boundary pass, the python north-star teapot test expects the old spline-face refusal text and gets `PointSplitCarrierUnsupported`. The python suite runs only on PRs that touch `pncad-py`, so CLEAVE's PR 5544 was the first to see it red. (CLEAVE orchestrator)

## 2026-10-26 — PR 5789 (the converse arm, spline span × plane) merges

A concurrent dual review (letter H), frozen at `a2cec4f985`. Both
reviewers: APPROVE-WITH-FIXES. Both fuzzed the root counting against a
dense oracle, 3000 and 364 cases, with 0 mismatches. Bilateral
findings:
- an in-band pass read clear by sign alone, against C5's "an in-band
  decision escalating and never pruning" (r2 MAJOR, r1 MINOR);
- the crease rule coded twice, each half masking the other;
- re-pins matching the variant only;
- the subdivision ladder hand-rolled beside `geom_core::bisect`.

r1 alone: the knots-f64 ratchet hidden behind a funnel, and
`uncrossable` read eagerly ahead of the boundary pre-pass. C5 already
decides the in-band case, so it was fixed to the contract rather than
put to Ev.

The fix pass is `36bb222376`; the orchestrator read the delta.
Clearance is now the residual metered past the band. The crease rule
has one home, in metres. The walk is `geom_core::bisect`. The baseline
was raised honestly from 219 to 221. The exit is lazy. Re-pins name
their face. `2174c44c5f` re-pins the M7-8 disjoint union, which now
builds its assembly through the arm.

Added to the curved-dispatch row:
- the off-trim routing (r1);
- the chart frame's rounding (r1);
- the metering divisor's region, the hull grown by the band
  (orchestrator).

Next on lily's path:
- the spline-face door's interior arm
  (`an-analytic-edge-against-a-nurbs-face-has-no-crossing-lane`), where
  lily wall 8 now stops;
- the sector walk's NURBS arm (P0, filed by this unit).

## 2026-10-26 — two lanes dispatched: point-in-face and the sector walk

- `splice/point-in-face` (`session_01UeAbQJ2zE9Jn1YEQa2tvML`):
  `a-point-has-no-place-in-a-nurbs-faces-trim` (P1 M). Letter M, draw
  byte 48, 48 mod 3 = 0: a holdout, so a concurrent pair. It unblocks
  the parked wiring row and teapot wall 3's pierce placement, and the
  interior arm places its meetings through it.
- `splice/sector-walk-nurbs` (`session_01E1iVdA3wv8cshkHCxPcy6D`):
  `the-sector-walk-reads-no-nurbs-face-at-a-crossing-vertex` (P0 M).
  Letter M, draw byte 59, 59 mod 3 = 2: sequential. It owes the wavy
  loft's end-to-end row. The brief binds the crease class and reuse of
  `dihedral_side`'s regularity and crease readings.

The two keep out of each other's files (`contain.rs` and
`sectors.rs`/`sector_face.rs`). The interior arm
(`an-analytic-edge-against-a-nurbs-face-has-no-crossing-lane`, P0 H),
where lily wall 8 now stops, goes next, once point-in-face lands.

## 2026-10-27 — PR 5802 (the sector walk's NURBS arm) merges

Letter M, sequential. One full review at `5ec4b34ddf` gave
APPROVE-WITH-FIXES, with no MAJOR and no claim broken. Its four
curved-chart rows passed, and mutations of the end choice, the sense
fold, the half-edge, the crease check and the regularity check each
went red. There were three MINORs:
- the tripwire lost its face check;
- no boolean row reaches the new refusals;
- the PR's affine corner row is blind to the end choice.

The fix pass is `b2c0a9ba68`, and the orchestrator read the delta.
The face check is restored. The refusal mapping is pinned on the
shared walk's fixture, and the doc says why no boolean reaches it
today: a corner's own knot refuses at the crossing rung first. The
control-net reach has one home, `geom_brep::control_net_reach`.

The wavy-loft union now passes the sector walk and stops at the held
pierce (`a-spline-wall-cannot-say-whether-it-holds-a-pierce-point`,
P0, filed by this unit). The point-in-face lane measured that this
stop does not move with PR 5805: the wall's trim has no pcurve on a
split piece mid-boolean (`LiftGap`). That finding is recorded on the
row.

**Process note.** PR 5789's lane did not run sweep's slow set, though
it touched sweep tests. Five unfiled sweep and pncad-py slow-set reds
on main surfaced through this lane's run. They are triaged on
`splice/slow-set-reds`. Every SPLICE brief now names sweep's slow set
explicitly.

## 2026-10-27 — PR 5805 (point-in-face for a spline face) merges

Letter M, holdout (byte 48), so a concurrent pair, frozen at
`d4b983c13a`. Both reviewers: APPROVE-WITH-FIXES.

R1 raised one MAJOR, shown by a red row: on a closed chart each loop
was lifted on its own, so a hole one period from its outer loop read
In. R2 raised no MAJOR and did not exercise closed charts. Blinded
coding (byte 16) tallies R1's MAJOR, which makes this an **M-tier
miss**. The short readout to Ev rides an `[ev]` PR.

Bilateral: the Out rule, the parity half-open rule and the caps had no
red row, and the reading drew on two period sources.

The fix pass is `6b5c472181`, plus `5086a8a8ec` for an ε-scaled row.
The orchestrator read the delta.
- Rings are lifted into the outer loop's cover by one decided whole
  period.
- A square tube closed in u, with a seam face and a hole, is built at
  rest as the witness.
- One period source; clearance through the metric door; caps
  witnessed.
- Seam and pole completeness is filed P2
  (`a-spline-faces-trim-reads-nothing-at-a-closed-seam-or-a-pole`).

The wavy-loft union still stops at the held pierce, because a split
piece has no pcurve mid-boolean. The parked wiring row is unparked.

The lane had not run sweep's slow set in its first pass; it ran it
before reporting. Its nine reds are all main's, already filed or fixed
in PR 5814.

## 2026-10-27 — the interior arm dispatched

`splice/interior-arm` (`session_01EdpJs5Doyx3iN4jJo1CRrf`) takes
`an-analytic-edge-against-a-nurbs-face-has-no-crossing-lane` (P0 H,
letter H, a concurrent pair). This is where lily wall 8 now stops.
- It builds C5's analytic span × spline face arm by enclosure or
  Krawczyk, and places each meeting through PR 5805's point-in-face.
- The brief binds the crease class (four finds now), feet on another
  sheet, ε-scaled rows, and sweep's and topo's full slow sets.
- PR 5814 (main's slow-set reds and the past-every-reach axes) is on
  its fix pass. PR 5821 is the `[ev]` short readout for the M-tier
  miss at DR-353.

## 2026-10-27 — PR 5814 (main's slow-set reds; the exit's axes) merges

Five slow-set rows were red on main and filed nowhere; the lane
bisected each.
- **Two are SPLICE's, from PR 5789.** Its past-every-reach exit read
  the reach hull on world axes, so 6 of 13 poses refused. It now reads
  along planar face normals plus the anchor→point axis. The lofted
  union check's re-pin now names the concave wall.
- **The rest are other programs'.** FLUX (PR 5734), CLEAVE (PR 5546)
  and QUAD (PR 5741, found while running topo's set) are filed on
  their slates with bisects.

Letter M, sequential (byte 202). The one review was APPROVE-WITH-FIXES
with no MAJOR. The exit is sound for any direction. The planar-normal
candidate had no red row; the reviewer's probe adopted. One fix pass,
`a289dc31`.

The root cause is a process gap: hosted CI runs no slow set, and
PR 5789's lane skipped sweep's. Every SPLICE brief now binds sweep's
and topo's full slow sets.

## 2026-10-27 — PR 5837 (the capped box's probes scale with ε) merges

PR 5814 adopted the reviewer's capped-box probes, but at fixed 1e-6 m
offsets. Those fall inside the band at ε 1e-6, and the nightly runs the
slow set at that ε, so it went red. RESTREAD filed the red on our
slate.
- The near-face probes now stand off by the cap's fit plus 4·escalate.
- Both of PR 5814's mutations still turn the row red at all three ε,
  verified locally.
- Hosted CI does not run this slow row at the ε rows, so the local runs
  are the evidence until the nightly.
- The RESTREAD item is closed with PRs 5814 and 5837 named.

The orchestrator read the diff, which is test-only, so it got no
separate review. This is the third ε-unaware probe today (5805, 5814,
and 5826's re-check). Every brief now binds ε-scaled geometry.

## 2026-10-27 — PR 5826 (the interior arm, analytic span × spline face) merges

Letter H, a concurrent pair, frozen at `b2728f422d`. Both reviewers:
NOT-MERGEABLE-AS-IS, on one shared MAJOR. The chart-edge-near-end skip
pruned in-band floor boxes, so a tangency, or a transverse crossing on
a closed seam, returned `Ok([])` at all three ε. That broke C5's
"never pruning". The MAJOR is bilateral, so nothing is tallied.

The fix pass is `0271d125cd`; the orchestrator read the delta.
- The skip is deleted. A span ending on an open chart's edge now
  refuses, which is recorded.
- One crease home, `Cuts::touch`; `crease_apart` is gone.
- Krawczyk pieces live in `geom_brep::krawczyk`, and `meet3` fails
  loud on a disjoint enclosure.
- An arm-level sheet-exactness row was added, and the v-f ends read in
  space are filed.

What it changes on the demos:
- Lily wall 8 was premised wrong. It is (Nurbs, Nurbs):
  `a-spline-span-against-a-spline-face-has-no-interior-arm`, now lily's
  next blocker.
- Klein wall 3 moves to a Crease refusal on a G1 rational-arc joint,
  filed as `a-meeting-on-a-g1-arc-joint-of-a-spline-face-refuses-as-a-crease`.
- Teapot wall 3 is unchanged.

Next: the spline × spline interior arm (lily). The held-pierce split
pcurves (the wavy loft) and the G1-joint crease (klein) also remain.

## 2026-10-27 — the spline × spline arm dispatched

`splice/spline-span-arm` (`session_01EdpJs4Ez9ZNEZk53hwLNSN`) takes
`a-spline-span-against-a-spline-face-has-no-interior-arm`, re-banded
P1 → P0 because it is now lily wall 8's blocker. Letter H, so a
concurrent pair.
- The lane generalises PR 5826's `(t, u, v)` arm over the curve side
  rather than copying it.
- The brief binds the crease class on both curve and surface, the
  sheet-exact placement, ε-scaled rows, and the full slow sets.

## 2026-10-27 — PR 5855 (the spline × spline arm) merges; lily moves

Letter H, concurrent pair, frozen at `015e27412e`. Both reviewers:
APPROVE-WITH-FIXES, no MAJOR. Both re-derived the new end bound
(`krawczyk::solution_reach`) and found it sound, and every swallow probe
was reported or refused at three ε.
- Bilateral: the end-box gates had no red row, and an end on a span
  crease refused needlessly.
- The fix pass is `4742bb0286`. Every gate mutant now reds a per-PR
  row. An end on a crease is the end's. `SpanCarrier` pairs a curve
  with its sheet.

**Lily wall 8 moves past every face reduction.** It now stops at the
result's seam re-description: `classify_dihedral` reads no spline, on
the shared rim between two NURBS walls. That is filed as
`the-results-seam-between-two-spline-walls-is-read-by-no-dihedral`,
and it is next on lily's path. Klein and teapot are unmoved.

## 2026-10-27 — the spline seam reading dispatched

`splice/spline-seam-dihedral` (`session_01EdpJs76R3BtUnnQPDh3NwV`) takes
`the-results-seam-between-two-spline-walls-is-read-by-no-dihedral`. It
is re-banded P1 → P0, as lily wall 8's next stop.
- Letter M; draw byte 36, and 36 mod 3 = 0, so a holdout: a concurrent
  pair.
- The brief: each face's normal is read at the edge's pcurve parameter
  on that face (sheet-exact, as PR 5802's sector walk), not at a foot.
  It reuses `dihedral_side`'s regularity and crease guards. The arm is
  read from certified curvature bounds.

## 2026-10-27 — Ev ratifies C5's ladder of evidence (PR 5860)

Ev asked for C5's curve × face clause to be made general rather than
given a `twin_edge` exception. PR 5860 rewrites it as one ladder, each
rung reading only what the rungs before it left undecided:
1. topology, by incidence, under the boolean's validity precondition,
   which it names as assumed;
2. the span's ends;
3. the face's boundary edges;
4. the face's interior.

Ev approved it ("5860 looks good!"). Only the wording changed.

## 2026-10-28 — PR 5868 (the spline seam reading) merges; lily's rim reads Transverse

Letter M; draw byte 36, a holdout, so a concurrent pair, frozen at
`06e486b9af`. Both reviewers found the same MAJOR, so nothing is tallied
and nothing is missed (row `PR-5868`). The MAJOR: the arm `1/κ̄` over
the whole chart is the loose direction (`implicit.rs:309-314`), and a
wall flat near the seam with a far bend read a true corner Smooth.
- Fix pass 1 made the arm a region-local fixed point, `chart_arm`.
- A single re-review at `abf40f1d12` found the class still open.
  `chart_arm` is a certified lower bound with unbounded slack: a flat
  wall at uneven speed reads arm 0.00375 against 1.0, and a refused cell
  near an apex shrinks it to its distance.
- Fix pass 2 (`833da0303c`) brackets the decision. The wedge is read at
  hi, the spline arm taken as the reach. Transverse also needs
  `sin θ · lo` decided, and anything else escalates at the arm. So a
  lower bound's slack costs an escalation, never a class. The
  orchestrator re-ran the seam rows at three ε, and the "wedge at lo"
  mutation reds both ported counterexamples.

**Lily wall 8:** the rim reads Transverse, decided at lo. She stops at
the rim's certification, whose cause moves with ε:
- at 1e-9 and 1e-12, `PlaneNurbs Limb ImageMiss`;
- at 1e-6, `PlaneNurbsHullValue` (the sweep row) or the pair's
  transversality (the tour).
That is SSIEDGE's `plane-nurbs-certificate-bound-does-not-refine-with-eps`,
and it is lily's next stop.

Filed by the lane:
- `the-chart-curvature-bound-over-reads-a-flat-chart-at-uneven-speed`
- `the-seams-chart-arm-builds-every-cell-of-the-chart-per-read`
- `a-smooth-seam-between-spline-walls-has-no-second-order-reading`
- `the-shared-rim-routing-exempts-a-spline-face-by-kind`
- `a-seam-on-a-creased-spline-chart-reads-no-arm`

**The at-rest main red.** During the fix passes, demo-tour's chain
gallery read 10 at-rest findings against its pin of 196. That was
PR 5853's change: its CI skipped demos, and main's push CI runs none.
The orchestrator reproduced it on main at `2d0d7307`, and the lane filed
it as `atrest/main-red-the-gallery-chain-pins-196-at-rest-findings-after-pr-5853`.
Main re-pinned the chain at `0f4502051b`, so the row is ATREST's to
close.

**Outside SPLICE's ground:** the lane added a new curve-pair
touch-window fuzz seed (`0xdcf91059414eafd4`) to CPAIR's open row
`a-touch-window-fuzz-seed-contradicts-the-dense-distance-at-1e-12`. It
turned up in the lane's slow sets.

## 2026-10-28 — the rim's exact image dispatched

Lily wall 8's next stop is the rim's certification. `nurbs_pair_limbs`
reads each chart's degree-1 image fitted through feet, though the rim is
an exact `IsoArc` row of each wall. Filed as
`a-rim-between-two-spline-walls-is-certified-against-a-fitted-image-not-its-exact-one`
(P0, lily's blocker), and dispatched on `splice/rim-exact-image`.
- The precedent is `plane_nurbs_incidence`'s `exact_arc_rim` arm, so
  this is the same arm on the NURBS-pair lane, not a design fork.
- SSIEDGE's fixed-schedule design row stays open for edges with no
  exact image.
- The ground is shared with `isotail`, `select` (edge_nurbs.rs,
  certify.rs), `ssiedge`/`ssiarith`/`ssimarch` (ssi/certify.rs) and
  `pcert`/`pctail` (pcurve_cache.rs). All of them are ready with no live
  lane, so the seam is announced on the PR.
- Letter H (a certificate's soundness), so a concurrent pair.
- The brief binds the full slow sets of geom-brep, topo and sweep, plus
  demo-tour's three ε rows, which CI does not run (lesson from PR 5868).

## 2026-10-28 — PR 5907 (the rim's exact image) merges; lily reaches limb 3

Letter H, a concurrent pair frozen at `c40a01aa44`. Both reviewers:
APPROVE-WITH-FIXES, no MAJOR, so nothing is tallied (row `PR-5907`).
Both re-derived the mixed certificate's containment and found it sound,
and both found that the fallback launders nothing.

The reviewers disagreed on a fact: does a rim interior to both charts
certify at limb 3? The lane settled it by measurement. Limb 3's
`TubeNotOneArc{Undecided}` is decided by where the carrier lies against
the domain-cut box, in two shapes:
1. an arc along a chart's boundary row;
2. a carrier ending on both charts' domain sides.
Span, ε and the sub-arc count only decide whether the carrier reaches
limb 3 at all.

**Lily wall 8:** limbs 1–2 now pass on the exact images, so she reaches
limb 3. She has both shapes, and shape 2 (her end on a corner of both
charts) fires first.
- Shape 1 is `ssiedge/a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary`,
  re-derived in this PR.
- Shape 2 overlaps `nurbs/a-pair-walk-end-at-a-domain-corner-refuses-undecided`,
  a P4 that says it has no consumer. Lily is one.
- Both stand between lily and limb 3. The routing is the orchestrator's
  next step.

Filed by the lane:
- `ssiedge/a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`
  (P1): undecided is read as decided. This is lily's tour stop at default ε.
- `splice/lily-wall-8-at-1e-6-reads-the-rims-crossing-angle-in-band` (P1).
- `issues/main-red-two-tori-subtract-refuses-on-tangent-carriers-not-on-no-section-classification`.
  SECT bisected it to its own PR 5869 (not 5886) and is fixing it on
  `sect/two-tori-subtract-red`. Its PR moves the row into `work/sect/`.

The lane also gave both lanes one `ArcRimRefusal`, behind one mapping
door. The orchestrator re-ran the arc-rim, any-carrier and on-pair rows
at three ε, and the exact-never-used mutation reds 5 of 6 rows.

## 2026-10-28 — limb 3's two shapes claimed; a design fork weighed

Lily's next stop is limb 3's one-arc walk (PR 5907's log entry). Its
two rows move into SPLICE:
- `ssiedge/…a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary`
  (P0). SSIEDGE is ready with no live lane.
- `nurbs/…a-pair-walk-end-at-a-domain-corner-refuses-undecided`. It is
  re-banded P4 → P0, because a blocker inherits the band of what waits
  on it, and lily is the consumer the row said did not exist.

These are moves with no design implication (CLAUDE.md), so they are
done and logged.

How to read a solution set that runs along a cut box's face, or ends
on two faces at once, is a design fork. Candidates include a box
search over the charts' extension, an edge reading, or the topology
the operands already state. One Opus and one Fable designer weigh it
under `docs/DESIGN-FORK-PROTOCOL.md`, blinded (byte 123) on
`analysis/design-fork/limb-three-boundary`. No lane is dispatched
until they are reconciled.

## 2026-10-28 — PR 5938 (the tube's side tripwire) merges

A single FULL review: APPROVE-WITH-FIXES, with no MAJOR (row `PR-5938`).
The two-chart tube now names its `Undecided` as `AlongSide` or
`EndOnSides`, as a rename of a failed walk only. The reviewer's probes
up to ε/4 inside the row never reached an `Ok`. The single-chart twin
stays `Undecided`: past PR 4012's side arm, its in-band readings are
indeterminate.

Lily's sweep row pins `TubeNotOneArc { AlongSide }`. The structural
rim (PR 5959, in flight) is what moves her past it. With limb 3 stubbed
she stops at the interior-loop guard, and the first pair it refuses is
Plane × NURBS (GERMTAIL's `nurbs-plane-section-has-no-component-arm`,
P3), before the NURBS × NURBS arm
(`no-certificate-excludes-a-closed-loop-interior-to-two-spline-faces`,
P1, filed here). Both are routed once the structural rim lands.
## 2026-10-28 — limb 3's fork reconciled; to Ev

Three rounds. The designers converged:
- lily's rim is a structural selector under D2 (PR 5216), owing no
  limb 3;
- the boolean's `describe_edges` must recover the selector, not map
  `Transverse` to a witness;
- a carrier along a domain side refuses by name.

The ratified-text change goes to Ev as an `[ev]` PR. C1/C2's limb-3
wording (PR 5652, 2026-10-25) is later than D2's ruling (PR 5216,
2026-10-16), so the two conflict in letter. Both designers recommend
that C2 open on a witness-selected carrier.

The near-rim exclusion belongs to the boolean's interior-loop guard. It
has no NURBS×NURBS arm and refuses spline pairs. SPLICE files that row.

SELECT owns the selector type (unit 1) and import's recovery (unit 6).
The boolean-recovery unit is in no program's list yet. SPLICE takes it
once Ev rules, and asks SELECT's blessing on the PR.

## 2026-10-28 — Ev approves the limb-3 re-wording (PR 5933)

Ev: "nice catch, sounds good!". C2 now opens on a witness-selected
carrier, and a structural selector is certified per surface, owing no
limb 3. Fork-log row 208 is completed: B's first recommendation, as
converged. Next is the boundary-row recovery in the boolean's
`describe_edges` and the split's `finish`, which SPLICE takes.

## 2026-10-28 — lily's next stop filed on SELECT; the tori red closes

`select/the-boolean-recovers-no-structural-selector-for-a-rim-known-in-advance`
is filed at P0. It needs SELECT's unit 1, the selector type, and SELECT
has nothing dispatched. Ev was asked whether to start a SELECT
orchestrator or have SPLICE take the units. SECT fixed the tori main
red in PR 5925, so its issue file is closed.

## 2026-10-28 — SPLICE takes the structural selector's lily slice

Ev declined a SELECT orchestrator, since SELECT has one P0 and no P1:
"you can take it yourself if you like".
- `select/the-boolean-recovers-no-structural-selector-for-a-rim-known-in-advance`
  moves to SPLICE (P0).
- SPLICE builds the slice of SELECT's unit 1 (the selector type, with
  per-surface certification) that it needs: the boundary-row structural
  selector and the boolean's recovery.
- SELECT's umbrella row
  (`onpair-has-no-incidence-lane-on-a-spline-adjacent-pair`) and its
  other units stay SELECT's.

Dispatched on `splice/structural-rim`. Letter H (a type every two-surface
edge reads), so a concurrent pair.
## 2026-10-28 — SPLICE splits along its seams

The load was 91/30. Ev asked whether to split the track, keeping in
SPLICE the threads its orchestrator should continue. It split four ways,
by mechanism, with the rows moved by `git mv`, ids kept and a dated
Moved note on each:
- **SPLICE** (20/30 plus the structural-rim row in flight): lily wall
  8's path. The limb-3 rows, lily at 1e-6, the census main red.
- **SPLICECARRIER** (20/30, 5 rows): a NURBS carrier has no parameter
  inverse. The join, the split parameter (teapot wall 3), the two flush
  readings, the touch floor.
- **SPLICEFACE** (26/30, 10 rows): a spline face read on its own sheet.
  End placement, a foot no one placed, closed seams and poles, creases
  (klein wall 3's G1 joint), the curved-face dispatch, the zero-speed
  projection, the held pierce.
- **SPLICESEAM** (25/30, 13 rows): the seam reader's residue after PR
  5868, and the doors that still read a spline by kind.
The three new tracks are `ready`, with no orchestrator.

## 2026-10-29 — two main reds filed on their owners (the face_normal fold census)

PR 5959's lane found topo's slow-set row
`face_normal::tests::no_source_file_folds_the_bit_by_hand` red on
main, and the orchestrator reproduced it there. It has six hand folds
of a face's sense bit, from two sources. Filed on their owners:
`tess/main-red-trimmed-rs-folds-the-face-sense-by-hand` (PR 5920) and
`clear/main-red-injective-rs-folds-the-face-sense-by-hand` (PR 5955).

## 2026-10-29 — PR 5959 merges: the structural rim; lily stops at a tangent rim

PR 5959 adds D2's selector to `Intersection`, with one structural form,
a shared row, certified per wall with no limb 3. The boolean recovers
it for a rim that is a domain-side row of two spline walls. It had a
concurrent review pair (letter H), three fix passes and two single
re-reviews; the row is `docs/dual-review-log/rows/PR-5959.md`.
- **Pair, bilateral MAJOR:** the walls' crossing was read at the 7
  CERT feet only, so walls tangent between feet certified.
- **Re-review 1, MAJOR:** the whole-row cover's 1-ulp nudge skipped a
  tangency on a chart far from 0.
- **Re-review 2:** APPROVE-WITH-FIXES.

The whole-row bound found lily's walls tangent at two points of one
rim (u ≈ 0.3024 and 0.6977), confirmed independently by sampling the
walls' derivatives. Lily wall 8 now refuses at the rim at every ε and
never reaches the interior-loop guard. The guard's spline arms went to
a design fork. Its `[ev]` PR 5990 also asks Ev what SPLICE's witness
becomes.

Filed: `doors-carrying-a-shared-row-have-no-row-at-rest` (P2) and
`no-row-certifies-a-shared-row-at-interval` (P3).

## 2026-10-29 — PR 6040 merges: the two geom-core census reds

Review tier: a single FULL review, because the unit fixed soundness
reads. The review (frozen at 889bc2da) was APPROVE-WITH-FIXES with no
MAJOR.
- Five reads are fixed: `spline_face` `Path::at`/`tangent`,
  `offset_meters::cell_distance`, `limb2_offset_sup`,
  `blossom::whole_bezier_span` and `enclose::first_order_continuous_in`.
  Each fixed read has a row that reds when its fix is reverted.
- `four::along_side` now asks `is_certified`. The reviewer showed its
  "renames only" disposition was untrue: it could move an `Undecided`
  refusal to `AlongSide`.
- `chart_arm` refuses a non-finite `p`. A NaN `p` used to answer
  `Some(reach)`.
- One plant for a refused point bracket,
  `geom_core::test_support::refused_point`.
- `clearance.rs` and `injective.rs` are pinned at main's counts. Their
  unsound reads are filed on CLEAR, each with its line:
  `clear/clearance-lifts-trv-brackets-and-reads-their-ends` (P1).

I read the fix pass myself, with no re-review.
## 2026-10-29 — PR 5990 merges: the guard's spline arms, and `[one-way.readings]` re-phrased

Ev approved the design for the interior-loop guard's spline arms, and
ratified the W5 stage after a probe settled the factual crux.
`[one-way.readings]` is re-phrased so that stages always run together
may jointly prove one rule (fork row 217). Ev also approved re-spelling
lily's leaf as one loft, with a stem graft as the new wall 8, now in
flight.
- Filed `w5-loop-free-stage-before-the-plane-nurbs-whole-reading` (P1),
  to be built after PR 6026.
- Re-banded P0 → P3: `a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary`
  and `a-pair-walk-end-at-a-domain-corner-refuses-undecided`. Neither
  has a consumer.

## 2026-10-29 — PR 6042 merges: lily's leaf is one loft, and wall 8 is the leaf grafted onto the stem

Ev approved this change on PR 5990, question 3. Review tier: a single
STYLE review (a scene change, re-baselines and tracker re-points),
APPROVE-WITH-FIXES. I read the fix pass myself.
- The long leaf is one loft. It is authored from a root on the lower
  stem's axis: the sheath curls out of the stem, and the blade arches
  over from where the sheath ends.
- Wall 8 unions the stem and the leaf as they are authored, and they
  cross transversally. It refuses `EdgeCarrierUnsupported
  { CurvedCrossing }` (a leaf NURBS seam against the stem's torus) at
  1e-9 and 1e-6. At 1e-12 the stem's frontier stands it down.
- SPLICE claims lily's next stop from SPLICEFACE:
  `a-spline-span-against-a-curved-face-is-not-dispatched-to-the-composite`.
  Behind it is the NURBS × torus section, filed on SECTARMS.
- The old two-loft graft stays as the sweep row's witness that a rim
  tangent at two points refuses.
- The two SPLICECARRIER flush rows go back from P1 to P3: no live
  consumer remains.

## 2026-10-30 — the curved lane reads a spline span (branch `splice/spline-span-curved-crossing`)

- Closed `a-spline-span-against-a-curved-face-is-not-dispatched-to-the-composite`.
  The curved lane now dispatches a spline span to the ring composite
  against a cylinder, cone, sphere or torus. Two of the three owed
  items are built: the chart frame is formed in certification
  arithmetic, and an unsettled count goes through
  `carrier_touch::off_face` on both lanes, which now reads a plane. The
  third, the divisor's region, rests on a gradient premise that does
  not hold, because the divisor is a factor of the form at each point.
  A row now pins that.
- Lily wall 8 re-pinned at 1e-9 and 1e-6 on `CurvedBooleanUnsupported
  { operand: B, kind: Nurbs }` from the vertex-on-face pass. Filed
  `a-vertex-piercing-a-spline-face-reads-no-outward-normal` (P1).
- 2026-10-31 — (SECTARMS orchestrator) **Coupling note.** `[ev]` PR 6121 (SECTARMS's P0) proposes one section arm for a NURBS face against any implicit surface, `φ = f∘S` over the knot rectangle. It generalises the `(Plane, Nurbs)` arm PR 6026 is adding to `pair_section`, and it proposes building `w5-loop-free-stage-before-the-plane-nurbs-whole-reading` as the plane instance of one pre-march regularity sweep, keeping the ratified home and order (fork row 223). Nothing is asked of 6026. If Ev approves, the W5 row's shape may move: please read 6121 before building W5.
- 2026-10-31 — (SECTARMS orchestrator) **Coupling note on PR 6026.** SECTARMS's cylinder × cylinder unit (branch `sectarms/cylinder-pair-on-the-value`, stage 1) lands the component-with-ends type the approved designs share (forks 224 and 226): `ComponentShape::Open { ends }` carrying the rims reached per operand (`[ChartReach; 2]`, your shape), a cut end and node ids. It is meant to subsume 6026's `Open { reaches }`, so 6026's three construction sites and its W1′ reader become one-line rewrites. The unit also adds a region to `pair_section`'s inputs, where 6026 adds a march door (`pair_section_with`). One combined door struct would avoid two signature changes. Is that agreeable? If SPLICE prefers to land 6026 first, say so on SECTARMS's log and the unit will adopt 6026's shape instead.
- 2026-10-31 — **Seam (CARVE):** `a-span-ending-on-a-faces-rim-has-no-sector-clearance` is open again: its trigger, `a-half-turn-spine-sweeps-only-off-its-exact-tangents`, closed with PR 6138. The klein loop now sweeps its exact spine with no cap tilt, so re-measure its line's end against the rim. (CARVE orchestrator)
- 2026-10-31 — **The curved lane reads a spline span through the ring composite** (PR 6136, closing `a-spline-span-against-a-curved-face-is-not-dispatched-to-the-composite`). Review tier: single FULL. The span against a cylinder, cone, sphere or torus face was correctness-bearing: the divisor's lean, the far nappe, covers.
  - **Review** (frozen at `f6058492`): APPROVE-WITH-FIXES, no MAJOR. Owed item (c), the divisor as a pointwise factor, holds on all four kinds. The reviewer's three rows are on `splice/review-6136` @ `3737cea9`, merged into the branch.
  - **Adjudicated: fixed.**
    - Three guarantees no row could red: the meter's direction, the covered touch deferred, an end on the unadmitted side.
    - The `projected.rs` divisor docs, which stated the inequality backwards: now |f| ≤ d·divisor.
    - Degenerate geometry (`CompositeRefusal::FaceDegenerate`), typed `InvalidInput`, not a kernel invariant.
    - The tightened lily pin, traced at both ε.
    - The stale parity-guard note and the vestigial binding.
  - **Class: two copies of one policy had drifted** (Q1, sure). The nappe and trim policy now has one home (`place_crossing`): below the own nappe is `Unplaced`, the gap is `NappeGap` escalated located. The spline copy had sent the gap to the frontier. The composite refusal's typing also has one home (`composite_count`, `Counted`).
  - **The lane's calls, taken:** `Counted` as an enum; `off_face`'s reach as `Reach { Bounded, Unbounded }`; the bounds-allowlist claim verified (10 → 11).
  - **Filed:** `the-cone-nappe-gap-arm-has-no-reaching-row` (P3). Its arm has no reaching fixture: the root doors and the composite refuse first.
  - **Weights** are positive by construction (`NurbsCurve3::new`), as the hull argument needs.
  - **Lily wall 8's next stop:** `vtxfac::classify_vertex_on_face` (`a-vertex-piercing-a-spline-face-reads-no-outward-normal`, P1). It is being built on `splice/vertex-on-spline-face`, with the normal read at the sweep's own certified chart point. Its second-sheet question was ruled the placement read's gap and filed separately; no partial check is built.

## 2026-10-31 — PR 6026 merges: the interior-loop guard reads a NURBS face against a plane

Review tier: a concurrent pair (letter H: a new arm of the interior-loop
guard), then one re-review. I read the final pass myself. The review-log
row is `docs/dual-review-log/rows/PR-6026.md`.
- **W1′ (a component reaching its chart's boundary clears)** is now
  checked per face. A side clears only if its channel does not close and
  it is not collapsed (`chart_side_bounds`). R1 had raised it as a MAJOR
  by inspection; it is now closed.
- **The witness's pad** is a certified bracket on the wall, inside the
  branch's own tube window. It scales with ε and is tight (1–1.25× the
  true distance).
- **The pivot's f64 shift** is charged to the band.
- **The demo-tour reds** at 1e-6 (chaintol) and 1e-12 (the stem's torus
  KernelLimit) are identical at base and head, so they are not this PR's.

Next: `w5-loop-free-stage-before-the-plane-nurbs-whole-reading`. Read
SECTARMS's `[ev]` PR 6121 first: it may make W5 the plane instance of a
general regularity sweep. SECTARMS's cylinder × cylinder unit adopts
6026's shapes.
- 2026-10-31 — **A span ending tangent on a face's rim is cleared by its sector departure** (PR 6157, closing `a-span-ending-on-a-faces-rim-has-no-sector-clearance`, released by CARVE's PR 6138). Review tier: single FULL (a departure leaning the wrong way clears a crossing).
  - **Phase 0** gave a witness at all three ε. Klein wall 3's neck seam line starts at a rim vertex. The boundary pass reads it `Hit::End`, and `isolate` then refused, because the end sits on the arc-joint crease.
  - **Built:** `Pair::sector`. An end on a chart's domain edge is read over a one-sided state box, by mean value with the partials hulled over the window: the Clarke hull, valid across a C0 crease. The face's inward departure is weighed against the line's departure.
  - **Review** (frozen at `a081c2eb`): APPROVE-WITH-FIXES, no MAJOR. The algebra holds, and so do the crease hull and the signs in all 8 orientations. A strictly one-sided derivative window would be unsound, and the code does not use one.
    - γ (the rim's lean) was unpinned. The reviewer's bending row reds under γ=0, so γ is load-bearing. Near the walk's floor scale the row accepts only a refusal, never a clear.
  - **Class, a third time today: a demo pin loose enough that the stop moves unseen.** Klein's `|dir.x| > 0.1` admitted at least 4 edges. It is now pinned by the edge's endpoints and the face's crease geometry. (The same shape as 6136's lily pin and 6152's S11.)
  - **Fixed:**
    - the shared `mag`, `midpoint` and `dot` replace the local copies;
    - the redundant arguments are dropped;
    - the foot is read once;
    - a miss continues the ladder;
    - a `|g|` prefilter runs before any `deriv_box`;
    - the docs say the reach past an end is conditional.
  - **Filed:** `an-end-on-a-rim-inside-its-carrier-reads-no-sector` (P2), for the composite, the analytic root doors and trimmed rims. `ssi/four.rs` `EndOnSides` is the same class; its evidence was added to `a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary` rather than filed twice.
  - **Klein's next stop:** edge 4v1, the flare cone seam, crosses the loop's half tube on its u=½ double knot. CARVE owes it (`carvetail/the-skin-cuts-an-arc-wall-at-each-sub-arc-joint`), and the evidence is added there.
- 2026-10-31 — **A vertex piercing a spline face reads the face's outward normal** (PR 6152, closing `a-vertex-piercing-a-spline-face-reads-no-outward-normal`). Review tier: single FULL (the face sense, creases and sheets were at stake).
  - **Fork on the second sheet, ruled by the orchestrator** (no ratified text moves). The normal is read at the chart point the sweep itself certified: `ChartMeeting.uv`, or `spline_region::read`'s In point, carried in `ContactAcc::charts`. It is never a projection foot.
    - A second in-trim foot within the band is the placement read's own gap: `spline_region::read` returns the first foot it finds. It is filed as `spliceface/the-spline-placement-read-certifies-no-second-in-trim-foot` (P3, H), and cited at the site.
    - Rejected: a partial check here, which would be a second, weaker predicate for the same fact (`[one-way.readings]`), and an embedding-beyond-band ruling nobody asked for.
  - **Review** (frozen at `f2681f2c`): APPROVE-WITH-FIXES. The door, the gate, the sense path and the lever are sound.
  - **MAJOR, coverage:** no kernel row read the sweep's carriage of the chart point. One source was read by nothing at all, and lily wall 8, the only guard, runs nightly only. Fixed: one kernel row per source, each red when its source drops the chart.
  - **Class: a demo-only guard on a per-PR-gated change is no per-PR guard.** The same shape again: demo pins loose enough that a stop moves unseen (this PR's S11, 6136's lily pin, 6157's klein pin).
  - **Fixed:**
    - The lever's refusal near a crease is now its own `PierceLeverUnread { cause }`. The patch bound's over-refusal of an integral chart with any crease is filed as `encl/the-patch-bound-refuses-an-integral-chart-with-a-crease-anywhere` (P3).
    - **Class:** `face_normal.rs` was exempt from the hand-fold lint, so every door added there went unguarded. The exemption is narrowed to its tests.
    - The door names a stale face, a non-spline carrier and a placeholder chart, rather than one `Ok(None)`.
    - The crease reading is kept.
    - There is one chart-point normal door, `geom_brep::chart_point_normal`, which `dihedral_side` now reads too.
    - There is one placement door.
    - The Approx text now says what is true.
  - **The lane's calls, taken:** S6 (newtype) and S7 (comparing two uvs) were not done; S7 would be the forbidden weaker predicate.
  - **Lily wall 8's next stop:** `Euler(PcurveMint { face 3v1, SplineChart })` at 1e-9 and 1e-6, `vtxfac::ring_vertex_in`. It is filed as `a-pierce-of-a-spline-face-cannot-mint-its-ring-vertex` (P1, M).
  - **Main reds** found on the way: six editor-core interval rows, hidden by the nightly's cancelled full suite. Filed on GREEN (PR 6156).
- 2026-10-31 — **W5: the plane × spline pose's loop-free sweep, read by the interior-loop guard** (PR 6150, closing `w5-loop-free-stage-before-the-plane-nurbs-whole-reading`). Built per `[ev]` PR 6121 as the plane instance of C5's pose classification: hull, boundary pass, regularity sweep. Review tier: single FULL, then a re-review (a bound leaning the wrong way would clear a real loop).
  - **The lane corrected the brief.** "Every cell excluded or regular ⇒ loop-free" is unsound, because an excluded cell can hold the very extremum a loop encloses. The sweep therefore also requires every non-regular cell to be joined to the rectangle's boundary through cells excluded on the same side. It declines on any interior crease.
  - **First review** (frozen at `5e0132e8`): NOT-MERGEABLE-AS-IS. Two MAJORs, demonstrated, with one root: the guard read the sweep before C5's stage-1 coincidence call and stage-2 boundary pass.
    - A wall within the band everywhere cleared.
    - A boundary graze cleared.
    - Main refuses both as tangent.
  - **Class: a stage built in front of the ratified stages skips their decisions.** Any later stage-3 build, such as SECTARMS's NURBS × implicit arm, runs the hull and the pass first.
  - **Fixed, in the ratified order:**
    - the hull decides apart, coincident (a D10 record) or in band;
    - a door refuses a collapsed side not decided clear over its whole row;
    - C3's own pass runs once, before the sweep, and is carried to the whole reading;
    - the sweep runs on the one shared cell recursion (`SweepDuty::Regular`), its decisions named through `k_stats`, with a union-find join.
  - **Under the ratified order:** exact grazes refuse by name, and at 1e-6 sides lying in the plane read as coincident. That is the ratified order working, not a regression.
  - **Re-review** (frozen at `7eed17a4`): APPROVE-WITH-FIXES, no MAJOR.
    - Regularity holds under the levered slope: inflating the lever 10⁶× moves no loop row.
    - The sweep alone would read a long thin in-band wall as loop-free; the guarantee lives in the hull and the pass, and an asserting row pins it.
  - **The last pass:**
    - the door decides clearance over every row point, through one collapsed-side reading;
    - `Reached` cannot be empty;
    - `CoincidentSurfaces` maps in one place;
    - poison refuses at the hull whether or not a lane is handed in;
    - probes are moved off the hull thresholds;
    - `Want::Far` is pinned per ε.
  - **Accepted, not done:** the hull's heights stay in the scalar's own arithmetic, certified at `Interval`, as every analytic pose margin is. Requiring certified bounds would ripple through the generic boolean, to `Dual`, which has none.
  - **Filed:** `the-plane-spline-sweep-declines-a-loop-free-dome-beside-a-saddle` (P3, completeness). Krawczyk and Hessian isolation at `Declined::Floor` is SECTARMS's completion.
  - **Found on the way:**
    - `holds_the_ssi_lane` compared neither of two fn-pointer fields, a gap latent on main and hidden by a type alias; fixed.
    - A first review session stalled at clone, because a short SHA as `source_revision` fails with `ref_not_found` and surfaces no error. Every dispatch now passes the full SHA.
  - **Timings:** the classification costs 8–90 ms a pair. The whole readings it skips run 0.2 s for lily's caps, and for the blade cuts 1.7–8 s at 1e-9, 0.3–1.8 s at 1e-6 and 7–36 s at 1e-12.
- 2026-10-31 — **A pierce of a spline face mints its ring vertex** (PR 6166, closing `a-pierce-of-a-spline-face-cannot-mint-its-ring-vertex`; lily wall 8's next stop). Review tier: single FULL.
  - **Phase 0** mapped four answers:
    - (a) a chord-free primitive: an eleventh operator;
    - (b) deferring the face's rows: the face goes rowless mid-pipeline, so the trim reads go blind;
    - (d) the fitted lane: the chord is off the sheet, so it cannot certify;
    - (a′) a door that runs `mev` then `kemr` with the chord's rows never minted.
  - **Orchestrator's constraint on (a′):** `[topology.operators]` is a closed set of ten, so the door must be a composition of the existing `mev` and `kemr` (preconditions, deltas in order, minting order), with only the row plan done once (C4). A door with its own mutation would need Ev. It is documented "not an Euler operator", as `ring_move` is.
  - **Review** (frozen at `bc8e8732`): APPROVE-WITH-FIXES.
    - The door IS a composition: the Body Debug is byte-equal to `mev` then `kemr`, slot versions and free heads included.
    - MAJOR: nothing pinned it. A mutant mutating on its own passed every PR row and the net-delta postcondition, and its returned keys were equal. The reviewer's whole-arena equivalence rows now pin it.
  - **Class: a "composition of existing operators" claim needs a whole-arena equivalence row; a comparison of keys misses it.**
  - **Fixed:**
    - one `mev_fan_gate` shared by the fan `mev` and the door, where there had been a hand copy;
    - per-step delta asserts, replacing a hand-written net literal;
    - the door is listed in euler.rs's module header;
    - lily wall 8's pin names both faces by identity (the class from 6136, 6152 and 6157 again).
  - **Unified:** spline faces had gone through the door while analytic faces stayed on the chord, because `chord_join::join_lone_ring`'s keys-only `kfmrh` relied on the chord's site mint clearing an analytic face. That door now takes `kfmrh_minting`, and every chart goes through `ring_vertex`, so a curved analytic face keeps its rows as found. The P3 filed for it is closed here.
  - **Lily wall 8's next stop:** at 1e-9 and 1e-6, `GermSectionSpiric`, plane × torus (the stem's torus wall against the leaf's lower cap), at `join::frame_refusal`. Covered by `sectsite/c5-plane-torus-cone-cylinder-arms`, with the evidence added there.
  - **Filed:**
    - `sectarms/a-nurbs-wall-against-a-plane-has-no-germ-frame` (P2), the lens-wall kernel row's stop;
    - `cleave/a-fate-cut-into-a-complete-spline-face-refuses-spline-chart` (P2).
- 2026-11-01 — **The interior-loop guard reads two spline faces through the pair lane's whole reading** (PR 6171, closing `no-certificate-excludes-a-closed-loop-interior-to-two-spline-faces`, with SSIEDGE's `the-nurbs-pair-boundary-pass-reports-no-side-or-corner-region` claimed and closed). The design is `[ev]` PR 5990's (fork row 217). Review tier: DUAL, letter H, concurrent pair (row `PR-6171`).
  - **Phase 0:** the pair lane's Side and Corner hand-in was ratified in C3 but never built, so this unit built it on SSI ground. The topo side recovers shared rows through `side_row_certifies`, factored out of `IntersectionDraft::shared_row` so that the guard and the seam read one test, and shared corners through a named `decide_magnitude`.
  - **Dispatch slip:** the first dual dispatch, at 01:15Z, was withdrawn about a minute in, because the lane had read my 19:22Z phase-0 additions only about 6 h late, and a push was pending. **Class (friction):** a lane's inbox can lag behind a long build by hours. Before freezing a head for review, have the lane confirm it has read every message since its last report.
  - **The pair** (frozen at `6ea83b58`): both APPROVE-WITH-FIXES, no MAJOR. Every class-a attack refused rather than cleared, at all three ε.
    - Bilateral headline: no row guarded the cover's zero-free proof. Each reviewer had a surviving mutant.
    - Unilateral (R1): `four::covered` was unbounded in total work (a stall of over 20 min under a mutant), and the corner prose overclaimed.
    - Tally 0.
  - **The corner and side prose went to Ev:** `[ev]` PR 6188. Ev asked whether the weaker claim is a problem. The answer: not for soundness, since the guard needs only "no loop hides in the cell or cover", and a gap costs a refusal at worst; the text matters to builders who would rely on it. Ev approved ("the re-wording sounds good!"), merged `a3b01e33`.
  - **Fix pass** (`99d18281`): a claim-1 row red under both mutants; `covered` given a total budget; one refusal classification with incapacity named apart from tangency; one row-piece reader; one `KnownPair`; known rows taken at construction; the guard refuses a held spline pair; an NN pole row.
  - **Main reds found on the way**, all already filed:
    - `quad/lofted-concave-prism-pad-pin-moved-at-1e-6`;
    - SPLICESEAM's 1e-12 lofted-cylinder pin, which now passes (evidence added there);
    - a 1e-12 fuzz seed of `ssi::certify` torus limb 2, reproduced on main and added to `ssiarith/a-torus-limb-twos-sampled-residual-overshoots-its-span-bound-by-rounding`.
  - **Filed:** `the-interior-loop-guard-has-no-spline-by-curved-analytic-arm`.
- 2026-11-01 — **Sitting handed back: SPLICE's P0 and P1 rows are done** (program `ready`). Merged this sitting:
  - 6026: the plane × spline guard arm;
  - 6136: a spline span read through the ring composite;
  - 6150: W5, the plane × spline pose's regularity sweep in C5's ratified stage order;
  - 6152: a vertex on a spline face reads its normal;
  - 6157: the rim sector clearance;
  - 6166: the ring-vertex mint as a composition of `mev` and `kemr`, every chart through it;
  - 6171: the NURBS × NURBS guard arm, with the pair lane's Side and Corner hand-in;
  - `[ev]` 6188: C3 Side and Corner wording, approved by Ev;
  - tracker PRs 6146, 6147, 6156 and 6167.
  - **Where the demos stop now:**
    - lily wall 8: a plane × torus spiric germ (`sectsite/c5-plane-torus-cone-cylinder-arms`);
    - klein wall 3: the flare cone seam on the loop tube's u=½ double knot (`carvetail/the-skin-cuts-an-arc-wall-at-each-sub-arc-joint`).
    - Neither is SPLICE ground.
  - **The tail for a successor:**
    - P2: `the-interior-loop-guard-has-no-spline-by-curved-analytic-arm` (H; this pairs with SECTARMS's NURBS × implicit build, so coordinate there first), `an-end-on-a-rim-inside-its-carrier-reads-no-sector`, `doors-carrying-a-shared-row-have-no-row-at-rest`.
    - P3: the rest.
  - **Classes logged this sitting** (in the entries above):
    - a stage built in front of ratified stages skips their decisions;
    - "composition of existing operators" needs a whole-arena equivalence row;
    - a demo-only guard on a per-PR-gated change is no per-PR guard;
    - demo pins loose enough that a stop moves unseen (four times);
    - a loop-free test must account for the extremum's cell.
  - **Friction, the memory candidates for Ev:**
    - a short SHA as a session's `source_revision` fails `ref_not_found` silently;
    - a lane's inbox can lag a long build by hours, so confirm a lane has read every message before freezing for review.
- 2026-11-02 — (tracker sweep) **SPLICECARRIER, SPLICEFACE and SPLICESEAM merged back into SPLICE.** The track budget now counts only the dispatchable P0, P1 and unbanded rows (Ev, in chat, 2026-11-02), so the four tracks of the 2026-10-28 split measured 1, 11, 6 and 7 points, 25 against 30 together. They are one thread with four witnesses: a spline-edged operand entering every boolean. Their 30 rows (5, 11 and 14) moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note. `program.md` keeps SPLICE's prefix and tag, adds the three tracks' paths and charters as threads, and the plan's slate is restated by thread. Their `program.md`, `plan.md` and `log.md` are deleted (`docs/doc-ledger/splice-successors-merge-back.md`); their logs held only the opening entries. (tracker sweep)
- 2026-11-03 — **Sitting opened** (program `active`, `splice/orchestrator`). All ten P0 and P1 rows dispatched at once, as six lanes, each its own cloud session from main `d1ac6881d4` (this container has 4 vCPU and a one-wide build mutex). Review tiers, called at dispatch:
  - `splice/far-union-volume` takes `main-red-the-lofted-cylinders-far-union-builds-the-wrong-volume-at-1e-6`. Letter M. Single FULL: a wrong answer whose cause is unknown, so believing the fix takes more than reading it.
  - `splice/spline-join` takes `joining-a-spline-carrier-is-unbuilt`. Letter H. DUAL, concurrent pair: it builds a spline carrier's run-on, the mechanism the carrier thread's other rows read. The lane reports a phase 0 (the producer that reaches the door, and the run-on's shape) before it builds.
  - `splice/split-parameter` takes `a-meeting-on-a-spline-boundary-edge-has-no-split-parameter`. Letter M. Single FULL: the parameter is carried, not recomputed, but the split sits under every boundary meeting.
  - `splice/held-pierce` takes `a-spline-wall-cannot-say-whether-it-holds-a-pierce-point`. Letter M. Single FULL. Phase 0 chooses between `pcurves::split_cache` and `pcurves::pcurve_of` for a split edge's rows mid-boolean, and reports before building.
  - `splice/crease-window-bound` takes `a-creased-spline-gets-no-second-order-clearing`. Letter M. DUAL, drawn: byte 17, 17 mod 3 = 2, so SEQUENTIAL. A bound that leans the wrong way clears a real touch.
  - `splice/kind-reads` takes the five E rows as one bundle: `a-spline-rider-reads-as-lying-in-no-plane-face`, `section-area-skips-a-spiric-or-nurbs-section-edge`, `split-section-boundary-curved-arm-untested-past-the-edge-gate`, `the-curved-arm-reads-a-spline-faces-side-through-the-dihedral-side-door` and `main-red-certified-endpoint-census-drifted-in-geom-brep-after-6171`. Single FULL: the curved arm's side door is new incidence in the sweep, so the bundle is not style-only.
  - **Coupling inside the slate:** `split-parameter` and `kind-reads` both edit `topo::boolean::reduce` (the point split and `curved_face_arm`: different functions, independent). `spline-join` and `split-parameter` both stand where the carrier has no parameter inverse; the split carries its meeting's parameter and asks the carrier for none, so neither waits on the other. Each brief names its siblings.
  - **Coupling outside it:** open PRs on shared ground are SECTARMS 6412 and 6405 (NURBS × implicit, `geom-brep`'s section arms) and ONEHOME 6371 (the finished-body constructor at every door). Lanes merge main whenever it moves.
  - **Lane sessions** (briefs on the never-merged `splice/briefs` branch, `briefs-1103/`, at `775995c2`): `far-union-volume` `session_013QoYWVNJT5aTjLGexvXdTF`; `spline-join` `session_013QoYWUjsTYxdx9tQYTyz52`; `split-parameter` `session_013QoYWWbRWy29ip68UMPcVp`; `held-pierce` `session_013QoYWYaHccnvdG5CNNzB8q`; `crease-window-bound` `session_013QoYWV4tTdSw7rPbkyV7rT`; `kind-reads` `session_013QoYWYBygkbMBizHt4Akzq`. The orchestrator is `session_013QoYWWB1aYPFTSw3rVyfKM`.
- 2026-11-03 — **Phase 0 rulings** (07:25Z check-in):
  - `crease-window-bound`: **parked, lane closed**, no review (so no dual-review row; the drawn byte 17 is void). The lane stopped on its own: DESIGN [topology] (`[ev]` PR 5913) leaves no carrier creased at rest, and TESSSIZE's `the-crease-arms-retire-once-no-carrier-carries-a-c0-knot` says to delete crease arms, not generalise them. The row is parked on it, with the lane's measurement. So are this slate's other two crease rows, `a-meeting-on-a-g1-arc-joint-of-a-spline-face-refuses-as-a-crease` (P2) and `a-seam-on-a-creased-spline-chart-reads-no-arm` (P3), which that row names. **Class (dispatch):** I dispatched a row a ratified ruling had already retired; the row itself carried no pointer to the ruling. A dispatch reads `git log -S` on the row's own mechanism in DESIGN.md first.
  - `kind-reads`: row 4 (`the-curved-arm-reads-a-spline-faces-side-through-the-dihedral-side-door`) is overtaken. `curved_face_arm` routes a spline face to `reduce::spline_face`, which reads no parent face's side, and the sheath now stops at the rim certificate (`NotTransverse`). It closes in the lane's PR with that measurement. `dihedral_side` stays, as the door `the-shared-rim-routing-exempts-a-spline-face-by-kind` would read. Rows 1, 2, 3 and 5 build as planned, reusing existing refusal variants where one means the same. The census drift has grown from four files to sixteen.
  - `held-pierce`: the premise was wrong. The rowless half-edges are not split pieces (`split_edge` already restricts rows); they are the sweep's zero-length `MevNull` placeholders, which hold no row by the `pcurves` rule. Ruled: the spline trim skips a placeholder as the analytic reader does, through ONE lift with a scaffolding policy and one placeholder predicate, not a second lift. Past it, the wavy loft stops at `GermFrameUnsupported { Nurbs, Plane }`, which is SECTARMS' `a-nurbs-wall-against-a-plane-has-no-germ-frame` (P2): the reproducer goes there, and the owed end-to-end row travels with it. The `placed: true` half gets a bounded attempt at a reaching input, or a filed row.
  - `spline-join`: no public boolean reaches the door on main. The public producer is `Body::split_edge` then `Body::join_edges` (`join_door_is_whole`). Approved design: the joined edge keeps the kept edge's carrier, and the far parameter is carried from the killed edge when the two carriers are content-equal. There is no re-knotting, no concatenation and no NURBS inverse; a crease at the joint cannot arise (PR 5913). Ruled that the carry is the first rung for EVERY carrier kind, not a NURBS arm, with `param_near` and the period as the fallback for distinct carriers of one locus. A different-carrier spline join stays a typed refusal.
- 2026-11-03 09:12Z — **Two reviews dispatched**, each a single FULL review with its claims on `splice/briefs` (`briefs-1103/review-<pr>.md`):
  - PR 6429 (`far-union-volume`), frozen at `163d03d9dc`, reviewer `session_013QoYWX7M6dgenfwQjjNigK`. The lane's finding is that the far union is built right and the test read it wrong. The 3.24e-5 excess is the lofted operand's own quadrature excess, on its two NURBS walls, inside the walls' certified bracket (±4.16e-3 each at 1e-6). The fix is test-only: each volume band adds both readings' brackets, and both pins come out. The 1e-12 pin of `the-lofted-cylinder-operand-runs-out-of-quadrature-budget-at-1e-12` was already stale on main. The review's main claim to falsify is whether the widened band can still go red on a wrong build, and on a ballooning bracket.
  - PR 6437 (`kind-reads`), frozen at `9816e38269`, reviewer `session_013QoYWX1QfaL1rw1xRtJNsJ`. Rows 1–3 and 5 are built, reusing `EdgeInFaceGap::Curved` and `RunEdgeCarrierUnsupported` (docs widened). The one new variant is `SplitFinishError::Undescribed`. The split now reads `classify_seam`, from one home in `topo::pcurves`. Row 4 is closed as overtaken. The census drift was 16 files, attributed to CLEAR, SECTARMS, ONEHOME, DOORS, TOUCHREC and SPLICE PRs. Filed: `charttail/cell-region-clear-of-singular-reads-a-spline-chart-as-having-no-singular-point`.
  - **Main reds the kind-reads lane met** in topo's slow set (reproduced on main) are both already filed: `boxes/main-red-the-box-door-inventory-misses-three-edge-cover-readers` and `flush/main-red-a-needle-cavity-12eps-channel-escalates-at-bool-contact-vertex`.
- 2026-11-03 09:40Z — **PR 6437 review** (`session_013QoYWX1QfaL1rw1xRtJNsJ`, frozen at `9816e382`): NOT-MERGEABLE-AS-IS, with two MAJORs, both demonstrated red at all three ε (evidence `splice/review-6437` @ `438b150b`). Rows 2–5 hold.
  - **M2, the root:** `slit`'s new arm read a spline carrier "not on" a surface from one sample off it. That refutes only "the whole carrier lies on it". `holding` asks whether the carrier lies in the face along SOME piece. A degree-1 net lying in x = 0 over half its span read off, and `sectors::closed_reach` turned the refusal it used to give into an `Off` answer.
  - **M1:** `holding` returned "in no face" before any refusal when the edge's ends were not named, even with an edge-on-face record naming the pair.
  - **Fix pass sent:** a certified-off reading over the whole span (an interval residual on the pieces, or the control hull outside the band for a plane), or else unread and refused under a distinct variant; a result type saying on / certified off / unread, in place of a three-meaning `Ok(None)`; style drive-bys; a third sweep pass shaped at wrong-answer arms. The same reviewer reads the fix pass.
  - **Class (logged at adjudication):** a sampled refutation answers a question about the WHOLE of a curve, never about a PART of it. A line or conic cannot lie on a surface along part of its length; a spline can. So every "does it lie in / touch along" reader that was sound for analytic carriers by sampling is unsound for a spline. Sweep: the lane's third pass.
- 2026-11-03 10:07Z — **PR 6429 review** (`session_013QoYWX7M6dgenfwQjjNigK`, frozen at `163d03d9`): APPROVE-WITH-FIXES, no MAJOR (evidence `splice/review-6429` @ `296d5a57`).
  - **The build is confirmed right by execution.** Every operand face reads bit-identical in the union. The fixture's wall is an exact rational cylinder. The midpoint's excess falls as the resolution tightens (3.2e-5 at 1024·ε, 2.5e-8 at 1·ε), so it comes from the reading.
  - **MINOR:** widening the band by the pad lets a cap displaced 500ε through at 1e-6 (mutants M3 and M5 survive there; every ε row kills them at 1e-9). The fix pass tightens the reading to a stated resolution, asserts the pad against the band, and gives "within band plus pad" one test_utils helper (it had three spellings).
  - **Fix pass:** the orchestrator reads it. No re-review.
  - **Class (logged at adjudication):** a red volume row fixed by widening its band by its bracket gets easier as the bracket degrades. The fix is a stated resolution with the pad asserted, never band + pad alone.
- 2026-11-03 10:36Z — **PR 6441 (`split-parameter`) review dispatched**: single FULL, frozen at `309625f4`, reviewer `session_013QoYWXwyZpYo6QXxGy5BgS`. The PR carries the boundary pass's own parameter (`Boundary::Meets.on_edge`) through the pierce to the point split, on any carrier. Teapot wall 3 now passes the split. It stops at `HeldPierceUnbuilt { pierced_kind: Sphere }` at the default ε and 1e-12, which is the `held-pierce` lane's site, and the lane has been told; and at `SplineCrossingUnsettled { why: Floor }` at 1e-6, filed as `teapot-wall-3-at-1e-6-floors-the-meridian-against-a-spout-wall` (P2). Also filed: `a-point-the-pre-pass-places-on-a-spline-boundary-edge-has-no-split-parameter` (P2) and `issues/a-conic-arcs-span-reach-passes-its-whole-turn-lever` (P3, a fuzzer seed red on main). A `[render]` run is owed after review, because the montage caption's refusal text moved.
- 2026-11-03 11:05Z — **PR 6435 (`held-pierce`) review dispatched**: single FULL, frozen at `37e8fec5`, reviewer `session_013QoYWXGdT2dSKo5kikmzqX`. One loop lift with a `Scaffolding` policy, and one `topo::null::is_placeholder`, read by the analytic and spline region readers alike; the spline trim is the one `Skipped` caller.
  - **Two stops move.** The wavy loft ∪ box and the saddle cut by its tangent plane both now stop at `GermFrameUnsupported { Nurbs, Plane }` (SECTARMS).
  - **Teapot wall 3**, on a scratch merge with PR 6441, moves to `GermFrameUnsupported { Sphere, Nurbs }`, SECTARMS' P0 `a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`. Whichever of 6435 and 6441 lands second re-pins `teapot::wall3_pinned`.
  - Filed: `a-spline-wall-holding-a-pierce-point-has-no-operand-that-reaches-it` (P2).
- 2026-11-03 11:26Z — **PR 6429 merged** (`2e1d9ce7`). **PR 6441 review** (`session_013QoYWXwyZpYo6QXxGy5BgS`, frozen at `309625f4`): APPROVE-WITH-FIXES, four MINORs and no MAJOR (evidence `splice/review-6441` @ `1c17acdf`).
  - **The claim that no analytic edge reaches the held branch was false.** The lane's probe covered topo, and the analytic rows live in sweep. The reviewer logged 222 hits there, all inside certification, 18 of them moving a child interval by 1 ulp. The vertex never moved.
  - `held_on`'s same-edge guard survived a mutant, so the fix pass makes it structural: a held parameter carries the key of the edge it was read on.
  - The kernel row could not tell the two parameters apart, so it gets distinct ones.
  - No frame moves, so no `[render]` is owed.
  - **Fix pass:** the orchestrator reads it.
  - **Class (logged at adjudication):** a "no existing input reaches the new branch" measurement must run where the inputs live. Here they were in another crate's tests, which the module doc cited without naming the crate.
- 2026-11-03 11:53Z — **PR 6435 review** (`session_013QoYWXGdT2dSKo5kikmzqX`, frozen at `37e8fec5`): APPROVE-WITH-FIXES, two MINORs (evidence `splice/review-6435` @ `1adb6f28`). The change is correct under every attack, including a placeholder at each joint across a closed chart's seam. The two halves of `is_placeholder` ("the edge is null", "its ends are one point") each survived a mutant, so rows are owed for both.
  - **Ruled (API):** the public `Body::loop_lift` stays strict, because finished bodies hold no null edges and no public caller would ever vary the policy. The `Skipped` lift gets a crate-private door.
  - The skip's exactness rests on the mint's identity joint elements (`euler.rs`), so the docs cite that.
  - **Fix pass:** the orchestrator reads it.
- 2026-11-03 — **PR 6429 merges** (`far-union-volume`), closing `main-red-the-lofted-cylinders-far-union-builds-the-wrong-volume-at-1e-6` and `the-lofted-cylinder-operand-runs-out-of-quadrature-budget-at-1e-12`. The far union was built right. Its test read a quadrature midpoint against a band three orders tighter than the bracket.
  - The first pass widened the band by the bracket. The review let a 500ε cap displacement through that, so the fix pass measures at a stated resolution (1e-6 m) and asserts each bracket within the band. Every survivor dies at every ε; the floor is a 3e-6 m displacement.
  - The orchestrator read the fix pass; there was no re-review. The test-only diff gives `topo::test_support` a `volume_at` and an `assert_volume_near`.
  - The 1e-12 row went from 159 s to 29 s.
  - Filed: `tint/volume-rows-hold-a-midpoint-within-a-band-plus-an-unbounded-pad` (11 sites), plus evidence on `issues/a-tilted-plane-cut-through-a-tube-measures-1e-7-off-the-closed-form`.
  - Main reds the lane met, all already filed: BOXES' inventory, FLUSH's needle cavity, and SPLITDOOR's `the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed`.
- 2026-11-03 — **PR 6441 merges** (`split-parameter`), closing `a-meeting-on-a-spline-boundary-edge-has-no-split-parameter`. The orchestrator read the fix pass; there was no re-review.
  - A held parameter is now a `carrier_cross::Held` minted only by the boundary read, answering only for its own edge; a mismatch at the split refuses `ClassificationInvariant`.
  - The kernel row tells the line's parameter from the arc's.
  - The PR body states the analytic 1-ulp movement.
  - `sheets_part`'s held arm is reached 63 times on analytic rims, and a spline row for it is filed (P3).
  - `teapot::wall3_pinned` derives its corners from the authored stations.
  - No frame moves.
  - Teapot wall 3 passes the split. The `held-pierce` lane re-pins it on its next stop (6441 landed first).
- 2026-11-03 12:14Z — **PR 6434 (`spline-join`) dual review dispatched**: letter H, so a CONCURRENT pair on the frozen head `fd976ed601588ad07e8ea84826f57b32befe04d7`, with an identical brief (`splice/briefs` `briefs-1103/review-6434.md` and `review-common.md`). R1 is `session_013QoYWUqVJ5KZ3vgavTAENm` (evidence `splice/review-6434-r1`); R2 is `session_013QoYWWUaG2SNpMwyoPGr64` (evidence `splice/review-6434-r2`). The protocol is `18e21edce5`. Neither reviewer received a relaxation.
  - **The PR:** a uniform "carried" rung in `edge_join::joined_spec`. A killed edge on a content-equal carrier, at an equal parameter at the vertex, gives the joined far parameter, with no inverse and no period. Period and `param_near` stay as the fallback.
  - **What moved:** a split pair's joined interval is now the parent's exactly. On a spiric that is 1 ulp from `param_near`.
  - **Filed:** `a-spline-join-beside-another-carrier-has-no-far-parameter` (P2, no producer).
  - **Claims the pair carries:** orientation and overlap of the carried interval; the parked tier-3 crease check (`measuredoor/tier-3-…`), which means a creased carrier can still exist at rest today.
- 2026-11-03 13:15Z — **PR 6434 dual review** (frozen at `fd976ed6`; R1 `session_013QoYWUqVJ5KZ3vgavTAENm`, evidence `splice/review-6434-r1` @ `e0e3a9b5`; R2 `session_013QoYWWUaG2SNpMwyoPGr64`, evidence `splice/review-6434-r2` @ `f75cf19e`). Both APPROVE-WITH-FIXES, no MAJOR, so the tally is 0. Neither found a wrong carry, a wrong arc or a weakened certificate. The blinding byte for the coding is 62.
  - **Correspondence pre-note.** Bilateral:
    - the content check is only partly pinned (R1's mutant drops a circle's frame, R2's a net's knots; both survive every row), MINOR for both;
    - `same_carrier` is a hand census hosted in topo, and belongs beside `Curve3` (style);
    - `carried_far`'s doc argues at length (style);
    - non-f64 scalars never carry (NOTE).
  - **Unilateral R1:**
    - the rung's Circle and Ellipse wiring is unpinned, and the "what moved" note was incomplete: on main a split pair joined back off the parent's interval on circles (15/63 fractions) and ellipses (3/63). MINOR, demonstrated by a grid row;
    - the PR's closed fixture carries interior C⁰ knots, against PR 5913 (NOTE, demonstrated);
    - the `join.rs` lead was unscheduled (NOTE).
  - **Unilateral R2:** the rung order is written in three proses; degree is compared on its own track; a closed spline's seam vertex is unreached (style and NOTE).
  - **Tally candidates:** none.
  - **Fix pass:** the union. Carrier content equality moves to `geom`, destructuring every field, with one twin per field. Both reviewers' rows are adopted. A C¹ closed fixture replaces the creased one. The `join.rs` lead gets a row. The orchestrator reads the fix pass.
  - **Class (logged at adjudication):** a content comparison written as a hand list of fields silently ignores a new field, and twins that vary one field per kind cannot catch the omission. The fix is a comparison that destructures every field, homed beside the type.
- 2026-11-03 13:19Z — **A new P0 arrived from main**: `a-spline-face-has-no-subtract-or-intersect-lane` (H). It was filed by the curved-demo-joins bookkeeping session (`work/issues/curved-demo-joins-build.md`), together with a P0 re-band of the split-parameter row as teapot wall 3's blocker. ∖ and ∩ refuse any spline face at the revert roster (`reduce::revert_arm_exists` has no `Nurbs`), and klein wall 4 stops there.
  - **Dispatched** as `splice/nurbs-revert-roster` (`session_013QoYWUJw29zhMKEVRtVAc9`) from main `c89d725d`, with a required phase 0: why the roster exists, a ∖/∩ census over the union's spline fixtures with `Nurbs` admitted, and a staging proposal. Letter H, so DUAL, concurrent pair.
  - **PR 6441's state-sync head conflicted with main** on that re-band, and so got no CI run, silently (the known CONFLICTING-no-run shape). Resolved by keeping both sections. The demo-joins row's lint warning was its cue to re-measure: teapot wall 3's stops are now `HeldPierceUnbuilt` (default, 1e-12) and the 1e-6 bore-wall Floor, which is re-banded P0 as a blocker of that row.
  - Before that, the gate went red on time alone: `viewer sketch_on_face::a_boss_sketched_on_a_side_lands` ran 1.032 s against the fast set's 1.0 s. Filed on TCOST, `a-boss-sketched-on-a-side-runs-at-the-fast-sets-one-second-bound` (P4). The integration cannot re-run jobs (403).
- 2026-11-03 13:50Z — **Friction (logged): the orchestrator's own tracker PR conflicted a unit in its merge window.** PR 6441 was green and ready. Merging tracker PR 6450, which appends to `work/splice/log.md`, made it conflicting on GitHub, whose merge ignores the union driver, and so cost a third full CI run (about 18 min). A unit's state-sync, and its log line, go on only at the merge, and the orchestrator holds its own log-touching tracker PRs while any unit is in its merge window. (PR 6441 also met a 1.03 s timing red and a conflict with another session's re-band today.)
- 2026-11-03 14:10Z — **PR 6441 merged** (`b0164da8`) after its fourth CI run. Teapot wall 3 passes its seam split. The `held-pierce` lane re-pins it on its next stop.
- 2026-11-03 14:38Z — **PR 6437 fix pass in** (head `21dd9210`, CI green). `Placed::{On, Off, Unread}` replaces `Option<bool>`. A spline reads `Off` only by its control hull, and is otherwise unread, refused as a new `EdgeInFaceGap::CarrierUnread`. M1 is fixed, and `closed_reach`'s refusal is restored. The lane kept the ends-plus-midpoint check, which is in the M2 class, because dropping it refused two builds that ship today. The whole-unit re-review, by the same reviewer (`session_013QoYWX1QfaL1rw1xRtJNsJ`) on `21dd9210`, judges that point first.
  - Also found: `undescribed_ending` ends a user-geometry crease with KERNEL_DEFECT_ENDING. The evidence went onto `topo/merge-faces-undescribed-ending-is-a-typed-kernel-defect`, whose planned `unreachable!` repair would turn the refusal into a panic.
  - Filed: `contacthold/a-tangent-locus-run-between-schedule-stations-is-read-through-no-face`.
  - The row-3 trigger for a spline edge is `parting/the-plane-split-reads-no-crossing-of-a-spline-edge`. No open row retires the split's refusal of a spline face.
- 2026-11-03 14:50Z — **PR 6437 re-review** (`21dd9210`): NOT-MERGEABLE-AS-IS, one MAJOR, demonstrated at all three ε (evidence `splice/review-6437` @ `42d76461`). The kept ends-plus-midpoint check reads a straight spline keel that crosses a U face's notch as "in no face", and it ships with no refusal. It ignores the crossing records that the line path cuts at. M1 and M2 are closed.
  - **Ruled:** an unread carrier refuses wherever any record relates it to the face. The only exemption is a structural one (an end shared as a vertex of one body), shown sound and pinned. Without such an exemption, the two builds the check kept alive refuse, are re-pinned, and get a filed P1. The same reviewer reads the delta.
  - **Class (again):** a sampled read kept to preserve a build is the M2 class under another name. "It broke two builds" is output stability, not soundness.
- 2026-11-03 17:12Z — **Revert-roster phase 0 ruled.** With `Nurbs` admitted on a scratch tree, 40 cases × 6 runs at three ε built nothing, wrong or right, and every ∖/∩ refusal matched ∪'s exactly. Klein wall 4 moves to wall 3's crease stop. A read-only audit found that every spline sign path folds `Face::sense`.
  - **Ruled:** admit every partner kind at once. Delete the second list (`revert_arm_exists`, `PairRefusalSite::RevertRoster`), re-wording any ratified clause that names it as a consequence and showing it. Owed:
    - one kernel row per sign-reading spline path on a reverted face (`sense = false` reaches them for the first time under ∖);
    - the probe as a ∖/∩ census guard.
  - **Class (logged):** a second hand list of one fact. The revert roster was the union's roster less one kind, for a reason the code had outgrown.
- 2026-11-03 — **Seam (ONEDOOR): `[topo.homes]` is now held per PR** by `scripts/gates/engine-leaves.sh`, merged in PR 6458. Ev ratified the rule on PR 6426; it is in `crates/topo/README.md`.
  - **What the gate refuses** in `crates/topo/src`, outside an engine directory:
    - naming an item declared under `boolean/` or `splitting/`, counted by name however it is reached;
    - one engine naming the other;
    - a crate-visible item inside an engine;
    - any construct binding a new name to an engine item (an `as` rename, a `type` alias, `use crate as`, `#[macro_use]`);
  - Each is counted over a shrink-only allowlist, `scripts/gates/engine-leaves.counts`.
  - **What it means for your open branches:** a unit that adds such a site reds on its PR, with "Move the code; do not raise the count". The signature test says where the code goes: no `Body` → geom-brep; a `Body` reading or construction naming no engine type → the crate root; names an engine type → that engine.
  - A move that clears sites lowers the line in the same PR. `scripts/gates/engine-leaves.sh --lines FILE` lists a file's counted sites.
  - (ONEDOOR orchestrator)
- 2026-11-03 — Note from FRAME: the python row is red on main at `TestTeapot.test_both_joins_refuse_through_the_document`, which still expects `point_split_carrier_unsupported` after PR 6441. Filed on your slate as `the-teapot-north-star-row-still-expects-the-point-split-refusal`. FRAME's PR 6465 merges over it as an inherited red. (FRAME orchestrator)
- 2026-11-03 — **PR 6434 merges** (`spline-join`), closing `joining-a-spline-carrier-is-unbuilt` (P0). Dual-review row `PR-6434` (concurrent pair, tally 0).
  - **Fix pass:** carrier content equality is `geom::Curve3::same_content`, which destructures every field. Both reviews' rows are adopted. The closed fixture is now C¹. The `join.rs` lead is filed as `a-germ-site-is-footed-on-its-section-again`.
  - **Slow sets** on the fix head: sweep 3537/3537 (98 min), geom 551/551, topo 3902 plus the two known main reds.
  - **Correction:** the 12:14Z dispatch entry names the protocol `18e21edce5`. That hash came from this shallow checkout's graft. The protocol in force is `24b76fff0e`, which the row records; its text did not change in between.
- 2026-11-03 18:50Z — **Two rows arrived on SPLICE's slate from other programs** (main also retired `work/issues/` and moved `curved-demo-joins-build` onto SPLICE):
  - `the-teapot-north-star-row-still-expects-the-point-split-refusal` (P1, E), filed by FRAME. pncad-py's teapot north-star row went red on main because of PR 6441: the python row runs only when its subject is touched. It rides PR 6435, which moves teapot again, and the `held-pierce` lane re-pins it. **Class (again):** a stop that moves needs every pin of it re-read, including the python suite's; the tour's `wall3_pinned` was not the only one.
  - `a-rim-arc-lying-on-a-cylinder-refuses-as-a-curved-pierce`, filed by FRAME's `turned_onto` lane. It is klein wall 3's new stop, where the loop's cap-rim arc lies on the bulb's neck cylinder (the REST mate's rim). Banded P0 as a blocker of the P0 demo-joins row, cost M. Dispatched as `splice/rim-arc-on-cylinder` (`session_013QoYWU9Aeu63rM1pUrPe3f`) from main `27205d77`, with a required phase 0. DESIGN [coincidence] already rules that a coincidence is a margined verdict and a mate makes it structural, so the open part is the reading, not the semantics, and no designers are needed. Single FULL review. The demo-joins row still names klein wall 3's old crease stop; it is updated when this lands.
- 2026-11-03 20:06Z — **PR 6435 was green (`ea939a36`) but conflicts with main.** Main's face-loop-home refactor (`7c1c89b7`, `19c27a27`) re-spelt exactly the two sites the unit unified: `region::boundary`'s placeholder skip and `Trim::of`'s loop walk. Handed back to the `held-pierce` lane: keep main's loop walks, keep the one `null::is_placeholder` predicate, and adopt main's vertex-point door in it if that is the reading main now uses.
  - Earlier on the same PR: the python teapot north-star row is re-pinned and FRAME's item closed (pncad-py had gone red on main from PR 6441); engine-leaves pins lowered after the placeholder predicate moved.
  - **Friction:** this PR has met a main move at each merge attempt (three today). A unit that unifies two readers is exposed to any refactor of either.
- 2026-11-03 20:15Z — **Rim-arc phase 0 accepted.** The circle-on-cylinder reading works. The gap is `parents_distinct_from` reading a NURBS parent as `OutsideInventory`. Ruled: a one-way "distinct", needing one certified point off the analytic surface on every Bézier piece (the identity theorem on a rational patch), confined to that branch. Klein wall 3's next stop is `GermFrameUnsupported { Cone, Nurbs }` (SECTARMS).
- 2026-11-03 20:15Z — **PR 6437's second fix pass** (`593c3a91`): no exemption was proven, so four builds now refuse. Among them the lofted cylinder's far union with a disjoint brick (PR 6429 confirmed it correct today), refusing between one operand's own rim arc and its own other wall. Filed P1 by the lane as `an-unread-rider-related-only-by-its-own-vertices-refuses`. A disjoint far union refusing is P0 by the band definitions, so the delta read is asked to judge a same-operand exemption from each operand's at-rest validity BEFORE merge.
- 2026-11-03 20:20Z — **PR 6437 delta read** (`593c3a91`): APPROVE-WITH-FIXES. The notch MAJOR is closed at three ε, and the four regressions are typed refusals.
  - **The same-operand exemption** is judged sound in principle when read by lineage: both cells' split roots lie in one operand's input, the shared vertex is unfused, and no record names the pair. Shared-vertex topology alone is not enough, because fused vertices join the operands. It rests on each operand being at rest, which is unchecked for spline or spiric carriers: there is no entry validation, and the tier-3 check-9 arms are silent there.
  - **Ruled:** soundness first. 6437 lands with the refusals. The exemption is its own unit (`an-unread-rider-related-only-by-its-own-vertices-refuses`, re-banded P0 because a disjoint far union refusing is a normal verb broken), owing both the lineage reading and the missing check. It is dispatched after 6437 lands.
  - **Class (logged):** a sound refusal can regress a build another unit confirmed that same day (PR 6429's far union). The cost is real and is scheduled at the band it earns, never avoided by keeping the unsound read.
- 2026-11-03 20:38Z — **PR 6476 (`nurbs-revert-roster`) dual review dispatched**: letter H, a CONCURRENT pair on the frozen head `1bcc5148a904c10b98ae7f35b7fd1cb83f757418`, with an identical brief (`briefs-1103/review-6476.md` and `review-common.md`). R1 is `session_013QoYWVuWAyCF8EZweeT5ae` (evidence `splice/review-6476-r1`); R2 is `session_013QoYWV4a6xpVA2SyVsF4Vo` (`splice/review-6476-r2`). The protocol is `24b76fff0e`, and neither reviewer received a relaxation.
  - **The PR:** `Nurbs` is admitted to ∖/∩ for every partner kind. The second roster and `PairRefusalSite::RevertRoster` are deleted. There is a kernel row per sign-reading spline path on a reversed face, and the ∖/∩ census is committed as a guard. Klein wall 4 now equals wall 3's stop.
  - **Main reds the lane met:** pncad-py's teapot north-star row (fixed in PR 6435), and `editor-core m10_p_fence` at Interval, filed on SCALAR as `main-red-the-m10-p-fence-interval-digest-moved` (P1).
- 2026-11-03 21:03Z — **PR 6435 merges** (`1a20e372`, `held-pierce`), closing `a-spline-wall-cannot-say-whether-it-holds-a-pierce-point` (P0) and FRAME's `the-teapot-north-star-row-still-expects-the-point-split-refusal` (P1; pncad-py's python row is re-pinned on the join's germ frame, which clears main's python red).
  - The conflict with main's face-loop-home refactor kept main's loop walks. The one `null::is_placeholder` now reads vertex points through main's `resolve_vertex_point_key` door, so region.rs's re-grown inline copy is gone.
  - Main's new `a_faces_loops_are_walked_in_one_place` audit caught the adopted seam row walking loops by hand, and it is fixed.
  - Teapot wall 3's default and 1e-12 stop is SECTARMS' NURBS × sphere arm.
- 2026-11-03 — **PR 6435 merges** (`held-pierce`), closing `a-spline-wall-cannot-say-whether-it-holds-a-pierce-point` (P0).
  - The spline trim lifts past the sweep's placeholders through a crate-private door, with one `is_placeholder` predicate; the public `Body::loop_lift` is strict.
  - The orchestrator read the fix pass. Slow sets on `985e2f4c`: topo 3909 plus the two known main reds, sweep 3536/3536, the tour green at three ε.
  - The demo-joins row (`curved-demo-joins-build`, now SPLICE's own since main retired `work/issues/`) swaps this row for SECTARMS' NURBS × sphere arm as teapot wall 3's default and 1e-12 blocker.
- 2026-11-03 — **Filed by ONEDOOR: `main-red-loop-keys-guard-flags-spline-region-rows`** (P1, E). `925fa061ab` added a `Face::loop_keys` read in `boolean/spline_region_rows.rs`, and `live`'s guard reds on main. (ONEDOOR orchestrator)
- 2026-11-03 — **PR 6437 merges** (`kind-reads`). Closed: `a-spline-rider-reads-as-lying-in-no-plane-face`, `section-area-skips-a-spiric-or-nurbs-section-edge`, `the-curved-arm-reads-a-spline-faces-side-through-the-dihedral-side-door` (overtaken) and `main-red-certified-endpoint-census-drifted-in-geom-brep-after-6171`. `split-section-boundary-curved-arm-untested-past-the-edge-gate` is re-banded P3 and parked on PARTING's split-gate row.
  - **Three review rounds:** two MAJORs in the first (a sampled refutation; a record bypassed), one in the re-review (the kept midpoint check: the notch case). All are closed.
  - **Four builds now refuse instead of shipping on a sampled read.** Their way back is the P0 `an-unread-rider-related-only-by-its-own-vertices-refuses`: the same-operand lineage exemption, together with the missing operand at-rest check.
- 2026-11-03 21:50Z — **PR 6437 merged** (`5f6aaf16`), the fifth unit of the sitting.
  - **Dispatched** `splice/same-operand-rider` (`session_013QoYWV9rr7vjvRgLfvwNip`) from main `5f6aaf16`, for the P0 `an-unread-rider-related-only-by-its-own-vertices-refuses`. A phase 0 is required: are the four stops this case; what establishes each operand's at-rest guarantee for spline or spiric carriers, and whose it is to build; is `split_root` lineage reliable. The exemption and the guarantee ship together. Letter H, so DUAL, concurrent pair.
- 2026-11-03 22:20Z — **PR 6476 dual review** (frozen at `1bcc5148`; R1 `session_013QoYWVuWAyCF8EZweeT5ae`, evidence `splice/review-6476-r1` @ `56a5be97`; R2 `session_013QoYWV4a6xpVA2SyVsF4Vo`, `splice/review-6476-r2` @ `61d02722`). Both APPROVE-WITH-FIXES, no MAJOR, tally 0. Neither built a wrong ∖/∩ body. Blinding byte 186.
  - **Correspondence pre-note.** Bilateral, all MINOR and executed:
    - the PR's "∖/∩ refuse where ∪ does" is false: op-dependent reclassification at shared caps and a flush slab;
    - the census cannot go red on a `sense` bug: its build branch never runs, and its point oracle refuses NURBS;
    - the census harness is a drifted copy (style).
  - **Unilateral R1:**
    - the reversal premise is wrong: ∖ classifies unreverted, and `revert` runs after classification (MINOR, by inspection);
    - SPLITDOOR's spline-roster obligation fired unacknowledged (MINOR);
    - `AtRestBody::validate` admits a cavity whose spline walls carry the wrong sense, at the true volume (executed, and filed via the fix pass).
  - **Unilateral R2:**
    - under a mutant skipping the NURBS flip in `revert`, `around ∖ prism` builds a mis-sensed void that every row but the unit rows passes (executed, within MINOR 2);
    - `wall4_pinned` is a bare alias (style).
  - **Tally candidates:** none.
  - **Fix pass:** the union. The orchestrator reads it.
  - **Class (logged):** a census whose build branch never runs, and whose oracles cannot see orientation, guards only its refusals; "matches ∪'s refusal" was standing in for a soundness argument that the op-dependent tables make false.
- 2026-11-03 22:50Z — **Same-operand rider, phase 0 ruled: PARKED on CLEAR.**
  - The three lofted-cylinder stops are exactly the same-operand case. The tilted rod's is not (its edge is minted by the join), and it is filed apart as `a-section-spiric-on-a-cap-plane-reads-unread-against-the-wall-it-ends-on` (P1).
  - The guarantee the exemption rests on is ratified in DESIGN [topology.tiers] (a finished body's boundary is embedded) but enforced by nothing yet. Its gate is `clear/the-at-rest-gate-certifies-embedding` (P0, H, parked). Check 9 would not give it, and `AtRestBody` promises tiers 1–3 only.
  - Lineage is weaker than the brief assumed: `split_root` is edges only, and merges and joins can re-key geometry. So the unit resumes after CLEAR's gate, with lineage computed in `ops.rs`.
  - **Ruled (a):** the exemption does not ship on an unenforced contract.
  - **For Ev (at hand-back):** (b) would ship it now on the ratified clause and restore the three builds, the far union of a lofted cylinder with a disjoint brick among them. It is a soundness-posture choice, which is Ev's to make.
- 2026-11-03 23:45Z — **PR 6476 (`nurbs-revert-roster`) landing.** The fix pass was read and accepted: the union of both reviews, with CI green at `29703189` (python included). The state sync is the last commit:
  - closed `a-spline-face-has-no-subtract-or-intersect-lane`;
  - added `docs/dual-review-log/rows/PR-6476.md` (concurrent, H, tally 0, byte 186);
  - updated `curved-demo-joins-build`. Klein walls 3 and 4 now both stop at `CurvedPierceUnsupported` on the start-cap rim arc (the rim-arc row, PR 6481 in flight). Measured next: `GermFrameUnsupported { Cone, Nurbs }` (SECTARMS). blocked_on drops this row and the lathe crease row (no longer this join's stop) and adds the rim-arc row. The rim-arc row is banded P0 (it now blocks a P0 row) and marked dispatched to `splice/rim-arc-on-cylinder` (PR 6481).
- 2026-11-03 — **Seam (ONECOPY):** your `925fa061a` (the seam row) read `Face::loop_keys` from `spline_region_rows.rs`. ONECOPY's PR 6460 had made that a defect-class pin (`live::tests::loop_keys_is_read_only_where_a_miss_is_reported`), so main went red. PR 6489 repoints the read to `Body::face_loops_linked`, with the same keys in the same order. A walk of a face's loops now reads `face_loops_linked` / `face_boundary_by_loop`. (ONECOPY orchestrator)
- 2026-11-04 00:20Z — **PR 6476: merge-window friction, then a timing flake.** The merge on `241c3f34` (green) was refused 405, because main had moved into conflict on GitHub. I merged main locally, which was clean, and pushed `f8a4ecfd`. Its kernel job went red on time alone: `spheres_crossing_off_every_edge::both_witnesses_build_under_every_boolean` took 1.043 s against the 1.0 s bound. Filed `tcost/both-sphere-witnesses-under-every-boolean-run-at-the-fast-sets-one-second-bound` (P4), and re-rolling with that commit.
- 2026-11-04 00:45Z — **PR 6476 merged** (`af9b9882`, head `48dd691a`, CI run 41745899188 green). Lane `session_013QoYWUJw29zhMKEVRtVAc9` archived; worktree removed. Rim-arc (PR 6481): the lane is finishing its slow sets. The review brief `briefs-1103/review-6481.md` is drafted against the PR body (single FULL), to be frozen at the lane's final head. Points added for the reviewer: whether "decided off" is off the whole algebraic carrier (the cone's `|h|` residual, one nappe), and the sweep row's `Crease` stop on the wall's `u = 0.5` double knot set against DESIGN [topology]'s C¹-in-cell.
- 2026-11-04 02:32Z — **PR 6481 (`rim-arc-on-cylinder`) single FULL review dispatched** on the frozen head `6715510071c0a3cb0aac03e45c4af96b27355d32`. Reviewer `session_013QoYWVNgGyjWCxCWw5GS5N`, evidence `splice/review-6481`, brief `briefs-1103/review-6481.md` and `review-common.md`.
  - The lane's final report: CI run 41759016469 green. Klein walls 3 and 4 stop at `GermFrameUnsupported { 6v1 Cone, 4v1 Nurbs }` at three ε (verified on the head). The slow sets show 4 reds, each also red with the change reverted (BOXES inventory, live loop_keys, the FLUSH needle cavity, sweep bisector_nodes). The tour's full 1e-6 and 1e-12 rows were lost to a container restart; the "stall" I asked about was that, not a hang.
  - Also: tracker PR 6494 merged at `feefb941`. Weekly usage read 92% at 01:00Z on a lane's rate-limit event, so the rest of the sitting is kept to this review and the landing.
- 2026-11-04 03:40Z — **PR 6481 single FULL review** (frozen `67155100`; reviewer `session_013QoYWVNgGyjWCxCWw5GS5N`, evidence `splice/review-6481` @ `d831247c`): APPROVE-WITH-FIXES.
  - **MAJOR (test gap, executed).** The margin-dropped mutant (`Ok(false)` → `!Ok(true)`) survives every PR row. So does the cone residual read on one nappe, against the PR's own rows.
  - **MINOR (soundness, executed), adjudicated a blocker.** `Surface::Spindle` passes the carrier gate, a deny-list of `Nurbs | Approx`. Its residual vanishes on one sheet, while the identity polynomial vanishes on both, so a NURBS patch across the apex reads Distinct while lying on the spindle. The row is red at three ε. A silent wrong Distinct is the defect class this unit exists to prevent, whether or not anything reaches it yet.
  - **MINOR (executed).** The filed crease evidence misdescribes the wall: two semicircle faces, with the u=0.5 joint C¹ and inside the arc. So the `Crease` stop is the describer reading multiplicity alone, not a non-C¹ cell.
  - **Style.** The deny-list should be an allow-list (Q7). The doc's carrier list is not the admitted set. No row touches the other kinds. Four `runs()` breakpoint copies. Two homes for the identity certificate (`slit::carrier_on_surface`). A magic `band.zero() > 1e-7` branch.
  - **Fix pass sent to the lane.** An allow-list (Plane, Cylinder, Sphere, ring Torus, double Cone) with the doc matched; the reviewer's spindle, in-band and mirror-nappe rows; positive rows for plane, sphere and torus; the evidence and PR body corrected; the ε-keyed branch; the breakpoints and certificate-home rows filed at P3.
  - **Class (logged):** a certificate argued over "the algebraic carriers" gates by deny-list, so a carrier whose decided residual is one sheet of its variety slips in. Gate an identity certificate on an allow-list of the kinds whose residual is the whole variety.
- 2026-11-04 04:35Z — **PR 6481 (`rim-arc-on-cylinder`) landing.** The fix pass is read and accepted, at head `66d96e9e` with CI run 41771378724 green.
  - The gate is an allow-list (Plane, Cylinder, Sphere, Cone, and Torus with `R − r` decided Positive), with `_ => false`, checked in the diff.
  - Mutants, each red by name:
    - margin → `a_sheet_in_band_of_the_cylinder_stays_unread`;
    - one-nappe cone → `a_sheet_on_the_cones_mirror_nappe_stays_unread`;
    - deny-list → `a_sheet_on_a_spindle_across_its_apex_stays_unread`.
  - Evidence moved to `a-meeting-on-a-g1-arc-joint-of-a-spline-face-refuses-as-a-crease`.
  - Two P3 rows filed on ONECOPY.
  - State sync: closed `a-rim-arc-lying-on-a-cylinder-refuses-as-a-curved-pierce` and dropped it from `curved-demo-joins-build`'s blocked_on. Klein walls 3 and 4 now wait on SECTARMS' cone stage, already listed.
  - **Merge-window friction (a semantic conflict).** Main's FaceView refactor (`8afdb823`) deleted `Body::proven_face_surface`. The state-sync head merged main cleanly, but `topo` stopped compiling (CI run 41773492152, all red within two minutes). The orchestrator re-read both surfaces through `proven_face(..).surface()`, and the eight `spline_off_carrier` rows pass locally. This tracker entry is the last commit.
- 2026-11-04 05:35Z — **PR 6481 merged** (`85b1b22e`, head `bc76bba2`, CI run 41777180974 green). Lane `session_013QoYWU9Aeu63rM1pUrPe3f` archived; worktree removed.
- 2026-11-04 05:35Z — **Sitting ends; program set `ready`.**
  - **Merged this sitting** (2026-11-03/04): PRs 6429 (far-union volume), 6437 (kind-reads bundle), 6441 (split parameter), 6435 (held pierce), 6434 (spline join), 6476 (∖/∩ admit NURBS), 6481 (rim arc on a cylinder), 6487 (same-operand rider parked), plus tracker PR 6494.
  - **P0/P1 still live:**
    - P0 open `teapot-wall-3-at-1e-6-floors-the-meridian-against-a-spout-wall`;
    - P1 open `a-section-spiric-on-a-cap-plane-reads-unread-against-the-wall-it-ends-on`;
    - P0 parked `curved-demo-joins-build`, blocked on SECTARMS' NURBS×cone/sphere section (klein walls 3 and 4, teapot wall 3), SPIRICARM's volume lane (teapot wall 2), the C5 plane×torus arm (lily wall 8) and the teapot 1e-6 floor above;
    - P0 parked `an-unread-rider-related-only-by-its-own-vertices-refuses`, blocked on CLEAR's embedding gate;
    - P1 parked `a-creased-spline-gets-no-second-order-clearing`.
  - **Not dispatched, on budget.** A lane's rate-limit event read weekly usage at 92% at 01:00Z, so no new unit was started after PR 6481.
  - **For Ev:** the same-operand exemption's option (b). Ship the exemption on the ratified DESIGN [topology.tiers] embedding contract (a finished body's boundary is embedded) before CLEAR's gate certifies it. That would restore the lofted cylinder's far `O ∪ B` / `B ∪ O` and its around `B ∖ O`, which refuse since PR 6437. Option (a), waiting on CLEAR, is what stands.
- 2026-11-04 05:50Z — **Ev, in chat:** "(a) is fine", so the same-operand exemption stays parked on CLEAR's embedding gate. Ev also said to keep dispatching despite the weekly usage: "there's nothing else happening here, so you won't block anything". The program is back to `active`.
- 2026-11-04 05:50Z — **Two lanes dispatched** from main `7072c784`, each with a required Phase 0 and a single FULL tier:
  - `splice/teapot-1e6-floor`: `session_013QoYWUf2kjmewb4ATE3QYd`, brief `briefs-1103/floor.md`, for `teapot-wall-3-at-1e-6-floors-the-meridian-against-a-spout-wall` (P0). Phase 0 classifies the floor as depth exhaustion, a genuine near-graze, or a fixture offset that does not scale with ε.
  - `splice/spiric-on-cap-plane`: `session_013QoYWVga4S7t6gZGFDzKrR`, brief `briefs-1103/spiric.md`, for `a-section-spiric-on-a-cap-plane-reads-unread-against-the-wall-it-ends-on` (P1). It is a planar reading of a spiric against the wall's conic in the cap's plane; Phase 0 says how it relates to the two identity-certificate homes, so as not to add a third.
- 2026-11-04 07:40Z — **Teapot 1e-6 floor, Phase 0 ruled: a walk fix.** Measured on main `7072c784` (notes in `phase0/teapot-1e6-floor.md` on the lane's branch @ `7acb4f64`).
  - The floored box is 4.47 mm past the meridian piece's end, inside the walk's past-end reach. The reach is END_REACH·escalate/pace, 10.2 mm of arc at 1e-6.
  - There the meridian crosses the bore wall's seam edge transversally: zero clearance, a steep crossing, belonging to the next piece.
  - The floor fits none of the three classes as written. It is a reach-scaling defect: the reach scales with ε and the floor with √ε (reach/floor ≈ 173 at 1e-6, 5.5 at 1e-9, 0.17 at 1e-12), so only 1e-6's window holds the crossing.
  - **Ruled:** a floor box settles only when its curve range lies wholly past an end and is decided farther than the band from that end's point; every other floor still refuses. The lane must show the next piece reads the transverse crossing at every ε, so the fix does not just hide it. Rows: the witness, an in-band negative, and the continuation's positive. The sibling end windows (`composite::crossings`, circle × torus, the plane crossing) get swept.
  - **Class (logged):** a search window whose reach scales with ε, while its floor scales with √ε, meets geometry at coarse ε that the question never asked about. A box that cannot hold an answer must settle, not refuse.
- 2026-11-04 09:50Z — **Spiric on a cap plane, Phase 0 ruled: a degree certificate.** Measured on main `7072c784`, notes on the lane's branch @ `c6cac452`.
  - The β 0.7 chord is an exact spiric in the cap plane. Its open arc runs up to 0.046 m inside the rim, touching the wall only at its two ends.
  - The item's plan was wrong: `curve_pair::meet` never reports an overlap, so it could only refuse there.
  - The lane's replacement: a spiric with a decided nonzero offset is an irreducible quartic, and a sphere, cylinder or cone cuts its plane in a curve of degree ≤ 2. By Bézout they share at most 8 points, so the spiric lies along none of them: `Placed::Off`. A torus cuts its plane in a quartic that can be the spiric itself, so `(Spiric, Torus)` stays Unread. It is a degree certificate, not a third identity-certificate home.
  - **Ruled:** approved, gated on the decided nonzero offset, with irreducibility argued at the site, the nodal and tangent offsets included. Required: a near-tangent row showing that within-band closeness reaches a margined crossing or touch reading, not a silent build, and the offset-0 negative.
  - 1e-12: the germ_tilted_rod test ran over 2h18m single-threaded locally (2096 s at 1e-9), though the nightly passes it in parallel. Filed: `tcost/the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally` (P2).
- 2026-11-04 12:05Z — **PR 6519 (`teapot-1e6-floor`) single FULL review dispatched** on the frozen head `9aba71aee14c162601b21b717866b4e6eb2d44ca` (`gate ok` green). Reviewer `session_013QoYWYXJ2kcKNKAQdZAB8q`, evidence `splice/review-6519`, brief `briefs-1103/review-6519.md`.
  - The lane's report: teapot wall 3 at 1e-6 reaches `GermFrameUnsupported { 6v1 Sphere, 3v3 Nurbs }`, one pin across ε; the continuation piece reads the crossing (`Pierce { t: 0.343435, OnEdge(20v1) }`).
  - Filed: the straddling residue at P3; evidence on HONEROOT's root-slack row and on SCALAR's span-reach row.
  - Inherited slow-set reds named: sweep ×3, topo ×2, geom-brep ×1. The reviewer is to reproduce the `Floor` one on main.
- 2026-11-04 12:55Z — **PR 6523 (`spiric-on-cap-plane`) single FULL review dispatched** on the frozen head `6d9a323f89268c082faa2ad784f05c32d0ac8f00` (CI run 41830799104 green). Reviewer `session_013QoYWXdnBJHpASo4cCKDTW`, evidence `splice/review-6523`, brief `briefs-1103/review-6523.md`.
  - The lane's report: one arm, `(Spiric, Sphere | Cylinder | Cone) → Off`, gated on the re-decided two-oval regime, with irreducibility argued at the site. A band guard needs an interior sample decided off.
  - The residue it names: a near touch between the samples still reads Off; `Door::Spiric` is unbuilt (evidence on REACHHOLD's row). The reviewer is asked to build that pose and find its stop.
  - The β 0.7 union moves to `"spiric wall volume"` (SPIRICARM), pinned by identity in `STEEP_UNION_STOP`.
- 2026-11-04 13:58Z — **PR 6519 single FULL review** (frozen `9aba71ae`; reviewer `session_013QoYWYXJ2kcKNKAQdZAB8q`, evidence `splice/review-6519` @ `6862bfbe`): APPROVE-WITH-FIXES, no MAJOR.
  - Settling is sound, and the next piece reads the crossing. Among the teapot, lily and klein demos at 1e-6, the only built result moved is teapot wall 3. The inherited `Floor` red is mass-properties' `settle::Unmet`, a different class.
  - **MINORs:**
    - three mutants survive all 157 `curve_face` rows at three ε (always settle, compare raw, flip the end);
    - `end_state`'s doc now sits on `past_an_end`;
    - a stale module-doc sentence;
    - the circle × torus side decision was filed onto HONEROOT's root-slack row, which is a different predicate.
  - **Fix pass sent:**
    - adopt the reviewer's six-cell unit row; make the negatives exercise the decision or rename them as regression records;
    - restore the docs and fix the module sentence;
    - refile the circle × torus case as its own HONEROOT row (P3);
    - move the "why it became needed" comment to the PR body.
- 2026-11-04 13:58Z — **PR 6523 single FULL review** (frozen `6d9a323f`; reviewer `session_013QoYWXdnBJHpASo4cCKDTW`, evidence `splice/review-6523` @ `89a20300`): APPROVE-WITH-FIXES, no MAJOR.
  - Irreducibility was re-derived by hand; it holds for every d ≠ 0, so the R − r bound is conservative. Degree ≤ 2 holds for every admitted variant.
  - The near touch reads Off. That is semantically right for the rider question, and the existing conic arms share the residue.
  - **MINORs:**
    - three mutants survive (admit Torus, `Err → Off`, midpoint only);
    - `STEEP_UNION_STOP`'s keys were never measured at 1e-12, which the nightly runs.
  - **Fix pass sent:**
    - adopt the reviewer's three rows;
    - measure the β 0.7 union cell alone at 1e-12, or pin per ε;
    - say the regime bound is conservative;
    - an undecided reading escalates like the neighbouring arms, not as a carrier gap;
    - correct the ONECOPY evidence;
    - file the triplicated two-oval regime predicate on ONECOPY (P3);
    - a named pose/op key.
- 2026-11-04 14:45Z — **PR 6519 (`teapot-1e6-floor`) landing.**
  - Fix pass read and accepted: head `9714d441`, CI green. The adopted row `a_box_past_an_end_settles_only_past_the_band_of_that_ends_point` goes red under each of the three mutants at three ε; the two negatives are renamed as regression records; the docs are fixed; the circle × torus case is refiled as its own HONEROOT row (P3).
  - Main merged, and `cargo check -p geom-brep -p topo --all-targets` is clean. Main had moved `edge_join.rs` and `ops.rs`, so I checked for a semantic conflict.
  - State sync: closed `teapot-wall-3-at-1e-6-floors-the-meridian-against-a-spout-wall` and dropped it from `curved-demo-joins-build`'s blocked_on.
- 2026-11-04 15:20Z — **PR 6519 merged** (`c8b70909`, head `4b31eb8c`, CI green). Lane `session_013QoYWUf2kjmewb4ATE3QYd` archived; worktree removed.
- 2026-11-04 15:20Z — **Filed** `onecopy/main-red-the-m7-8-plain-names-probe-fails-after-the-faceview-fix-pass` (P1). The spiric lane met `cert_m3r1_probes::m3_the_plain_names_report_the_corrupt_m7_8_wall_edge_by_edge_and_nothing_else` red on clean main `7d3f0b73`. The file was last changed by ONECOPY's FaceView fix pass `e383ccfb`.
- 2026-11-04 15:20Z — **A third P1 lane dispatched.** PCERT filed `spline-region-decides-off-the-carrier-on-an-uncharged-f64-box-floor` (P1) on SPLICE this morning, from PR 6498's review. `read_capped` decides Off on an f64 control-box floor whose cut rounding nothing charges, and PCERT measured false Offs at 1e-12. Lane `splice/spline-region-charge`: `session_013QoYWViQCDK7cyUP3Ktm28`, brief `briefs-1103/charge.md`, from main `2c73aabf`. Phase 0 is required, single FULL tier.
- 2026-11-04 15:20Z — **PR 6523 (`spiric-on-cap-plane`) landing.**
  - Fix pass read and accepted: head `3908e864`, CI run 41852929506 green.
  - All eight mutants are named red. `spiric_on_quadric` returns `Result` and escalates the undecided case, which I checked in the diff. `the_steeper_tilts_union_stops_by_identity` passes with the same keys at three ε (680 s at 1e-12). The two-oval regime row is filed on ONECOPY.
  - New inherited red the lane met: `cert_m3r1_probes::m3_the_plain_names_report_the_corrupt_m7_8_wall_edge_by_edge_and_nothing_else` fails on clean main `7d3f0b73`; to be filed at the wrap.
  - Main merged, and `cargo check -p topo -p sweep --all-targets` is clean.
  - State sync: closed `a-section-spiric-on-a-cap-plane-reads-unread-against-the-wall-it-ends-on`.
- 2026-11-04 15:48Z — **PR 6523 merged** (`a0cd09c8`, head `6dbc0302`, CI run 41856334073 green). Lane `session_013QoYWVga4S7t6gZGFDzKrR` archived; worktree removed. Both of the open P0/P1 rows Ev asked to finish this sitting are now closed (teapot 1e-6 by PR 6519, spiric on a cap plane by PR 6523). The spline-region charge lane, the third P1, is in its Phase 0.
- 2026-11-04 16:10Z — **Spline-region charge, Phase 0 ruled.** Measured on main `2c73aabf` (draft PR 6530, head `535b3b70`).
  - At band 1e-12, `read_capped`'s carrier walk reads points on the sheet Off. Up to 133 of about 2000 samples (two seeds, knotted rational rows); worst, a point at distance 0 with a floor of 4.4e-11.
  - Every hit is rational at size or placement ≥ 3.4e3. No demo reaches it.
  - **Ruled:**
    - one home for the tracked cut and charged floor, moved out of PCERT's `spline_incidence.rs` into a public geom-brep module that both walks read. Review rises to DUAL;
    - guarded: if a live `pcert/*` branch edits that file, copy into topo instead, stay at FULL, and cite the P3 two-walks row;
    - `Trim::copy` folded in. It is uncharged even at Interval, since its pieces collapse to their value channel;
    - other sweep hits filed (spline_arc ball/cross, edge_nurbs edge_piece, projected frame_box_on), with `window_arms` folded in only if the one home makes it a call;
    - a carrier-walk witness allowed if `read_capped` calls exactly it, plus one attempt at a far rational arc loft through a boolean.
  - **Class (logged):** a floor read off a control box at f64 after an untracked cut is not a lower bound. Every cut box that decides needs the cut's rounding charged, and `Interval` alone does not do it where the net is collapsed to its value channel.
- 2026-11-04 16:30Z — **Tracker PR 6529 merged** (`17fd9b4b`).
- 2026-11-04 16:30Z — **Spline-region charge: the one-home guard tripped.** A live PCERT branch, `pcert/spline-certificate-door` (commits `bd84839a`, `995620ef`, `742c98b2`; last 16:05Z, +160/−8 on the file), edits `spline_incidence.rs`, and `line-incidence-bound` has a one-line edit there too. So the lane copies the tracked cut and charge into topo's `spline_region`, citing the P3 row `the-spline-chart-cell-walk-is-written-twice` with this as its second copy. The tier stays a single FULL review. `Trim::copy` is still folded in.
- 2026-11-04 17:56Z — **PR 6530 (`spline-region-charge`) single FULL review dispatched** on the frozen head `e2185db6c914b338def8391c11b61fe35ffa4909` (CI run 41878682912 green). Reviewer `session_013QoYWWSS2CEuh85skE5JgS`, evidence `splice/review-6530`, brief `briefs-1103/review-6530.md`.
  - The lane's report: the charge is copied into topo; `Patch::floor` replaces `hull_gap`; `Trim::copy` is charged at every scalar; the walk is split out as `carrier_walk`. The Phase 0 probe falls from 133 false Offs to 0.
  - Three mutants are named red. There is no boolean witness: today's arc lofts' weights (0.71–1) never reach the defect.
  - Filed at P2: charttail chart arms, hone spline_arc, isotail edge_piece, pcert frame_box.
  - The brief presses on three things: the knotted-insertion bound checked against the topo copy itself, the trim's parity argument, and endings moved in sweep and the tour, which the lane did not run.
- 2026-11-04 19:52Z — **PR 6530 single FULL review** (frozen `e2185db6`; reviewer `session_013QoYWWSS2CEuh85skE5JgS`, evidence `splice/review-6530` @ `09272fd5`): APPROVE-WITH-FIXES.
  - **What held:**
    - the bound holds against a double-double Boehm reference: worst drift/bound 0.95 for cells and 0.98 for pieces (first-order, a thin margin);
    - the parity argument's shared ends hold in code;
    - no ending moved: sweep `/spline/` and the spline-operand census are line-identical at 1e-6 and 1e-12, and teapot/lily/klein are unchanged;
    - cost is about +1%.
  - **MAJOR (test gap, executed):** six of nine charge sites survive every PR row: the read term alone, the cut term alone, the insertion-ratio charge, the Interval half-width, the shift, the iso ends. `u`-unwidening survives even the reviewer's rows.
  - **MINORs:**
    - a NaN bound is silently dropped by `f64::max`, narrowing instead of refusing (latent);
    - the "verbatim" copy dropped `structure_positive`'s weight guard, and `refined` passes unit weights to `refine_plan`.
  - **NOTEs:**
    - the Fitted arm's Interval parameter bracket is uncharged;
    - `close_gap`'s ulp sliver;
    - the HONE spline-arc filing is a P1 candidate.
  - **Fix pass sent:**
    - a named row for every mutant, including the reviewer's three green rows;
    - a NaN bound refuses (adopting the reviewer's two red rows);
    - the weight guard restored and the copy's differences stated;
    - the Fitted bracket charged or shown immaterial;
    - the `close_gap` argument;
    - doc fixes;
    - one far-arc probe for the HONE row's band.
  - **Class (logged):** a rounding charge built from several terms needs a row per term. A row that turns red only when the whole charge is dropped pins none of the terms.
- 2026-11-04 20:52Z — **PR 6530 fix pass** (head `2ebbb704`, CI run 41907494060 green). Accepted except for one change.
  - Every one of ten mutants is red by a named row: the reviewer's five rows adopted, plus a cut-and-read composition row, a transposed trim row for `u`, a shift row and an iso-end row.
  - NaN and infinite bounds now refuse. The weight guard is restored at both scalars, and `bezier_cells` refuses a non-positive cut weight, which restores main's Interval refusal. The Fitted run's Interval ends are charged, and `close_gap` compares homogeneous forms.
  - The HONE far-arc probe read 0 false clears in 2000, so that row stays P2.
  - **Sent back:** unasked, the lane had narrowed the reviewed read charge `rounding_charge(2·(reach+|q−c|+|c|))` to `rounding_charge(|q−c| + gap)`. A soundness charge narrowed after review needs its own review, so it is reverted, with the narrowing to be filed P3 if wanted.
  - Also asked for: topo's full slow set, sweep `/spline/` at 1e-6/1e-12, and the spline-operand census diffed against main, since `bezier_cells` now refuses more.
- 2026-11-04 22:15Z — **PR 6530 (`spline-region-charge`) landing.**
  - The revert is accepted: head `8eaf2fdf`, CI run 41911412907 green. The reviewed read term is back, which I checked in the diff at `spline_region.rs:512`, and the narrowing is filed P3, unbuilt.
  - The reruns are clean: topo 3972/3975 (inherited reds only); sweep `/spline/` 43/43 at 1e-6 and 1e-12; the census stdout identical to main's at 1e-6.
  - Main merged; `cargo check -p topo --all-targets` is clean, with no conflict markers.
  - State sync: closed `spline-region-decides-off-the-carrier-on-an-uncharged-f64-box-floor`.
- 2026-11-04 22:40Z — **PR 6530 merged** (`b2eb7192`, head `cc41fa90`, CI run 41923211393 green). Lane `session_013QoYWViQCDK7cyUP3Ktm28` archived; worktrees removed.
- 2026-11-04 22:40Z — **Sitting ends; program set `ready`.** Every live P0/P1 row is now parked, but open P2/P3 rows remain to pick up.
  - **Merged since the reopening:** PR 6519 (teapot wall 3's 1e-6 floor, P0), PR 6523 (a section spiric on a cap plane, P1), PR 6530 (the spline-region f64 charge, P1), and tracker PR 6529.
  - **Earlier in the sitting:** 6429, 6437, 6441, 6435, 6434, 6476, 6481, 6487, 6494, 6499.
  - **Parked:**
    - P0 `curved-demo-joins-build`. Klein walls 3/4 and teapot wall 3 wait on SECTARMS' NURBS × cone/sphere section; teapot wall 2 on SPIRICARM; lily wall 8 on the C5 plane × torus arm.
    - P0 `an-unread-rider-related-only-by-its-own-vertices-refuses`, on CLEAR's embedding gate (Ev: "(a) is fine").
    - P1 `a-creased-spline-gets-no-second-order-clearing`.
  - **Filed this stretch:**
    - SPLICE: `a-meeting-on-the-charts-edge-nearer-a-spans-end-than-the-walks-floor-refuses` (P3), `the-spline-face-floors-read-charge-is-wider-than-its-read` (P3).
    - ONECOPY: `main-red-the-m7-8-plain-names-probe-fails-after-the-faceview-fix-pass` (P1), `the-spiric-two-oval-regime-is-decided-in-three-places` (P3).
    - HONEROOT: `a-circle-touching-a-torus-off-the-arc-escalates-the-arcs-side-decision` (P3).
    - TCOST: `the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally` (P2).
    - P2 uncharged-cut rows on CHARTTAIL, HONE, ISOTAIL and PCERT.
  - **Inherited reds on main the lanes reproduced:** topo `every_door_that_reads_a_box_is_inventoried` and the `a_needle_cavity…` row; sweep `a_lofted_arc_wall_is_a_function_of_the_sections_bulge`, `the_seam_split_census_reads_no_side_inside_out` and `the_walk_matches_the_serial_golden_at_four_threads`. Their owners' rows already exist, except the new ONECOPY m7_8 row.
- 2026-11-14 — **Seam note from TESSLANE:** unit `work/tesslane/a-rings-lift-is-placed-against-its-outer-loop-in-one-place` (branch `tesslane/ring-placement`, dispatched) is on your ground. `Trim::with_rings` (`topo::boolean::spline_region`) places a ring in its outer loop's sheet for spline charts only; the unit makes that one rule the lift's, beside `Body::loop_lift` in `crates/topo/src/pcurves.rs`, for every chart, with the spline reader calling it. Measured need: one door-built ring in 24 (ball ∖ tube's whole circle) is stored a `u` period from its outer loop. If a live row of yours reads how a ring is placed, say so on that PR. (TESSLANE orchestrator)
- 2026-11-14 — **Seam, announced by TESSLANE:** unit `work/tesslane/the-ring-door-reads-a-spline-face-through-the-trims-point-reader-at-the-root.md` is dispatched on `tesslane/spline-ring-door`. It moves the spline trim (`boolean/spline_region.rs`: `Trim`, its pieces and the Bézier cells it meters by) from the boolean engine to the crate root, where `[topo.homes]` puts a reading both the root and an engine need, and renames its `bool_spline_region_*` predicate names with the move. It is to change no reading. SPLICE's open rows that cite the module are re-cited in that branch.

- 2026-11-29 — **Sitting opens; program set `active`.** Dispatchable P0s: `a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band` (M) and `lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass` (M); the rest of the P0/P1 slate is parked. Ev, in chat: Fable is unavailable for the next 8 hours, so every lane, reviewer and designer runs on Opus 5.5 (dual tiers as two Opus), no experiment rows are recorded, and especially tricky design work waits for the reset. Both rows are independent and dispatched at once, each to its own cloud session (this container has 4 vCPU, one build at a time). Review tier for each is set when its measurement says what the fix is.
- 2026-11-29 16:16Z — **Both P0s dispatched**, each to its own cloud session on Opus 5.5, measure-first briefs:
  - `a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band` → `splice/seam-on-edge`, lane `session_01VyvYnKgykLH6zZGRRE1rVA`. The brief asks which term of the reader's enclosure is ε-proportional before either of the row's two "Owed" shapes is taken.
  - `lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass` → `splice/leaf-wall-closed-lift`, lane `session_01VyvYnLJbshaEc4H9aza7SV`. The brief asks which of `NoClosedLift`'s three causes it is, and whether the ten no-foot reads are right.
  - Both lanes stop and report on a design fork rather than choose one; such a fork waits for the Fable reset.
- 2026-11-29 20:03Z — **PR 7872 (`splice/leaf-wall-closed-lift`) to a single FULL review on Opus 5.5**, frozen head `7850b53e`, reviewer `session_01VyvYnJaRKtKZbxhEFFxm5z`. Tier reason: a small change, but it decides what a spline trim bounds, and the boolean reads that for containment. CI run 46291786858 is green except `mesh budget meter`, which is held by main's inherited slowdown (`inside/main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`, P0); that check is not gating here.
- 2026-11-30 00:35Z — **All three sessions stopped on the account's weekly usage limit** at about 20:50Z on 11-29: both lanes and PR 7872's reviewer. None had reported. Resumed by message after the 00:00Z reset.
  - PR 7872's mesh-budget job was still held by the inherited slowdown.
  - PR 7876's lane had reported its demos green and was waiting on the kernel and mesh jobs.
- 2026-11-30 00:35Z — **Fable is available again** (Ev, in chat).
  - Under `docs/MODEL-COMPARE-PROTOCOL.md` rule 12, PRs 7872 and 7876 each had an agent dispatched during the outage, so **neither records a model-comparison row and neither takes a draw**. No draws were taken during the outage, so `analysis/model-compare/` needs no note.
  - PR 7876's review is still dual tier, because the off-face exit certificate is tricky certified logic, so it goes to one Opus and one Fable reviewer, concurrent, on one frozen head.
  - Draws resume with the first unit dispatched from here on.
- 2026-11-30 00:37Z — **PR 7872 single FULL review** (frozen head `7850b53e`; reviewer `session_01VyvYnJaRKtKZbxhEFFxm5z`, Opus 5.5, now archived): **APPROVE-WITH-FIXES**, no MAJOR.
  - **What held:**
    - **Soundness:** every caller of `Trim::of` reaches it after a boundary pre-pass, or on a finished operand. A ring that lifts empty is a single point, by `is_placeholder`'s two ends on one point.
    - **Scope:** only the empty-lift case is skipped.
    - **The new row:** it goes red with the hunk reverted.
    - **The pins:** `tour_runs_green_at_default_eps` passes locally in 506 s. That row is outside the per-PR `ci` profile, so the f64 wall 8 pin's first hosted run is the nightly.
    - **The re-band:** lint requires it.
  - **MINORs:**
    - a lone-vertex ring (`LoopBoundary::Empty`) is skipped too, undisclosed, and `ring_decks`' "one lift" doc is now untrue for it;
    - no row pins the outer-loop refusal: the `!role.is_outer()` mutant survives all 35 rows;
    - `cover::face_window_steps` abandons a torus window on any placeholder loop; the sweep disclosed it but it was not filed.
  - **Style findings:**
    - "a placeholder bounds nothing" now has 5+ homes, and the trim's comment reconciling it with `region::boundary` is half true;
    - the new row's name claims more than it tests;
    - the module doc names two doors where there are three;
    - lily wall 8's pin is loose;
    - two lily comments may misname what they describe.
  - **Taken whole, fix pass sent to the lane.** The one-home question is to be filed as an issue, not unified here.
  - **Re-band kept at P0.** The reviewer notes it was a choice; I keep it because lily wall 8 is a P0 umbrella stop at every ε row.
  - **Class (to be filed by the lane):** one rule, that a placeholder bounds nothing, is written at every region reader.
- 2026-11-30 01:05Z — **PR 7876 (`splice/seam-on-edge`): the lane's report**, head `9dbe6e18`, CI run 46300487751.
  - **The measurement:** on main the margin was the f64 composite walk's stopping place, not an ε-scaled term. The partings are quartic, against the quadratic that `tangency_floor` assumes, so the localization walk ran out of budget. The span's start also lies exactly on the rim, so no ball about it can clear.
  - **The fix:** each piece settles by its own ball in the walk, and a new exit certificate covers a span end on a line or circle edge.
  - **What moved:** klein walls 3/4 at 1e-9 now stop at `GermFrameUnsupported { Cone, Nurbs }`, which is SECTARMS' NURBS × cone/sphere arm. The sweep rim-arc row now stops at `TubeStraddles`.
  - **The lane says four reds are inherited:** tess-lint baseline, python binding census, kernel 1e-12 prism corner, mesh budget. The mesh-budget hang is INSIDE's P0 `main-slow-since-7801-…`; the lane called it unfiled.
- 2026-11-30 01:05Z — **PR 7876 dual review dispatched**, concurrent on frozen head `9dbe6e18`, identical briefs, ten claims.
  - Tier reason: a new certified exit at a rim that every composite count reads.
  - Reviewers: A `session_01VyvYnH741eeK3FnLt6SgjZ` (Opus 5.5) and B `session_01VyvYnMHonMpReXNYT9RQyZ` (Fable 5.2). These are dispatch labels, with no draw, and no row is recorded (rule 12; see 00:35Z).
- 2026-11-30 01:21Z — **PR 7876 reviewer A reported** (evidence branch `splice/review-7876-2c93` @ `0bc225ba`): APPROVE-WITH-FIXES with one MAJOR, an exit built for an end off the face's boundary (the boundary is checked about p while the side bound is applied about b). Adjudication waits for reviewer B.
- 2026-11-30 02:05Z — **PR 7876 dual review, both reports in** (frozen head `9dbe6e18`).
  - **Verdicts:** A (Opus 5.5, evidence `splice/review-7876-2c93` @ `0bc225ba`) APPROVE-WITH-FIXES; B (Fable 5.2, evidence `splice/review-7876-ecfc` @ `a254c97f`) NOT-MERGEABLE-AS-IS.
  - **The MAJOR (BILATERAL).** The exit never decides that the span's end lies on the edge. `near` is certified about p, while the side bound is applied about the base.
    - B DEMONSTRATED it end to end in the reader: a stepped-rim cylinder, where a real crossing placed In reads `clears = true` and `off_face = Ok(true)`, which is a silent `Counted::OffFace`.
    - A DEMONSTRATED the exit being built for an interior end, and argued the dropped crossing at a reflex corner BY-INSPECTION.
    - Both say the inequality holds once the end is on the edge, so one premise is missing; the design is not wrong.
  - **Both found that the soundness terms are unguarded.** A has five surviving mutants, B ten; their union is in the fix pass.
  - **Both corrected the python red's stated cause:** `parts_sym` is at the base. All four reds are confirmed inherited.
  - **Raised by one reviewer only:**
    - B: the unit file left stale (state sync, mine); a missed sweep hit in `torus_arms`; a weakened sweep-row pin; filings without `file:line`; the `Step::Stop` Result used inside out; the twin localizer's verbatim copies.
    - A: the nextest cost comment is the tier-`all` trap; the exit is read in two places.
  - **Adjudication:** everything is TAKEN. The fix pass went to the lane at 02:05Z. The MAJOR's fix goes to a confirming review on the fix head.
  - **Class (logged):** a certificate whose premise is checked about one point and applied about another fails open in the gap. Here `near` is about p and the bound about b. `Pair::sector`, the older end-on-rim reading, gates exactly this ("an end whose foot on the edge lies past the band") and the new copy dropped the gate. Two readings of one role drift on their preconditions.
- 2026-11-30 02:30Z — **PR 7872 fix pass accepted** (head `9e0e0a06`, CI run 46336268823 green except the inherited mesh-budget job); orchestrator's read.
  - All eight items are in:
    - the skip is "a ring that lifts to no row", which covers lone-vertex rings, with the at-rest argument in the PR body;
    - the outer-refusal row turns the reviewer's mutant red;
    - the renamed row places points at and beside the ring;
    - the docs are made true;
    - two rows filed (SPLICE P3 cover window, ONECOPY P1 one home);
    - the pin's looseness is explained;
    - the lily ring points are measured as tube-edge crossings, not vertices.
  - The lane's second filing duplicated `green/main-red-the-mesh-budget-job-runs-six-hours`. I deleted it and folded its measurements into that row.
- 2026-11-30 02:30Z — **State sync for PR 7872**, done after main was merged into the branch:
  - closed `lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass`;
  - re-parked SECTARMS' `a-nurbs-face-against-a-torus-has-no-section-arm` on wall 8's new stops (the rider row and ssiedge's tube-straddles row) beside `c5-plane-torus-cone-cylinder-arms`;
  - recorded no model-comparison row (rule 12).
- 2026-11-30 02:40Z — **PR 7872 merged** (`4fb72bac`, head `215b3006`).
  - The merged head adds only merges of main and tracker edits to the green head `9e0e0a06`. The one job not green is the inherited mesh-budget job.
  - The lane's state-sync commit (folding its duplicate mesh-budget row) arrived alongside mine. I kept its version.
  - Lane `session_01VyvYnLJbshaEc4H9aza7SV` is archived.
- 2026-11-30 04:00Z — **PR 7876 fix pass reported**, head `5f73d605`. CI run 46347757664 is green except the inherited mesh-budget job. Dropping the nextest cost comment took the PR off tier `all`, and with it the three inherited reds.
  - **The MAJOR:** an exit is now read only for an end decided on its edges, and `holds` keeps the side bound inside the ball `near` certified. Both probes are now rows.
  - **The mutants:** the union of both reviewers' mutants is killed by named rows, except three that are argued by magnitude.
  - **The rest:** the pin is structural; the rows are filed or updated; klein walls 3/4 are unchanged; `off_face` costs 0.19 s across klein's test.
- 2026-11-30 04:01Z — **PR 7876 confirming review dispatched**, on the fix head, reviewing the whole unit. Reviewer is Fable 5.2. No draw is taken and no row is recorded (rule 12). The tier reason is a soundness MAJOR fixed in certified logic.
- 2026-11-30 04:30Z — **PR 7876 confirming review** (head `5f73d605`; reviewer `session_01VyvYnLpCMjJbpcoTzaqHbw`, Fable 5.2; evidence `splice/review-7876c-19cb` @ `d42180f8`): **NOT-MERGEABLE-AS-IS**.
  - **First MAJOR: confirmed closed.** The reviewer probed risers at 0.5, 0.95 and 1.05 R, p at band distance, p near a corner, and off-span footing.
  - **New MAJOR, DEMONSTRATED.** The exit's side is decided by `prove`, with no band, so a crossing 0.5ε above the rim reads `off_face = Ok(true)` while the placement door reads it `OnEdge`. That drops a meeting where main refused. Ruled MAJOR because the argument is dominant:
    - the module's own ball rule clears nothing within escalate of an edge;
    - `k_stats::prove`'s doc reserves an in-band question about a gap in metres for `decide`.
  - **MINOR, DEMONSTRATED.** Twelve more mutants survive. The rows' `exit_at` re-implements `near`, which hides two of them.
  - **Fix pass 2 sent:**
    - decide the side past the band;
    - a row per surviving mutant, or an argument at the code site;
    - the rows call the real `near`;
    - name the constants, read `holds` once, give the quarter sheet one builder, correct the corner filing.
  - **The same reviewer confirms the delta.**
  - **Class (logged):** a certificate that reads a band-sized geometric gap with a band-free `prove` clears inside the band, where every placement door reads on-edge. "Decided in ℝ" is not "decided past the band". A certified reading beside a placement door must clear by the same band, or the two answer differently about one point.
- 2026-11-30 04:36Z — **PR 7876: the lane stopped at a design fork** rather than pick one: what a span end owns in the band's gap.
  - Deciding the exit's side by the band, as ruled at 04:30Z, turns every leaving row red. Points at chord s ∈ (ε, escalate) from an end on the edge are in the gap of the end and in the gap of the edge at once, and no reading clears them.
  - The tree reads that gap two ways today. `place_param` refuses a chord in it. The held-end reader in the same file (`curve_pair/span.rs`) holds an undecided order at the end, and `wall_crossing`'s doc says "a root the band cannot separate from an endpoint is that endpoint's own incidence".
  - That is a band doctrine with several viable answers, so I treat it as a fork: designers first, then an `[ev]` PR if the answer is Ev's to give. The row is set `design: true`.
- 2026-11-30 04:36Z — **Fork dispatched to three designers**, concurrent, one problem statement with no candidate solutions (`docs/DESIGN-FORK-PROTOCOL.md`). Draws are on `analysis/design-fork/what-a-span-end-owns-in-the-bands-gap`.
  - Designers by label: A `session_01VyvYnLXWFwTfGUtRyVaPzZ`, B `session_01VyvYnJrwG3o3Lky6DNT4s3`, C `session_01VyvYnMDGgCsheUxqTbZHQy`.
  - The lane does the fork-independent half of fix pass 2 meanwhile. The side decision stays as on `5f73d605`, and the reviewer's band probe lands `#[ignore]`d until the ruling.
- 2026-11-30 04:55Z — **Fork "endgap": all three first reports in** (labels only; texts on `splice/fork-endgap-reports` @ `1e3a7946`).
  - **Common ground:** all three reject the `prove`-decided exit, and agree the end owns the stretch the band cannot separate from it.
  - **Split 1, the mechanism:**
    - A: a topo "hold", made of a chord cell plus a proved monotone exit run.
    - B and C: delete the exit and read the end's meeting through the boundary pass (`curve_face::boundary`, `curve_pair::meet`).
  - **Split 2, the chord gap:**
    - A: owned only where the end is decided Zero.
    - C: owned wherever no boundary meeting is in play.
    - B: refuses, as `place_param` does.
  - **Split 3, the ratified text:**
    - A: DESIGN `[verdicts]`.
    - B and C: the geom-brep README curve × face clause.
  - **All three changed the framing:** the band should not be asked to place those points. **All three propose ratified text**, so this goes to Ev as an `[ev]` PR.
  - **Round 1 sent** to all three, each shown the other two reports, with the three splits named.
- 2026-11-30 05:05Z — **Fork "endgap" reconciled and sent to Ev: `[ev]` PR 7887.**
  - Two rounds; all three designers agree. Each sees the face's boundary through the boundary pass and the placement door only, with no exit certificate.
  - The boundary pass carries each end meeting's stretch. A piece in an end's stretch that holds no other meeting is the end's; every other piece is placed once at a point clear of the boundary.
  - One end rule: a root joined to an end by an on-object run is the end's; a gap chord otherwise escalates.
  - Ratified text: one passage in the geom-brep README's C5 curve × face clause. The row's recommendation half is committed on the PR (labels only), and I am subscribed to the PR.
- 2026-11-30 05:05Z — **Orchestrator calls on the residual differences:**
  - both point-3 tightenings taken;
  - the end rule becomes its own unit, landing before the stretch reading (A's order);
  - B's interim taken: PR 7876 lands with no exit at all (the in-walk ball settle and the filings), witnesses re-pinned to today's refusal. A band-decided exit clears nothing a witness needs, and point 1 deletes it.
  - The PR 7876 lane was told at 04:57Z to stop the exit-mutant work, measure the boundary pass on both witnesses' seams, and reshape the PR to that interim.
- 2026-11-30 06:35Z — **PR 7876 reshaped to the interim** (head `a2448b62`, CI run 46363772901).
  - **Removed:** the exit certificate.
  - **Kept:** the in-walk ball settle and the end-band settle (chord decided Zero), each with a row that goes red without it.
  - **The band probe is live:** the reviewer's crossing 0.5ε outside the rim is kept at every δ and ε.
  - **Both witnesses are back at main's stop and payload**, at the off-face reading's end cluster (gap 2). Gap 1, the piece budget, is fixed.
  - **CI** is green except the inherited mesh-budget job and `test (app)`. That red is main's, from STRUT's `56ba8f7e3`, filed as `strut/main-red-the-profile-layers-reversed-joint-export-is-neither-carried-nor-listed` (P1).
- 2026-11-30 06:35Z — **The boundary pass, measured on both witnesses** (ε 1e-9, on `ef72663d`, instrumented at `composite_count`):
  - **The sweep rim-arc seam (6v1 vs 3v1):** one end meeting on boundary vertex 0, where the rim is split at the seam's start. No cut inside; the run's middle foot is placed `Out`. As the design predicts.
  - **Klein (10v1 vs neck 4v1):** one end meeting on a vertex. No cut inside, but the run's middle foot lands `OnEdge(14v1)`, so the door needs a point decided clear of the boundary (designer B's tightening).
  - **`meet` exposes no stretch extent** for an end meeting (`Hit::End(SpanEnd)` carries no interval). That is the one piece of new plumbing, in geom-brep.
  - **Where the follow-up lands:** topo and geom-brep, not `curve_pair`'s walk. Posted on PR 7887 for Ev.
- 2026-11-30 06:40Z — **PR 7887's body updated in place** with the boundary-pass measurement. **PR 7876's interim** (head `a2448b62`) sent to the same confirming reviewer, `session_01VyvYnLpCMjJbpcoTzaqHbw`, for a whole-unit FULL review, with six claims.
- 2026-11-30 07:05Z — **PR 7876 interim's confirming review** (head `a2448b62`; reviewer `session_01VyvYnLpCMjJbpcoTzaqHbw`, Fable 5.2; evidence `splice/review-7876c-19cb` @ `335d0436`): **APPROVE-WITH-FIXES**, no MAJOR.
  - **Held:** the exit is gone; the in-walk ball is sound; the end-band settle is `place_param`'s rule, and stricter; the band probe is kept at every δ and ε; the pncad red is main's.
  - **MINORs, all DEMONSTRATED row gaps:**
    - the in-walk ball row passes at 1e-6 without the ball;
    - no row says a refusal never turns a piece Off;
    - no row says a gap chord is not the end's;
    - mutants E, F, G and H survive.
  - **Style:** two filings overstate the fix; the module doc's limit cites nothing.
  - **NOTE:** the demos job was skipped on this head.
  - **All taken.** A small fix pass is sent, and it gets the orchestrator's read.
- 2026-11-30 07:15Z — **Filed the fork's two follow-up units, both P0 and parked on `[ev]` PR 7887:**
  - `one-end-rule-for-every-lane` (M), which lands first;
  - `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door` (H), which also waits on the end rule.
- 2026-11-30 07:15Z — **The seam row is re-parked** on the stretch unit: `a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band` is closed by that unit, not by PR 7876's interim.
- 2026-11-30 08:05Z — **PR 7876 merged** (`d77a162c`, head `29c58983`, CI run 46375113660).
  - The fix pass's rows turn mutants A, B and C red at all three ε; D–H are argued at their sites. That was the orchestrator's read.
  - Klein walls 3/4 and the sweep rim-arc row were re-run locally and are at main's stop. The demos job was skipped by the filter.
  - Every job is green except the inherited mesh-budget one.
  - Lane `session_01VyvYnKgykLH6zZGRRE1rVA` is archived. No model-comparison row is recorded (rule 12).
- 2026-11-30 08:06Z — **A new P1 arrived from main:** `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` (filed by TANG on SPLICE's `curve_face` ground). It is two instruments for one claim. TANG's two designers agree on the final state: `pose`'s general `Lies` reads C2 limb 2, and the closed-form rungs are kept only as fast paths where better conditioned. So it is an elaboration of an agreed design, not a fork, and it is dispatched.
  - **Letter M; tier single FULL review.** The reason: it changes when `pose` certifies `Lies`, which every curve × surface consumer reads.
  - Branch `splice/pose-lies-reads-limb2`.
  - Lane `session_01VyvYnHjqatnPGUmVQ2qTdd`, dispatched 08:02Z.
- 2026-11-30 08:36Z — **The pose/limb-2 lane stopped at a contract fork** (branch head `12142791b`; its measurement is in the row on that branch). It changed no production code.
  - **What limb 2 does:** it certifies the Villarceau circle and the designers' probes.
  - **Rungs that keep their place:** four closed-form rungs answer at 1e-12 where limb 2 refuses (torus coaxial, meridian, first-harmonic coaxial, plane × conic offset). Three rungs have no such row.
  - **Cost:** limb 2's miss costs about 500× today's sampled ruling-out.
  - **The blocker:** `pose` is instantiated at the dual (via `topo::split` on a `Replay<Dual64>`), while limb 2 needs a certifying scalar. Tightening the bound rippled through at least 77 files and broke the dual replay.
  - **The open question:** how a certified `Lies` reaches every scalar, a dual agreeing with its base, and whether a cheap uncertified screen may stand in front. It touches DL1 and the scalar contract, so it is treated as a fork. The row is set `design: true`.
- 2026-11-30 08:36Z — **Fork "poselies" to two designers**, concurrent, one problem statement with no options (`docs/DESIGN-FORK-PROTOCOL.md`). Draws are on `analysis/design-fork/how-a-certified-lies-reaches-every-scalar`.
  - Designer A: `session_01VyvYnM9WxAFsvzcwgQYceC`. Designer B: `session_01VyvYnLEUqCaxauSH9T3fSL`.
  - The implementer lane is held, to build from the ruling on the same arm.
- 2026-11-30 08:55Z — **Fork "poselies", round 1: the designers crossed.**
  - B took A's mechanism, a method on the row-306 per-scalar trait. B withdrew `Real::Value: CertifiedBounds` because the bounds gate reads spellings and could not see a bracket read through an implied `T::Value` bound.
  - A took B's three smaller points: every `Lies` from the reader; a new `PoseRefusal` arm for a kernel limit; closed forms first.
  - Round 2 sent the consolidated statement (`splice/fork-poselies-reports` @ `c541aa06`). I posted a seam note on GERM's log: one trait, shared with U4d, and its bound must reach `splitting::reduce`.
- 2026-11-30 09:00Z — **Fork "poselies" reconciled and sent to Ev: `[ev]` PR 7898.** Both designers agree after two rounds.
  - One within-band reader, lifted from C2 limb 2, staged as closed forms, then a measured miss, then the enclosure. Every `Lies` comes from it, and so do the edge certificate and the tangent witness.
  - A dual reaches it through one method on the row-306 per-scalar trait, which forwards the value view to its base. That is ONE trait, shared with GERM's U4d, and its bound reaches `splitting::reduce`.
  - Ratified text: a DL5.3 sentence, plus C5 and C2 wording. The row's recommendation half is on the PR. I am subscribed to it.
  - The row is parked on 7898, and the implementer, designer and reviewer sessions are archived. The build re-dispatches from the measurement on `splice/pose-lies-reads-limb2` @ `12142791b` once Ev rules.
- 2026-11-30 09:00Z — **Sitting ends; program set `ready`.** Every P0/P1 row is now parked:
  - on Ev: PR 7887 (the end rule and the stretch reading, which close the klein seam row) and PR 7898 (pose/limb-2);
  - on other programs: CLEAR's embedding gate, and the curved-demo joins' section arms.
  - Open P2/P3 rows remain dispatchable.
  - **Merged this sitting:** PR 7872 (lily wall 8 past the pierce pass), PR 7876 (the no-exit interim: the in-walk ball settle), and tracker PRs 7885 and 7896.
  - **Filed:**
    - SPLICE: `one-end-rule-for-every-lane` (P0), `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door` (P0), `a-placeholder-in-a-torus-faces-loop-abandons-its-chart-window` (P3), and PR 7876's face-reading and cpair rows.
    - ONECOPY: `a-placeholder-bounds-nothing-is-spelled-in-five-region-readers` (P1).
    - STRUT: `main-red-the-profile-layers-reversed-joint-export-is-neither-carried-nor-listed` (P1).
  - **For a successor:** when Ev answers 7887 or 7898, record the decision (the fork-log row's second commit, with the label→model mapping from `analysis/design-fork/what-a-span-end-owns-in-the-bands-gap` or `analysis/design-fork/how-a-certified-lies-reaches-every-scalar`), amend the text, merge, then un-park the units. The pose/limb-2 build re-dispatches on the same implementer arm (`analysis/model-compare/splice-2026-11-30`).
- 2026-11-30 16:40Z — **Ev approved `[ev]` PR 7898** ("sounds good!", on the PR, 16:32Z). The PR is merged (`77e488db`): the DL5.3 sentence and the C5/C2 within-band reader text. The row's second commit carries Ev's decision, a match with the designers' agreed recommendation, and the label mapping.
- 2026-11-30 16:40Z — **SPLICE picked back up (`active`).** `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` is un-parked and its design flag cleared, so it is a dispatchable P1.
  - The build is re-dispatched to the same implementer arm, starting from its measurement branch.
  - GERM's U4d has not landed, so this unit creates the shared per-scalar trait. It builds on the existing sealed lane trait in `geom-brep` (`NurbsLaneOf`, `lane_seal`), and the seam note on GERM's log stands.
  - The tier stays a single FULL review.
  - Lane `session_01VyvYnLhmuKCgX3gdDE57qj`, dispatched 16:34Z.
- 2026-11-30 16:50Z — **Ev approved `[ev]` PR 7887** ("sounds good!", on the PR, 16:43Z). Merged as `f81a64fb`: the C5 curve × face text. The row's second commit carries Ev's decision, a match with the three designers' agreed recommendation, the tokens and the label mapping.
  - `one-end-rule-for-every-lane` is un-parked and becomes a dispatchable P0.
  - `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door` stays parked, now on the end rule only.
- 2026-11-30 16:50Z — **Fixed a broken main I caused.** PR 7887's merge carried conflict markers into `docs/DESIGN-FORK-LOG.md`: merging main into the `[ev]` branch conflicted on the log rows, and my `git commit -qam` swept the conflicted file in. The same thing happened on my orchestrator branch earlier this sitting (caught before main).
  - Fixed by PR 7908 (`f99c4112`): the three marker lines removed, rows 7883, 7887 and 7903 all kept. Main was grepped clean.
  - **Class (logged):** a merge that stops on a conflict, followed by `commit -a`, commits the markers. The rule (`memories/agent-lane-operations.md`) is to grep the whole tree for markers after any merge. Here that grep was skipped because the merge ran in the same shell command as the commit. Merge in its own call, check its exit status and the conflicted-file list, and only then edit and commit.
- 2026-11-30 16:55Z — **`one-end-rule-for-every-lane` dispatched.**
  - **Letter M; tier single FULL review.** The reason: it changes how three readers in two crates (`wall_crossing`, `curve_face::cross::place`, `Span::place_param`/`held_end`) place a root near a span end, and a wrong reading drops or invents a meeting.
  - Branch `splice/one-end-rule`. The implementer is drawn after this commit.
  - Lane `session_01VyvYnMJhcSCnTgGtp2dVfd`, dispatched 16:45Z.
- 2026-11-30 19:05Z — **PR 7920 (`splice/one-end-rule`) reported:** head `4bc729b8`, CI run 46476257900 green except the inherited mesh-budget job.
  - **Measured on main:** the three readers disagreed both ways on a joined root. At 5ε `meet` reads End while `cross` refuses and `wall_crossing` escalates; at 50ε `meet` refuses while the other two read Inside or Pierce.
  - **The change:** one home, `Span::place_root`/`end_rule`. The run is certified for curve × face by `carrier_distance::run_on`, moved from topo, and a trim guard applies where the boundary reaches the run.
  - **Rows moved:** four rows were re-read, not restored to their old pins.
  - **Filed:** the curve-pair reader past the escalation needs a different certificate; the split plane's window is a second statement of the rule.
  - **The lane's open doubts:** the past-end and touch readings, the bounds-gate count going 4 → 6, and `Meeting::joined` versus a variant.
- 2026-11-30 19:05Z — **PR 7920 to a single FULL review**, on frozen head `4bc729b8`, reviewer `session_01VyvYnHYXhexX1roDMQB8tz`. The reviewer arm was drawn and committed to the analysis branch.
- 2026-11-30 19:45Z — **PR 7920 single FULL review** (frozen head `4bc729b8`; reviewer `session_01VyvYnHYXhexX1roDMQB8tz`; evidence `splice/review-7920-3848`): **NOT-MERGEABLE-AS-IS**.
  - **Held:**
    - the rule's home;
    - the run certificate, fuzzed over 400k runs with the worst point at 0.999995ε and no violation;
    - the sphere-region re-pin;
    - the bounds-gate count going 4 → 6, a legitimate entry change.
  - **MAJOR 1:** three readers drop a run-joined root with no trim reading. The plane lane and `composite_count` drops are DEMONSTRATED at their input; `cross::place` absorbs a 30ε root. The README sentence is false at the first two.
  - **MAJOR 2:** `pose::reaches` still reads chord-only, giving End, refuse, End at 0.5, 5 and 50ε.
  - **MINORs:**
    - the census reads an end touch as stale;
    - the rows cannot go red under the curvature, off-axis or run-length guard mutants;
    - classify checks that *some* end is recorded rather than the joined one;
    - `place_at`'s held arm changed undisclosed.
  - **Style:** the curvature/clearing bound now exists twice, in two crates, signs flipped; more statements of the rule remain; sweep misses.
  - **Adjudication:** all taken. The fix is structural: the run becomes a type every consumer must handle.
  - **Touch reading ruled by me:** a touch inside the span is the end's where its in-band arc reaches the end, up to ~√ε along. The reviewer suggested it might be Ev's. I keep it as the ruling's literal text ("whatever its chord") and C5's stretch rule, not a new fork. The PR body states it with the measured lengths.
  - **The same reviewer confirms after the fix pass.**
  - **Class (logged):** a value that changes how consumers must read a meeting, carried as an optional field, lets every old consumer compile unchanged and keep its old reading. A run-joined end was read as a chord end at five sites. Carry such a value in the type the consumers match on.
- 2026-11-30 20:10Z — **Fable usage limit reached.** PR 7920's implementer (session_01VyvYnMJhcSCnTgGtp2dVfd, the Fable arm) stopped at 19:50Z on the account's Fable limit, which resets on 2026-12-07 at 00:00Z, five minutes into fix pass 1. It pushed nothing past `4bc729b8`.
  - **Rule 12** (`docs/MODEL-COMPARE-PROTOCOL.md`) applies: I asked Ev in chat whether to proceed on Opus or pause until the reset, and I dispatch nothing in a Fable agent's place until Ev answers.
  - **Still running:** the pose/limb-2 build (Opus arm, PR 7923), which is unaffected.
  - **Draws waiting:** that unit's reviewer draw, when it reports, waits on the same answer.
- 2026-12-01 06:30Z — **PR 7923 (`splice/pose-lies-reads-limb2`) reported** (head `faad6b6e`), building the ruled final state.
  - **The reader:** `geom_brep::within_band::read`, staged (a) closed forms, each one function shared with the pose; (b) a measured miss at 5 points; (c) limb 2.
  - **Who reads it:** every `Lies` comes from it, and `not_lies`/`PoseRung::NotLies` are gone. `PoseRefusal::KernelLimit` is new. The edge certificate's limbs and the tangent witness read the reader.
  - **How every scalar reaches it:** the sealed `ScalarLanes` trait, with a dual forwarding to its base. The bound reaches `splitting::reduce` and `cross` (~340 sites, listed in the PR body).
  - **Rows:** the Villarceau circle, Dual64 against f64; an ellipse decided to lie on a surface; a stage-(b) miss; a thin-ring KernelLimit; and the closed forms as SHELL's acceptance set. GERM's Villarceau row is closed.
  - **Lily wall 8 at 1e-12 moved:** it now reaches `GermSectionUnbuilt` (the march budget). The lane filed SPLICE P0 `lily-wall-8-at-1e-12-spends-the-stem-sections-march-on-limb-2-against-the-thin-torus`.
  - **Also filed:** rows on NEARPOINT, SSIEDGE and PCERT.
  - **Local sweep:** every red outside the lane's own fixes reproduced at merge base `3f97b223`.
- 2026-12-01 06:30Z — **Friction: the hosted runner queue.** PR 7923's run 46583717671 has been queued since 05:32Z, with 24 runs queued and 9 in progress repo-wide. Queue time counts against neither CI bar and is a finding of its own (`memories/orchestration-model.md`). The lane's earlier heads' runs were also queued and then superseded.
- 2026-12-01 06:30Z — **PR 7923's reviewer draw held** on Ev's rule-12 answer: Fable is out until 2026-12-07, and the question was asked in chat 11-30 20:10Z. Under "proceed", the review is dispatched on Opus with no draw and no row; under "pause", it waits.
- 2026-12-01 11:25Z — **PR 7923 green bar main's reds** (head `eb082e16`, CI run 46624789303).
  - **The 1e-12 ruling row:** main's. It fails the same on main's tip, and `pcurve_cache` is main's byte for byte. Filed on GREEN.
  - **The closed-forms acceptance row:** red because main now certifies the old 500 m plane placement by the enclosure alone. The placement moved to 3 km, where the closed form is still needed, and the PR body measures why.
  - **The merge with main:** main's new plane gate (`extremes_residual_as`) is shared by the pose and stage (a).
  - **The other reds:** all main's and filed on GREEN (cone frame census, torus ring rows, prism corner, `recourse_roster`, `offer_rows`, `square_search`, the tools baseline census).
  - **The review** waits on Ev's rule-12 answer.
- 2026-12-01 17:27Z — **Both open PRs conflict with main.**
  - **PR 7923:** its lane was asked to merge main.
  - **PR 7920:** it has no live lane, because the Fable implementer stopped at the limit. Its conflict is left for the fix pass, which merges main first.
  - **Both still wait on Ev's rule-12 answer.** Check-ins stop here; Ev's next message restarts the session.
- 2026-12-02 — **Fable is back** (Ev, in chat). Nothing was dispatched in a Fable agent's place during the outage, so PRs 7920 and 7923 still record rows (rule 12; noted on `analysis/model-compare/splice-2026-11-30`).
  - **PR 7920:** its implementer is resumed in the same session on fix pass 1, merging main first.
  - **PR 7923:** the reviewer arm is drawn. The lane is merging main again, and its next head is the one frozen for review.
- 2026-12-02 12:10Z — **PR 7920 fix pass 1 reported**, head `b130054a`, CI run 46874886181. Every red is main's and filed on GREEN.
  - **The adjudicated list is done.** The run is a typed `OnSpan::Joined`, so the compiler forces every reader, and `pose::reaches` reads `place_root`.
  - **The mutant rows:** all four certificate and guard mutants are now red on named rows.
  - **Unasked fixes:** `factored_crossing`, `end_owned_tangencies` and `covered_posture`, needed after main's merge.
  - **Lane decision, confirmed by me:** where the trim guard cannot clear a run, the root is read at its own place, which is main's reading, rather than refusing.
    - Strict refusal broke `sweep`'s `short_arcs_at_a_crescents_tip`, a union main builds, because its run ends on a boundary vertex.
    - The fallback drops nothing and refuses nothing main builds.
    - It is the point-by-point reading the ruled text retires, so it is noted on the stretch unit as that unit's to replace.
- 2026-12-02 12:10Z — **PR 7920 confirming review dispatched** to the same reviewer (`session_01VyvYnHYXhexX1roDMQB8tz`) on frozen head `b130054a`, reviewing the whole unit. The claims cover the fallback's soundness and the readers left reading a `Joined` end as an end.
- 2026-12-02 12:20Z — **PR 7923 frozen for review** at `7892b72c`, CI run 46865027361, after merging main's U4c (the plane wrapper removed) and its radii changes.
  - **slit's Villarceau certificate arm is deleted** (9 samples plus a Lebesgue bound), under "every Lies from the reader". GERM's row is closed.
  - **What moved at slit:** the fat torus's near miss now escalates, at 9.29e-9 in band. Main's off-by-a-point rows read On at 1 km and unread at 1e9 m.
  - **Every red is attributed to main.** The `m10_bulge` `surface_radius_positive` and impeller-digest reds may be unfiled; the review checks.
  - **Single FULL review dispatched** on the drawn arm, reviewer `session_01VyvYnHjLPMW…` (see the session list).
  - Correction to the line above: the reviewer is `session_01VyvYnHeEEvEYBLTPBjrrpe`.
- 2026-12-02 12:45Z — **PR 7920 confirming review** (frozen `b130054a`, same reviewer, evidence `splice/review-7920-3848` @ `080564f1`): **APPROVE-WITH-FIXES**, no MAJOR.
  - **Held:**
    - M1 and M2 are closed, with `OnSpan::Joined` matched exhaustively at every non-test reader.
    - All four mutants are red.
    - The fallback was gridded over 2,079 cells on the sphere cap against main. It never loses a pierce, never turns an escalation into a pierce, and never clears a refusal.
    - The gate pins are justified.
    - The run-certificate fuzz is unchanged.
  - **MINORs:**
    - six cells escalate where main read a window off the face, against a body that claimed "exactly as main";
    - a touch at a gap chord is read by its run, not its arc (unreached).
  - **NOTEs:** several roots in one run now refuse; stale body text; no `composite_count` row.
  - **Style:** the own-place fallback is written three times and already disagrees on `Place::End`; `reach: None` gives "no pose" a second meaning.
  - **Adjudication:** all taken, as a small fix pass that gets the orchestrator's read before merge.
- 2026-12-02 13:30Z — **PR 7923 single FULL review** (frozen `7892b72c`; reviewer `session_01VyvYnHeEEvEYBLTPBjrrpe`; evidence `splice/review-7923-0d48` @ `c5f31ba8`): **APPROVE-WITH-FIXES**, no MAJOR.
  - **Held:**
    - stage (b) is sound;
    - stage (a) never contradicts (b) over 19,200 coaxial torus circles out to 1e8 m;
    - no Lies is decided outside the reader;
    - the fat torus's near miss escalating is right (a true miss of 9.3e-9 is in the gap);
    - the dual trail is equal;
    - KernelLimit never routes to InBand;
    - the four kept closed forms (sphere-first, coaxial, meridian, plane) are each pinned.
  - **MINOR-1:** the quadric Lane arm of stage (a) has no row showing it is needed, and it turns proven decisions numeric (m10_bulge boss `ssi_hull_sup` 20 → 8).
  - **MINOR-2:** the torus arm is unguarded against in-band reads (M2t survives). The reviewer's row kills it.
  - **MINOR-3:** two unfiled main reds, the impeller digest and `m10_bulge`'s `surface_radius_positive`.
  - **NOTEs:** body misstatements, and an untraced kissing-tori acceptance.
  - **Style:** two channels disagree on what the reader decided; `Unsettled::Degenerate` has a second meaning; `ConeRead` has parallel variants; a by-name exclusion; a stale row name; locus unstated; a stale doc.
  - **Adjudication:** all taken. The Lane arm is dropped unless a row shows it is needed, per the ruling's "only where a measured row needs it". The fix pass went to the lane.
- 2026-12-02 14:20Z — **PR 7920 fix pass 2 accepted** (head `fbf72402`, CI run 46892602087; kernel red only on main's three filed rows). This was the orchestrator's read.
  - **The six regressing cells:** they now read main's window. There is a row at three slopes.
  - **A touch at a gap chord:** it reads the window's hull with its arc.
  - **One home:** `curve_face::own_place` is the fallback's one home.
  - **Typed cases:** `JoinedKind` names its cases.
  - **`composite_count`:** it has a direct row, and fails loud on a touch.
  - **Mutants:** six are red.
  - **Filed:** P3 `own-place-panics-on-a-root-its-chord-puts-at-an-end`. A public door `unreachable!`s on a re-read chord; it should take `place_root`'s reading instead.
- 2026-12-02 14:20Z — **State sync for PR 7920:**
  - closed `one-end-rule-for-every-lane`;
  - un-parked `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door`, now P0 and dispatchable;
  - the model-comparison row rides as the last commit.
- 2026-12-02 14:30Z — **PR 7920 merged** (`12307984`, head `650f965a`; the model-comparison row is its last commit). The implementer session is archived.
- 2026-12-02 14:31Z — **`a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door` dispatched.**
  - **Letter H; tier DUAL.** The reason: it replaces every face reading's view of a boundary (`off_face`, `face_reading`'s windows, `lying_on`, `overlap`, the own-place fallback) with one reading, plus new plumbing in geom-brep (the end meeting's stretch out of `curve_pair::meet`). That is broad, hard to change later, and tricky certified logic.
  - Branch `splice/stretch-reading`. The implementer is drawn after this commit, and the dual pair's slot order at review.
- 2026-12-02 14:35Z — **Third conflict-marker slip, caught on the orchestrator branch.** A merge of main stopped on `one-end-rule-for-every-lane.md`, and the commit in the same command chain went through: lint failed, but `;` does not stop the chain. Fixed by taking main's file, which already carries the closing. Lint is ok, the tree is grepped clean, and nothing reached main.
  - The logged rule (12-01 entry) was not enough as written: "merge in its own call" still let a later call commit.
  - My practice from here: merge in its own Bash call, read its exit status and `--diff-filter=U` output, and only in a NEXT call edit and commit, never chained after a merge or a lint.
  - Stretch lane `session_01VyvYnJjpdi2RAVv8oQkv74`, dispatched 14:13Z.
- 2026-12-02 20:50Z — **PR 8039 (stretch reading) reported**, head `c17d4e17`, CI run 46951925093. Every red is main's and filed; the lane filed two new ones on GREEN, the rustdoc links and the prism corner at 1e-12.
  - **The build:**
    - `curve_face::stretch`: probes at Kε/4·2^k, then bisection;
    - `located_stretched`;
    - topo's `stretch_reading::read_run`, with the soundness step written once;
    - the twin localizers made one;
    - the own-place fallback retired from `joined_on_face`.
  - **The witnesses moved:**
    - klein walls 3/4 → `GermFrameUnsupported{Cone, Nurbs}`, as predicted;
    - the sweep rim-arc row → ssiedge's `TubeStraddles` (filed);
    - TANG's pole-to-pole row → `CurvedBooleanUnsupported{Sphere}`.
  - **Not wired, filed:** `lying_on`/`overlap::edge_witness`.
  - **Two departures from the ruled C5 text**, for the reviewers to judge:
    - stretches are computed only in `located_stretched`;
    - an unreadable member HOLDS the run instead of escalating as the pair reading's refusal.
- 2026-12-02 20:50Z — **PR 8039 dual review dispatched**, concurrent on frozen head `c17d4e17`, identical briefs with eight claims. Slot order was drawn (byte 123) and recorded on the analysis branch.
  - Reviewers: R1 `session_01VyvYnKEHtoLRfMTW1Mx4PP`, R2 `session_01VyvYnHZrp9r9Hbm2d6Ukdx`.
  - Blinding was checked: the branch's model-naming commit messages are merged-in commits from main (another orchestrator's and mine), none naming this unit's implementer.
- 2026-12-02 21:12Z — **PR 8039 R1 reported**: NOT-MERGEABLE-AS-IS. The MAJOR, DEMONSTRATED: the stretch probe never probes the span's end, so a short span's end piece absorbs a tail decided off the cell, and the answer flips with span length. Evidence `splice/review-8039-a7c2` @ `2035f115`. Adjudication waits for R2.
- 2026-12-02 21:20Z — **PR 8039 dual review, both reports in** (frozen `c17d4e17`; R1 evidence `splice/review-8039-a7c2` @ `2035f115`, R2 `splice/review-8039-a3f1` @ `cddd72af`). Both say NOT-MERGEABLE-AS-IS.
  - **The MAJOR is BILATERAL and DEMONSTRATED by both.** `reach_toward` never probes the span's end, so an end's `within` runs over a tail decided off its cell.
    - A span entering the face past its stretch reads `off_face == Ok(true)` at 76 nm, 4.9 µm and 5 mm. That is a silent drop; main kept it.
    - Unilateral (R2): `Cut::of` ignores the opposite end's meeting as a second meeting.
  - **Raised by both:**
    - surviving mutants (R1: M2 widen-to-reach, M3, M5 second-meeting hold; R2: M2b, M3, M5 K≥4, M6 ball arm);
    - the bounds entry needs its own ratification or a recast;
    - a third copy of the piece walk (`read_run` = `Walk::clusters`, `parting` verbatim, two predicate names for one test);
    - an undisclosed end-chord settle on windows;
    - an incomplete red list.
  - **Unilateral:**
    - R1: joined ends' refusal text is wrong and the pass's why is dropped; placement by tries, not one point decided clear; `BoundaryMeeting::stretch` Option ambiguity; `run_side` swallows faults.
    - R2: the ball arm is uncovered by the soundness step; the README joined-end sentence disagrees with the code (`Vertex`); undecided order at Interval leans to `End`.
  - **Departure 5(b):** R1 would ask Ev; R2 notes the ratified README text is met and the "own refusal" wording is in PR 7887's body, not the README. Adjudicated: carry the pass's why for joined ends, which meets both readings, so no `[ev]` question.
  - **Adjudication:** all taken; the bounds entry is recast through `decide`. One fix pass went to the lane, and the same two reviewers confirm after.
  - **Class (logged):** a probe ladder that stops at the last doubling below the span's length never samples the span's end. A stretch or window read off that ladder over-claims its tail, and what it owns then depends on where the length falls against the ladder. Any doubling search used as an ownership certificate must close its last interval.
- 2026-12-02 22:10Z — **PR 7923 fix pass accepted** (head `957bcc3b`, CI run 46974528053; every red is main's and filed). This was the orchestrator's read.
  - **The quadric Lane arm is kept, by the brief's own escape clause.** Dropping it turns five rows red at 1e-12 that are green on main (four topo `boxes::tests` rows and sweep's `session_box_reach`). Each is `KernelLimit` on a cylinder's circular edge. The m10/sym counts returned to the pre-fix-pass values and were re-measured.
  - **The rest is taken:** the M2t-killing row, the GERM-filed doc-link red, the kissing-tori acceptance traced, and S1–S8.
- 2026-12-02 22:10Z — **State sync for PR 7923:** closed `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice`. The model-comparison row is the last commit.
- 2026-12-02 22:15Z — **PR 7923 merged** (`0d7d0166`, head `bd6a9754`; the model-comparison row is its last commit). The implementer session is archived. `germ/a-villarceau-circle-lying-on-a-torus-is-unsettled` is settled by it, if still open: check it at the next state sync.
- 2026-12-02 23:58Z — **PR 8039 fix pass reported** (head `62a53c55`, CI run 46994372048; the lane reports every red as a filed main red).
  - **MAJOR:** `reach_toward` probes the span's end and bisects to escalate/4. `Cut::of` withholds an end's piece where any other meeting lies in its reach.
  - **MINORs:** admission is a decision. The cut's classes are the decided premise. The ball arm is removed. The two mutant rows are added.
  - **Filed:** P3 grazing-at-1e-4 and green `main-red-short-arcs-at-a-crescents-tip-...`.
  - **Lane's doubts:** the grouping of unordered cut points; the ball arm's removal; M3 has no killing row.
  - **Confirming review** sent to the same pair concurrently (R1 `session_01VyvYnKEHtoLRfMTW1Mx4PP`, R2 `session_01VyvYnHZrp9r9Hbm2d6Ukdx`), with those three doubts named.
- 2026-12-03 00:15Z — **PR 8039 confirming review, R2** (Opus, `session_01VyvYnHZrp9r9Hbm2d6Ukdx`, @ `62a53c55`): **APPROVE-WITH-FIXES**, MAJOR 0 / MINOR 2 / NOTE 4.
  - **The round-1 MAJOR:** CONFIRMED-FIXED, DEMONSTRATED (mutant R1 killed by both adopted rows).
  - **NEW MINOR:** M7 survives. The far-end half of `Cut::of`'s fix has no row.
  - **NEW MINOR:** `RunRead::side_at`'s `None` conflates "past the run" with "unproved", and `joined_on_face` maps it to `Vertex`. That is permissive at Interval. By inspection.
  - **NOTEs:**
    - the cancelled python suite and gate jobs need a re-run before merge;
    - the `sort_by` comparator answers Equal on undecided pairs, so it may panic at Interval;
    - the grouped sliver is unread and not documented;
    - M10 has no row.
  - Adjudication waits for R1.
- 2026-12-03 00:25Z — **PR 8039 confirming review, R1** (Fable, `session_01VyvYnKEHtoLRfMTW1Mx4PP`, evidence `splice/review-8039-a7c2` @ `aea0b8d5`): **NOT-MERGEABLE-AS-IS**, MAJOR 1 / MINOR 3 / NOTE 4.
  - **Round 1's MAJOR:** confirmed fixed.
  - **NEW MAJOR-A (DEMONSTRATED):** an arc with both ends on an edge, bulging 1.05·Kε into the face, reads off. Both end meetings are granted the whole span, because `Cut::of`'s other-end clause is inert: the other end sits exactly at `reach`. Mutants M5 and M5b survive.
  - **MINORs:**
    - `side_at`'s `None` conflation, shared with R2;
    - no row pins the 3Kε/4 premise;
    - M5 and M10 survive.
  - **NOTEs:**
    - sorting with a non-total order, shared with R2;
    - removing the ball arm is right, as R2 also says;
    - `Cut::of` silently drops a meeting with no stretch;
    - knobs that no row varies.
- 2026-12-03 00:25Z — **PR 8039 round-2 adjudication** (UNBLINDED):
  - **Taken:** everything.
  - **Coding:**
    - MAJOR-A is unilateral to R1, though R2's surviving M7 is the row gap for the same defect without the demonstration;
    - the `side_at` MINOR and the sort NOTE are bilateral;
    - the M10 gap is bilateral.
  - **Fix pass 2** went to the lane, then the same pair confirms.
- 2026-12-03 01:45Z — **PR 8039 fix pass 2 reported** (head `3c10c894`, CI run 47007281487; every job completed).
  - **CI:** the python suite and lint are green. Kernel, tools and demos are red, which the lane reports as main's filed reds.
  - **MAJOR-A:** an inclusive reach bound, with the arc row.
  - **`RunRead::at`:** answers `On`/`Past`/`Unproved`.
  - **Sorting:** `proved_order`. The sweep is filed as green P3 `a-sort-comparator-reads-an-unordered-pair-as-equal`.
  - **Rows:** one row pins the 3Kε/4 premise.
  - **Other items:** a missing stretch is a typed fault; the sliver doc is added; the grazing hold is measured as the walk's budget.
  - **Round 3** sent to both reviewers concurrently.
- 2026-12-03 00:35Z — **A crossed message:** the lane reported the duplicate GREEN row handled (head `04d4122c`) before it read fix pass 2. I pointed it at fix pass 2.
- 2026-12-03 01:57Z — **PR 8039 round 3, R2** (Opus, @ `3c10c894`, evidence `splice/review-8039-a3f1-r3` @ `99b19a8f`): **APPROVE**, 0/0/3.
  - **MAJOR-A:** CONFIRMED-FIXED, DEMONSTRATED. Mutants M7 and M11 are killed.
  - **The hug-and-bulge argument:** R2 probed 360 cases and found no counterexample.
  - **NOTEs:**
    - M12 (`Unproved` read as `Vertex`) survives. It is unreachable at f64, and no Interval joined-root row exists.
    - At Interval, `proved_order` can leave an inversion, which is grouped or skipped.
    - M13 and M10 survive, as a placement preference and a near-vacuous guard respectively.
  - Waiting on R1.
- 2026-12-03 02:00Z — **PR 8039 round 3, R1** (Fable, evidence `splice/review-8039-a7c2` @ `67a5240f`): **APPROVE-WITH-FIXES**, 0/2/3.
  - **MAJOR-A:** CONFIRMED-FIXED, DEMONSTRATED.
  - **MINOR-1 (DEMONSTRATED):** mutant M3b, which halves every `within`, survives. No row pins how far a meeting's `within` extends, so the 3Kε/4 premise is unpinned.
  - **MINOR-2:** M10 is unpinned in principle, for a carrier of small reach.
  - **NOTEs:**
    - `Unproved` has no row, and cannot have one at f64;
    - the mid-span hug-and-bulge case rests on the candidate generator;
    - the second-meeting hold is broader, a new refusal for short spans between two boundary cells.
- 2026-12-03 02:00Z — **PR 8039 round-3 adjudication** (UNBLINDED):
  - **Taken:** everything.
  - **Coding:**
    - MINOR-1 is unilateral to R1. R2 argued the premise had no separate mutation site; R1 built one.
    - M10 is bilateral, with R2 calling it a NOTE.
    - The f64-unreachable `Unproved` row is bilateral.
  - **Fix pass 3:** rows and body text only. It is the orchestrator's read; no fourth review round.
- 2026-12-03 02:20Z — **PR 8039 blind coding returned** (Opus 5.5 subagent; A/B byte 7, so A = R2 and B = R1, on the analysis branch).
  - **Round 1:** one bilateral MAJOR, demonstrated by both (`reach_toward` never probes the end). The secondary items are almost all bilateral.
  - **Tally:** 0 / 0.
  - **The near-miss:** R1's round-2 MAJOR-A (the other-end clause inert) is coded BILATERAL with R2's surviving M7 at the same clause, which is an equivalent mutant, with a severity divergence. Coded unilateral instead, it would be B (R1) over A (R2) 1. The coder's call stands, per rule 7.
  - Not an M-tier miss: the unit is H.
- 2026-12-03 02:58Z — **PR 8039 fix pass 3 accepted** (head `7afc506b`, CI run 47017006137, every job completed). This was the orchestrator's read.
  - **The commit:** `2e3d16fa` adds only rows. The crossing row reads just inside each end of `within` and between `within` and `reach`, and the lane saw M3b go red.
  - **The body:** lists M10 as unpinned, the broader second-meeting hold, and the hug-and-bulge case resting on `meet`'s candidate generator.
  - **CI:** the kernel reds are exactly main's five filed rows, checked from the job log. The tools and demos reds are main's.
- 2026-12-03 02:58Z — **State sync for PR 8039:**
  - closed `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door` and `a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band`;
  - `curved-demo-joins-build` no longer blocks on the seam, and klein walls 3 and 4 now stop at the NURBS × cone germ frame;
  - the lying_on/edge_witness residue was already filed by the lane;
  - the model-comparison row rides as the last commit.
- 2026-12-03 03:05Z — **PR 8039 merged** (`30652394`, head `ad0036f4`; the model-comparison row is its last commit). The implementer and both reviewer sessions are archived. The orchestrator branch's merge of main conflicted on the closed stretch row; main's copy was taken.
- 2026-12-03 03:15Z — **The lily wall 8 P0 is parked** on SHELL's `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`, the fix the row itself names. That row is re-banded P1 → P0 by the band-inheritance rule, with a note in it.
- 2026-12-03 03:15Z — **`the-teapots-spout-union-builds-and-the-montage-draws-it-apart` (P1) specced for dispatch.**
  - **Letter L; tier single STYLE review.** The reason: demo plumbing (the montage, the exports and the gallery row draw the joined union where it builds). It can be believed by reading it; whether the joined body meshes is measured, not reasoned.
  - Branch `splice/teapot-joined-montage`. The implementer is drawn after this commit.
- 2026-12-03 03:20Z — **Teapot montage unit dispatched.** The implementer draw is byte 2, Opus, on the analysis branch. Lane `session_01VyvYnHDE6Y6y59qoq8SAza`, branch `splice/teapot-joined-montage`. The joined body's mesh is to be measured at each ε, with any mesh stop filed rather than drawn over.
- 2026-12-03 05:15Z — **PR 8068 (teapot montage) reported** (head `c88ffcd3`, CI run 47037230381; lint green; demos red only on main's impeller digest, filed by GREEN).
  - **The joined teapot does NOT mesh** at 1e-6 or 1e-9: `chords::chart_image` refuses `UnsupportedCurve` on the sphere × NURBS section edge. That is wall 2's stop, `tesslane/cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`. At 1e-12 the join refusal is unchanged.
  - **Nothing ships joined.** The PR pins the mesh stop (`wall3_mesh_pinned`), makes the prose true, and parks the unit on the tesslane row.
  - **Filed:** splice `the-umbrellas-join-stop-check-never-runs-and-main-has-drifted-from-it`. The tour lib's `test = false` means `walls.rs`'s umbrella check never compiles.
- 2026-12-03 05:15Z — **My slip, found by that lane:** 8039's state sync took the closed seam row off `curved-demo-joins-build`'s blocked_on without adding klein's new stop. `sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm` is added here. The code side (`CURVED_JOIN_STOPS` naming the closed row) is in the lane's filing.
  - **Class:** a state sync that moves a witness past a stop must re-point the umbrella's blocked_on at the new stop, not only remove the old one.
- 2026-12-03 05:15Z — **PR 8068's single STYLE review** is drawn after this commit, on frozen head `c88ffcd3`.
- 2026-12-03 05:20Z — **PR 8068 STYLE review dispatched.** Reviewer draw: byte 243, Fable, on the analysis branch. Session `session_01VyvYnLNmQ9Cz29faQKLbrQ`, frozen `c88ffcd3`.
- 2026-12-03 05:35Z — **PR 8068 STYLE review** (Fable, `session_01VyvYnLNmQ9Cz29faQKLbrQ`, frozen `c88ffcd3`): **APPROVE-WITH-FIXES**, MAJOR 0 / MINOR 2 / NOTE 4, plus 7 style items.
  - **DEMONSTRATED:** the pin goes red with "MOVED" when the partner kind changes. The mesh attempt costs 142 µs, so the 976 s is the union.
  - **MINOR 1:** the retire text names a joined pot that does not exist.
  - **MINOR 2:** a stale "which refuses" doc on `spout_union`.
  - **NOTEs:** the caption is ε-static; the "then" cell is by analogy; a claim rests on an uncommitted probe; the "by geometry" wording.
  - **Style:** a duplicated pin closure, among others.
  - **Adjudication:** all taken, in one fix pass. The orchestrator reads it.
- 2026-12-03 06:15Z — **PR 8068 fix pass accepted** (head `67a5b560`, CI run 47043730837: lint green; demos red only on main's impeller digest, checked from the job log). This was the orchestrator's read.
  - **Taken:** every item. One retire line per branch; the 1e-12 caption; the "then" cell worded as an analogy; the both-joined claim dropped; the pin wording made true; one private pin helper.
  - Not re-run at 1e-9; that branch's logic is unchanged.
- 2026-12-03 06:15Z — **State sync for PR 8068:** the unit row is parked on `tesslane/cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`, as the PR leaves it. The model-comparison row rides as the last commit.
- 2026-12-03 06:25Z — **PR 8068 merged** (`d21a7a0e`, head `29774808`; the model-comparison row is its last commit). The implementer and reviewer sessions are archived. The teapot unit is parked on tesslane's sphere-arm row.
- 2026-12-03 06:25Z — **`the-umbrellas-join-stop-check-never-runs-and-main-has-drifted-from-it` (P1, E) specced.**
  - **Tier: orchestrator's read.** The reason: it mounts two existing tests where they compile and re-derives a hand list from what the probes pin; correctness and style are not meaningfully at risk.
  - It is outside the model comparison (rule 1). Branch `splice/umbrella-check-runs`.
- 2026-12-03 06:30Z — **The umbrella-check unit dispatched**, lane `session_01VyvYnKKwxzpqUCeTHtdU7w`.
- 2026-12-02 — **From SCALAR:** SCALAR's P0 (`work/scalar/a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`, PR 7746) is being re-ported onto the rebuilt composite walk (`curve_face/composite/walk.rs`, `curve_face::cross::place`, `NurbsLane::admit_crossing`). Rule: DL5.2's paragraph from PR 7641 (nothing is decided from an admitted proposal beyond what its check bounded; the door returns the value with that bound). What it will touch in your files: `admit_crossing` and the walk return the crossing with its reach along the edge; `cross::place`'s at-end and roots-apart readings take a reach every door states. The lane is told not to restructure the walk or the table, to charge no rounding at `f64` (`[simple.conditioned]`), and to stop and report where the walk's design and that rule pull apart. Your rows `a_leafs_stored_crossing_sits_bands_along_the_edge_from_its_witnesss` and `on_a_thin_torus_the_crossing_sits_bands_along_the_edge_from_the_residuals_root` pin the defect and will turn over. If a change is in flight in those files, say so on SCALAR's log.
- 2026-12-03 07:55Z — **PR 8081 (umbrella check) accepted** on the orchestrator's read (head `294e8d39`, CI run 47048321257).
  - **The tests:** `walls::the_umbrella_waits_on_every_join_stop` and `each_join_wall_has_one_entry_and_a_stop` now run in the tour suite and PASS in CI. Demos is red only on main's impeller digest.
  - **The stops:** bottle walls 3 and 4 re-pointed at `sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`; teapot 2/3 and lily 8 checked unchanged. `JoinStop.rows` stays flat, documented as the union over ε.
  - **The row:** closed in the PR.
- 2026-12-03 08:00Z — **PR 8081 merged** (`84d6eb7a`); the lane is archived.
- 2026-12-03 08:00Z — **SPLICE handed back (`ready`).** This sitting merged PRs 7908, 7920, 7923, 8039, 8068 and 8081; Ev approved `[ev]` PRs 7887 and 7898. Nothing at P0 or P1 is dispatchable:
  - lily wall 8 at 1e-12 is parked on SHELL's thin-torus conditioning row, re-banded to P0;
  - the teapot spout is parked on tesslane's sphere trim arm;
  - `curved-demo-joins-build` and `an-unread-rider-…` are parked;
  - `a-creased-spline-…` is parked on the crease retirement.
  
  The top dispatchable band is P2, with 21 rows. A successor starts from the board. The orchestrator branch `splice/orchestrator-1129` lands through a tracker PR. The check-in scheduled task is deleted.
- 2026-12-03 — (EMBEDCORNER, `embedcorner/past-corner`, PR 8075) `arc_distance_floor` now walks `ArcPieces` after an ellipse's cover too (every cover `geom_brep::extent::cover_is_exact` calls a bound). `the-touch-floor-reads-a-curved-arc-apart-from-the-pieced-arc`'s premise is updated in place, id kept.

- 2026-12-03 — (GREEN U24, PR 8109) Crossing note: your PR 7920 (`12307984c5`, `splice/one-end-rule`) grew topo's `chord_join::torus_ring_rows` K record about 19%, through one `curve_face_end_run_at` decision per end-side read (`carrier_distance::run_within`'s first question). Every other predicate is unchanged and the windings still read the oracle's. Bisected in CI and re-pinned; the row is `work/green/main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-new-pin`. 7920 did not edit those slow rows, so its gate did not run them.

**2026-12-03, a note from SCALAR (PR 7746, the P0 crossing fix, merged).** It changed code this program owns. `joined_on_face`'s Vertex branch has its guard back: a joined end whose searched root is within its reach of the trim refuses `Unsettled::Reach` from either side, where it read a pierce at the stored candidate. `curve_face::own_place` reads for every candidate within the reach or returns a window with `Unsettled::Reach`. Three joined-end rows in `boolean::reduce::end_rule_rows` now state the refusal. Every searched crossing on a trim edge or vertex refuses at any angle until the check is narrowed: that design is `[ev]` PR 8145, and under it a pierce whose root is inside the trim and whose near-face run passes within the band of a trim edge is a row for this program. New rows here: `a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus` (P2); `a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach` is now P0.

**2026-12-03, a note from SCALAR.** `a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach` moved to SCALAR's slate as a unit (P0, its parent is SCALAR's) and is dispatched: `half_angle`'s and `line_patch`'s stored checks will admit only what their search bracketed, and their readers get that bracket.
**2026-12-05, a note from TESSLANE (PR 8033, the projected-spline trims).** The sphere and torus rows the teapot's joined pot stopped on at the mesh are closed: `tesslane/cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm` and `tesslane/a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`. `the-teapots-spout-union-builds-and-the-montage-draws-it-apart` was parked on the first and nothing else, so that PR opens it (lint refuses a parked row whose every trigger has fired). Walls 2 and 3 mesh at ε 1e-6 and 1e-9; their 1e-12 stops in the join stand.

- 2026-12-05 (GREEN orchestrator): filed P0 `review-curved-refuses-the-germ-plane-invariant-since-7920`. Since PR 7920, `review_curved` stops six legs at default ε (twelve at 1e-6) on `sectors::germ_locus`'s germ-plane `ClassificationInvariant`. Bisected on main; GREEN pins exactly those legs (`green/sweep-pins`).

- 2026-12-06 — **Crossing note (HELDRECORDS, `heldrecords/split-on`, PR 7481).** `crates/geom-brep/src/curve_face/pose.rs` changes on your ground. `Pose::Lies` and `ConeRead::Lies` now carry a `MarginDiag`: the within-band reader's margin, through `within` (now `Option<MarginDiag>`), `on_surface` and `unless_lies`. `Constant` (`curve_pair::pose::TwoEnds`) carries `Lies(margin)`, the worse of its two ends. `harmonic_constant_as`, `plane_conic_offset_as` and `circle_torus_shape_as` fold in the Zeros their claim rests on: the coaxial or parallel reading, a cone's reach, the tilt and offset. `CircleTorus::Meridian` carries its deviation's margin. No pose class or decision changes; a pattern on `Pose::Lies` now reads `Pose::Lies(_)`. The split's `SplitOn` row of a curved edge and the Boolean's `ArcOnFace` row cite this margin (HELDRECORDS orchestrator's ruling, 2026-12-06).
- 2026-12-06 — **SPLICE picked up (`active`)** by a new sitting. Fable usage is exhausted until 06:00 Pacific, and Ev said in chat to run everything on Opus 5.5 meanwhile, dual reviews and designers included. So every review this sitting runs on Opus 5.5 by Ev's word. Under `docs/SECOND-REVIEWER-PROTOCOL.md` rule 12, a dual unit reviewed during the outage takes no draw and records no row.
- 2026-12-06 — **Slate at pickup.** The dispatchable P0 and P1 rows, and what happens to each:
  - **`a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach` (P0)** is carried by SCALAR's open PR 8161 (`scalar/the-conic-and-line-chart-doors-state-what-their-check-admits`), which edits the row. That PR is reviewed and fixed; SCALAR is `active`. Not dispatched here.
  - **`review-curved-refuses-the-germ-plane-invariant-since-7920` (P0, M)** is unit A, `splice/germ-plane-since-7920`. **Tier: single FULL review on Opus 5.5.** The reason: it is a trace into the sector reading and the reduction's split, where a fix can hide a wrong reading, so the review carries claims as well as style.
  - **`the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding` (P0, M) is claimed from SHELL** by `git mv`, id and body unchanged. SHELL is `ready` with nobody on it. The row is the trigger for this program's parked P0 `lily-wall-8-at-1e-12-…`, and it is the conditioning underneath both ring-composite P1 rows (`the-ring-composites-reach-is-metered-through-the-forms-divisor`, `the-ring-composites-sign-change-stands-zero-bands-from-the-metred-residuals-on-a-thin-torus`). Its fix shape is already worked out (the row's 2026-11-29 section: the composite posed about the span's own core point).
  - **Unit B** takes all three: `splice/torus-composite-about-the-core`. The P0 re-pose comes first, then the two ring rows are re-measured on it and fixed where they stand. **Tier: dual, both reviewers on Opus 5.5.** The reason: a geom-core composite under every torus carrier, with certified-bound arithmetic, where a reach that comes out too short is a silent wrong answer.
  - **`the-teapots-spout-union-…` and `the-teapots-handle-union-…` (P1, M each)** are one unit, C, `splice/teapot-joined-pot`: draw the joined pot in the montage, the exports and the gallery where it builds and meshes. **Tier: single STYLE review on Opus 5.5.** The reason: demo plumbing that can be believed by reading it; whether the body meshes is measured.
- 2026-12-06 — **Load.** The track is over budget (36/30 before the claim). Splitting it would be a sitting's work, and latency comes first, so the split is left until the P0/P1 units are in flight.
- 2026-12-06 05:55Z — **Three units dispatched**, each as its own cloud session with an Opus 5.5 implementer:
  - A (germ plane) — `session_01BJC3B4wdifcW75dfHDeEG7`, `splice/germ-plane-since-7920`;
  - B (torus composite and the ring rows) — `session_01BJC3B1BrdG96vYbr5VqoUm`, `splice/torus-composite-about-the-core`;
  - C (teapot joined pot) — `session_01BJC3B2Fg5t7rWFH9mZgWWD`, `splice/teapot-joined-pot`.
- 2026-12-06 06:10Z — **Unit A stopped at a design fork, as its brief asked** (no commits). Traced cause: since PR 7920 the end rule (PR 7887) joins the circle's second crossing with the boss's long edge, at x = 2rθ, to the vertex wherever rθ²/2 < ε, so the reduction no longer splits there. The vertex-pair pass reads first-order side codes against the curved sector face's tangent plane with no curvature charge (`BoolSector::datum`, `NO_CURVATURE`), so it plans a germ that the reduction's records cannot close. The criterion rθ²/2 < ε reproduces exactly the pinned legs. This joins TANG's `vertex-vertex-side-codes-take-no-curvature-charge-on-curved-sector-faces` and SPLITDOOR's crescent class. Lane A holds.
- 2026-12-06 06:15Z — **The fork goes to two designers, both Opus 5.5.** Following row 8205's precedent for a Fable outage (Ev, in chat: everything on Opus), no urandom bytes are used and A/B maps two Opus 5.5 designers. They have the same problem statement (what to decide and at which layer, plus the trace as a hypothesis) and no candidate solutions.
- 2026-12-06 06:45Z — **Unit A's fork: the two designers (both Opus 5.5) agree in their first reports. No reconciliation round was needed.**
  - **The answer.** One reading owns which side of the partner face an edge-backed bound departs to past a shared vertex: the curve × face crossing reading that owns the end rule (`geom_brep::curve_face`, beside `carrier_distance::run_on`).
  - **The readers.** `pair_codes`, crescent / `within`, vtxfac's pierce sides, the cone-apex lane, `link::Cone`'s own re-reading and recl's flank membership all take it from there. The jet stays only for bounds with no curve behind them.
  - **What both measured.** Patching readers one at a time only moves the contradiction: the face charge leads to the cone's `Contradicted`, then to recl's membership invariant.
  - **What both rejected.** Loosening `germ_locus`, and narrowing the end rule.
  - **Not an `[ev]` fork.** It applies the ratified `[one-way.readings]` and the ratified end rule (PR 7887) and changes neither. One designer proposed a C5 sentence and the other found none needed, so none is added. This is a faithful elaboration, so it self-merges with its writeup, and Ev reviews it retroactively. No design-fork log row (none goes to Ev).
  - **Tier raised to dual** (two Opus 5.5 reviewers; outage rule 12, so no draw and no row): it changes a reading under every boolean vertex pair. Lane A is told to build it.
- 2026-12-06 06:45Z — **The designers corrected the brief**: rθ²/2 < ε is necessary, not sufficient. Unpinned legs that meet it refuse earlier, on in-band contact margins.
- 2026-12-06 06:58Z — **Unit A WIP (`5da327dddb`) stopped on a divider.** On the pose's z = −0.3 pair, the cylinder's ±x dividers read their side by the jet and misread the same crescent. An experiment read them along the face's section and fixed it: ∩ empty, ∖ sound at volume, ∪ refuses typed `LineWedges{Overlap}`, and the germ-plane invariant is gone.
  - **Orchestrator's call: option (a).** A divider on a curved face has its plane section behind it, so it reads that curve through the same departure, from the sanctioned section door.
  - Where no departure can be read (a torus or spline divider; a cone or spline carrier), the pierce lane's charged reading stands only where it clears the band. Otherwise a typed refusal; never the uncharged jet.
  - It is the ruled principle applied, not a new fork.
  - If the typed refusals cost rows that built correctly, the lane stops and the list goes to Ev.
- 2026-12-06 08:35Z — **Unit A (`eb2c79f63f`) stopped on the cost rule.**
  - **What works.** The departure is wired into `pair_codes`, recl's flanks and membership, vtxfac and `Cone::reads_given`, and `Contradicted` is removed. The pose's ∩ and ∖ are right, and all six GERM_PLANE legs pass at default ε.
  - **The cost.** 47 sweep fast-set rows newly refuse, and 12 mirror-pose legs (c = +0.05, θ = −1e-4) refuse the odd-surviving-records invariant. The 47 break down as:
    - 25 `Escalated BisectorSide`;
    - 13 `Coincidence(SectorSide)` at margins of about 2ε;
    - 2 `pierce transition on a coplanar sector`;
    - 7 others.
  - **Orchestrator's call: one diagnosis round before Ev.**
    - The 13 sit where the departure's side is constant over the stretch, so they point at the sample point rather than the principle.
    - The 25 look like dividers along a contact ruling reading On through their section instead of descending as a tie.
    - The lane traces one representative per class to a verdict: implementation defect, genuine in-band fact the jet guessed, or unclear. It fixes the small defects and re-runs.
    - Only the "jet guessed" list goes to Ev.
- 2026-12-06 09:20Z — **Unit A's diagnosis round (`f25b90a9f2`) took the regressions from 47 to 4.** Each traced class was a defect of the implementation, not of the principle:
  - `cross`'s tangency window at the end is the end's meeting;
  - a departure keeps the bound's first-order tie for the readers of tangency itself;
  - the vtxfac wiring.
  - **The mirror pose** (c = +r, θ < 0: 12 legs at default ε, 24 at 1e-6) is the coplanar reading still on the jet: `within`, `first_order_overlap`, `crescent`, `rays_within`. Edge readers on the departure beside coplanar readers on the jet are two readings of one fact.
  - **Orchestrator's call: the unit finishes the one reading.**
    - It builds the curve-pair end-rule certificate that `a-root-joined-to-an-end-past-the-escalation-refuses-in-the-curve-pair-reader` asks for (that row joins the unit), and wires the coplanar readers through it.
    - A wholesale `cross` refusal reads as no departure: the charged reading clears the band, or the boolean refuses typed.
    - The Interval row is re-pinned to the earlier typed refusal.
    - The tilted sphere is traced as a possible sampling defect.
    - The mitred-rim row's pinned absence is re-expressed as what it protects.
  - Nothing goes to Ev: no remaining entry is a body the jet guessed right.
- 2026-12-06 09:45Z — **Unit B reported: PR 8520** (head `38314b59`, CI 47630646236, `gate ok` green; kernel at default, 1e-6 and 1e-12 green; lint, demos and mesh green).
  - **The re-pose.** The torus form is posed about a per-span core point k, choosing per span between core and centre by smaller terms.
  - **Limb 2 at 1e-12.** The enclosure bounds on the gate rows fall by 1 to 5 orders. The within-band torus closed forms retire.
  - **The ring walk's reach** falls from up to 1.2M bands to about the band over the sine, and the sign change from 12 bands to under 0.01.
  - **Lily wall 8 at 1e-12** passes limb 2 and stops at SECTARMS's P0 `a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`, re-pinned. The PR closes four SPLICE rows.
  - **Flagged for review:** the anchor reads `Real::chosen_point`, whose standing is BOXFINISH's open `[ev]` PR 7835.
- 2026-12-06 09:45Z — **PR 8520's dual review dispatched**, concurrently on frozen `38314b59` with identical FULL briefs (8 claims plus the style lane).
  - R1 is `session_01BJC3B34Y9MhuxZftHsqH3s` and R2 is `session_01BJC3B3gUs7kG2ANvtEQnAJ`, both Opus 5.5.
  - Outage rule 12 applies: no draw and no row.
- 2026-12-06 10:05Z — **PR 8520 R1** (`session_01BJC3B34Y9MhuxZftHsqH3s`, Opus 5.5, frozen `38314b59`): **NOT-MERGEABLE-AS-IS**, MAJOR 1 / MINOR 2.
  - **M1, DEMONSTRATED.** Retiring the within-band torus closed forms makes ε 1e-12 refuse, where main answers `Within`, on equators of a 450 m ring at every r/R, on a fat ring's top circle and meridian, and at 3 and 20 km. The retirement gate's rows used only the top circle and one meridian (Q3).
  - **Held:** the identity, the soundness of the choice, and the divisor as an upper bound (200k random boxes). No short reach was constructed.
  - **MINOR:** `chosen_point` is not needed (k can be posed from q's own value, and the choice is a comparison: DL5.1); the PR overstates its u·R conditioning on quarter-arc spans.
  - **Style:** the anchor rule is written twice and already drifted (middle index d/2 against (d+1)/2), among others.
  - Awaiting R2.
- 2026-12-06 10:15Z — **Unit A (`78837aad2c`).** The curve-pair end-rule certificate is built and kept (`carrier_distance::run_on_curve`, `curve_pair::joined_to_ends`), and the pinned row turns around.
  - **The coplanar wiring.** Curve × curve sides and a germ ray borrowing a bound's curve broke `review_curved` broadly, and were backed out.
  - **Orchestrator's call: option (i), already in a designer's first report.**
    - A bound's side within the shared plane is the departure from the face across that bound.
    - A germ ray's curve is its two faces' section, from the sanctioned door, as for dividers.
    - If that only moves the contradiction again, the question goes to Ev with the trace.
- 2026-12-06 10:30Z — **PR 8520 R2** (`session_01BJC3B3gUs7kG2ANvtEQnAJ`, Opus 5.5, frozen `38314b59`): **APPROVE-WITH-FIXES**, MAJOR 4 / MINOR 6.
  - **M1, DEMONSTRATED.** The same closed-form loss R1 found: 20 circles at 1e-12, all honest refusals (bound under width). R2 treats it as disclosure; R1 as blocking.
  - **M2.** `chosen_point` callers while `[ev]` PR 7835 is open; not needed.
  - **M3, DEMONSTRATED.** The rows' per-span choice is unpinned: the "always core" mutant survives 348 of 352.
  - **M4, DEMONSTRATED.** The sweep omitted `curved.rs`'s third copy of the centre form, plus the `ssi/residual.rs` and `implicit.rs` sites.
  - **The pre-existing reds.** The L-plate red is confirmed on main, but with a different cause from the evidence the lane filed.
  - **Probe.** Reach against the true ON stretch: worst 1.0001 at Interval, so never short.
- 2026-12-06 10:35Z — **PR 8520 adjudication** (unblinded; both reviewers are Opus 5.5). Everything is taken, in one fix pass by the implementer.
  - **M1: KEEP the torus closed forms.** Ordinary coaxial circles inside the session box would lose an answer main gives, so the retirement is not met. The gate gains equators, a fat ring and far placements. A P2 row is filed for long-span conditioning as the retirement's new gate. The body's u·R claim is corrected.
  - **M2: one home** for the anchor and the choice, k from the net's f64 data, no `chosen_point`. This also closes both reviewers' S1 duplication and the drifted middle index.
  - **M3:** a row that kills the "always core" mutant.
  - **R2's reach probe becomes an Interval row.**
  - **M4:** each listed site gets a disposition.
  - **Minors:** all taken, including correcting the L-plate evidence on BAND's row.
  - The fix pass is the orchestrator's read; no third round unless something structural moves.
  - R2's scratch branch `splice/review-8520-nAJ-1` cannot be deleted through the proxy (refused, as R2 found). It points at main's `5a89f1a` and is harmless.
- 2026-12-06 11:20Z — **Unit A (`aad71b914a`) stopped as ruled: option (i) moved the contradiction.**
  - **What is in:**
    - every edge reader, the dividers, the curve-pair certificate, the across-face reading and `germ_section`;
    - the leftovers: mate7a and germarms2 pass; the mitred rim's absence assertion is deleted;
    - `review_4831`'s bore-in-disc turns around.
  - **What it measures:**
    - the fast set has 1 failure: tilted_sphere, genuinely in band (the whole arc stays within 0 to 9.61e-9 of the sphere); filed for Ev;
    - `review_curved` passes at default ε.
  - **What broke:** with `germ_section`, four `a_closed_conic_in_the_partners_face` crescent-tip rows refuse; without it, the mirror's 12 legs do. Traced: at a crescent's tip the germ's section IS the wall sector's bound edge, so its departure reads On and the germ lies within the sector along the bound, where germ pairing expects the jet's off-bound answer.
  - **The question for design:** a germ whose curve coincides with a sector's bound edge: is it on the edge or within the sector, and what do the germ readers do with it?
- 2026-12-06 11:25Z — **Second fork to two designers** (both Opus 5.5, as before; same problem statement, no candidates), with the tilted-sphere refusal as a second question. Lane A holds and does housekeeping only.
- 2026-12-06 12:35Z — **PR 8520 fix pass accepted** on the orchestrator's read (head `4e74d347`, CI 47647009462: `gate ok` green; probe 47643732307 at 1e-12, 460/461, its one move re-pinned tighter).
  - **The closed forms are kept**, gated by an exact census per placement and scalar. P2 `the-torus-composite-on-a-long-span-is-anchored-far-from-its-points` is filed as their new retirement gate.
  - **One home:** `geom_core::spline::compose::TorusPose::of`. The k anchor comes from the f64 net, and no `chosen_point` caller is added.
  - **The choice is pinned:** `each_torus_piece_is_posed_the_narrower_way` goes red under either fixed pose.
  - **R2's probe is now a row:** `a_crossings_reach_holds_every_point_that_reads_on` at f64 and Interval, red under a reach 1% short.
  - **The sweep:** `curved.rs` is re-posed; the other sites are on their owners' rows.
  - **Widened, disclosed:** one Interval thin-torus row now accepts an `Unsettled::Tangency` end window beside `Reach`. It is still a refusal near an end.
- 2026-12-06 12:35Z — **State sync for PR 8520.** It closes:
  - `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding` (claimed from SHELL);
  - `the-ring-composites-reach-is-metered-through-the-forms-divisor`;
  - `the-ring-composites-sign-change-stands-zero-bands-from-the-metred-residuals-on-a-thin-torus`;
  - `lily-wall-8-at-1e-12-spends-the-stem-sections-march-on-limb-2-against-the-thin-torus`.

  Lily wall 8 at 1e-12 now stops at SECTARMS's P0 `a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`. There is no experiment row: the dual review ran in the Fable outage (`docs/SECOND-REVIEWER-PROTOCOL.md` rule 12).
- 2026-12-06 12:40Z — **PR 8520 merged** (`ef79a10e`, head `b65bb508`; the state sync is its last commit). The implementer and both reviewer sessions are archived.
- 2026-12-06 13:30Z — **Fork 2 decided: the two designers converged after one reconciliation round.**
  - **First reports.**
    - A: the germ along a bound IS the edge (its On code; the existing fold and `germ_locus` readers place it). The defect is `interior_side`'s across-face substitution, which misreads where the across face is near-tangent (a chord plane 1e-5 rad off the cylinder). A recommended reading the bound's own square wall, or a crease gate.
    - B: germs read no curve. Membership comes from the bound codes by `topo::star`'s ratified cut rule, and `germ_section` is deleted. Measured on prototype `D2B_R`: the crescent rows pass and the mirror is unchanged.
  - **Round 1** (each shown the other's report): A moved to B's point 1; B adopted A's wall reading for the readers that keep `interior_side`.
  - **Both agree:**
    - `a_boss_over_a_hole_by_pose` is a separate fork, the same-sense coplanar crescent;
    - the tilted-sphere typed refusal is right under the ratified C5 end rule (a run in the gray zone is decided neither way).
  - **No ratified text changes, so no `[ev]` PR.** Lane A is told to build it. The tilted-sphere refusal and the same-sense fork are reported to Ev in the PR body and in chat.
- 2026-12-06 14:03Z — **Check-in.**
  - **Lane A** is building fork 2 (`pair_search`'s cut rule). Its tip is unchanged at `7309964a8a`.
  - **Lane C**: on PR 8540 the `[render]` run's scene-inputs job was cancelled. Lane C is timing the teapot document's evaluation locally.
  - **SHELL** appended the meet evidence from PR 8531 to P2 `the-torus-composite-on-a-long-span-is-anchored-far-from-its-points`. Noted for whoever takes that row.
  - **PR 8161** is still open.
- 2026-12-06 15:55Z — Lane C reported main's `demos/tour` broken by E0382 (`ProfileVertexRef` lost Copy). Main already carries the same one-line fix (`d74a746f47`), so nothing is needed from SPLICE beyond lane C merging main.
- 2026-12-06 16:25Z — **Lane A: PR 8579 is open; the build of fork 2 (`d73acb6c38`) is held for a design call.**
  - **Passing:** the fast set (10624/10624), `review_curved` at both ε, the crescent rows and the mirror.
  - **`first_order_overlap`:** back on main's reading, with the same-sense crescent filed as P1 design.
  - **Tilted sphere:** re-pinned.
  - **The one red: `review_curved_plate`** (green on main). At θ=±1e-4 all six ops refuse with `odd number of surviving crossing records`.
    - The cause: the pair whose bounds are both On (the hole's vertical edge collinear with the boss's) is skipped by the cut rule but still folded in by recl (`EdgeGerm::Folded`), which leaves three survivors.
    - Bisected: with `rays_within` restored, the plate behaves as on main.
  - **Sent back to both fork-2 designers (Opus) as round 2:** the cut rule's On case against recl's fold.
- 2026-12-06 17:40Z — **Fork 2, round 2 (the plate pose): the two designers converged independently.**
  - **The fault.** The cut rule stands; its `cut_above` shortcut is what fails. Where a sector has exactly one On bound, the ray is that bound's own direction along m = n_a × n_b. At the plate (θ=+1e-4, the tangent planes 1e-4 rad apart), the departure of A3's other bound reads opposite to its first order, so (A3, B0) was recorded although the two sectors share no ray. recl's fold correctly moved it onto (A3, B2), giving the third survivor. recl needs no change.
  - **The rule:** a sector with one On bound names ±m by that bound's sign; record the pair iff both sectors name the same ray.
  - **Measured by both designers:**
    - the plate at ±θ, all six ops: no odd-records refusal;
    - the −θ unions, which main refused with `UnpairedLooseEnds`, now build at volume with the filed straddle;
    - the crescent rows, the mirror pose and `review_curved` at both ε are unchanged.
  - Designer B's diff (`cut_ray`, a SITES line, the widened plate filter) was sent to lane A. No ratified text changes.

## 2026-12-06 · the endpoint census moved in PR 8520; re-pinned by PR 8539 (EMBEDCHART)

PR 8520 (`splice/torus-composite-about-the-core`) moved
`certified_endpoint_census` without moving its roster, which left main red
in the slow set. EMBEDCHART's PR 8539 (`embedchart/endpoint-census-repin`)
re-pinned the two lines. **Please check these dispositions:**

- `crates/geom-core/src/spline/compose.rs` 1 → (3, 0): `mid`'s two
  reads are the `f64` middles `TorusPose::of` is read from, a selection of
  the expansion and its anchor (the same polynomial in every pose), which
  decides nothing. The third read (`w.lo() > 0.0`) stays pinned red on
  INSIDE's `the-endpoint-census-has-no-line-for-spline-compose`.
- `crates/geom-brep/src/within_band.rs`, new to the population at (2, 2):
  `measured_miss`'s pose anchors, `mid_param` of a sample's lifted
  coordinates, also a selection. The function's ask is the chart crossing,
  not these values, so they count as asking only through the census's
  blind spot 2.
- 2026-12-06 — Seam note from SHELL: SHELL also dispatched `the-torus-composite-bounds-…` this morning, before SPLICE's claim reached main, and built a second fix, PR 8531 (`shell/torus-core-composite`), a meet of the centre and tube readings with no anchor. It is closed unmerged now that PR 8520 has landed. Its measurements are on `the-torus-composite-on-a-long-span-is-anchored-far-from-its-points`, which the meet appears to answer, since it is not posed per span. The branch is kept for SPLICE to take or leave. (SHELL orchestrator)
- 2026-12-06 18:10Z — **Check-in.**
  - **PR 8161 (SCALAR) merged.** It closed the P0 `a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach`.
  - **Lane A** pushed `0c77002f34` (`cut_ray`) and is running the full re-run.
  - **Lane C:** render run 47669448276 succeeded. The lane pushed `f08d63e88e`, filing the plugged spout bore it saw in the re-baselined frame. Its report is pending.
  - This branch now has main merged in.
- 2026-12-06 18:30Z — **Lane C's report on PR 8540, head `f08d63e88e`.**
  - **CI:** gate green on `4bde1fe45d` and render green on run 47669448276. Lint is red on the head only because main's PYDOOR parked row is red; I confirmed `work.py lint` fails on main for that row.
  - **Built:** `Union[cup, handle, spout]` builds at 1e-9 and 1e-6. At 1e-12 it refuses at wall 3, and the old four bodies are drawn. The spout-first spelling refuses with a keys-only mint, so a new P0 row `a-union-folding-the-handle-onto-the-spouted-teapot-refuses-a-keys-only-mint` is filed as an umbrella blocker.
  - **Render cost:** the scene-inputs job takes about 70 → 160 min, so lane C set its timeout 75 → 200. I accepted the timeout and raised `a-unions-fold-re-runs-…` to P1, since the cost is paid on every render run.
  - **Also filed:** P2 `the-joined-teapots-spout-bore-is-plugged-by-the-belly-wall`.
  - **Review:** a single STYLE review on Opus (`session_01BJC3B4oJv2KfjTPqiJd8dk`, 8 claims) was dispatched on the frozen head.
- 2026-12-06 18:40Z — **PR 8540: STYLE review returned APPROVE-WITH-FIXES** (`session_01BJC3B4oJv2KfjTPqiJd8dk`).
  - **Spot check:** the merge head `e03a508c7a` adds only main's content.
  - **Findings:** MINOR-1 to MINOR-5 (stale or false prose: the tier-3 claim, the render "160", tess-lint's "does not move", the shipped-body banners, genus 1); NIT-1 to NIT-3; S1 to S6.
  - **Adjudication.**
    - Taken: all the MINORs and NITs.
    - Taken: the claim-3 `why` correction (the handle's share of the coincidence count).
    - Taken: S4, pinning the coincidence count.
    - Taken: S1, one home for "the spout joins except at 1e-12".
    - Taken: S3, use `seamed` if cheap, otherwise file a P3.
    - Declined: S2, drawing (handle∪vessel) at 1e-12 instead of four bodies; one line is noted on the umbrella row.
    - Declined: S6, the timeout guard; the comment names the row.
  - The fix pass was sent to lane C.
- 2026-12-06 19:38Z — **Lane A: PR 8579 frozen at `5ee297e75e`, CI green** (gate, kernel, lint, closure).
  - **Round 2 applied:** `cut_ray`, the SITES line and decision word, and the widened `review_curved_plate` filter.
  - **Hosted probes:**
    - `review_curved` and `review_curved_plate` pass at both ε;
    - the fast set passes 10655/10655;
    - `curve_pair::` and the closed-conic set pass 259/262, the 3 reds all main's (EMBEDCORNER, and two CPAIR seeds, one added as evidence to CPAIR's row).
  - **`crossing_rods_build_past_the_ellipse_edge_copy`** moved to the slow set, the gate's own remedy (main's cost sits at the 0.25 s bar). Accepted.
  - **The dual review (two Opus, no draw; outage rule 12)** was dispatched on the frozen head: R1 `session_01BJC3B3BjEc4YTLKpxj9Ttq`, R2 `session_01BJC3B2juxvdgjJzciASA78`, 8 claims to falsify.
- 2026-12-06 20:50Z — **PR 8540 fix pass read and accepted** (`71730920a6`, CI green).
  - **The spout-joins rule:** `spout_joins` is its one home.
  - **The drawn body:** the joined pot is drawn through `SceneBody::seamed` with the union's records (tier 3′ passes at 1e-9 in 237 s).
  - **Assertions:** genus 1 is asserted in `wall_probes`. The gallery pins the unproven-coincidence count: 40 at 1e-6 and 1e-9 (32 spout loft seams × belly sphere, 8 handle section circle × revolve-seam meridian, each read twice) and 0 at 1e-12.
  - **Prose:** re-cut to what holds. The render timeout comment now cites runs 47614673529 / 47669448276 / 47645373908.
  - Lane C was asked for the state sync (merge main, lint, rows) as the last commit before the merge.
- 2026-12-06 21:17Z — **PR 8579's 19:38 reviewers never started (orchestrator's error).** I gave `source_revision` a short SHA, and both sessions failed at init with `ref_not_found`. That lost 1h40m. Both were archived and re-dispatched on the branch name, with the prompt checking out the full frozen SHA: R1 `session_01BJC3B2et6k44wnP55EFDNj`, R2 `session_01BJC3B5KFEQjugFqmPubFBu`. The lesson: a session's `source_revision` takes a branch name or a full SHA, never a short one.
- 2026-12-06 21:17Z — **PR 8540:** lane C pushed the state sync (`bcc0e46f11`, main merged in). Its gate is pending.
- 2026-12-06 21:20Z — **PR 8540 merged** (`502cd02874`, head `bcc0e46f11`).
  - Gate green (run 47699832518); `work.py lint` clean.
  - Both teapot P1 rows are closed.
  - Open from it:
    - P0 `a-union-folding-the-handle-onto-the-spouted-teapot-refuses-a-keys-only-mint`, which blocks the umbrella;
    - P1 `a-unions-fold-re-runs-the-pair-booleans-its-contact-judgement-already-ran`;
    - P2 `the-joined-teapots-spout-bore-is-plugged-by-the-belly-wall`.
  - Lane C is archived.
- 2026-12-06 21:18Z — **Dispatched lane D** (`session_01BJC3B4DYecQ6zc9PiV4GG8`, Opus) on the new P0 `a-union-folding-the-handle-onto-the-spouted-teapot-refuses-a-keys-only-mint`.
  - Branch `splice/keys-only-mint-on-the-spouted-fold`.
  - Its plan: localise the door first and report if it needs a design choice; then the band-taking door, an order-independence fixture, the teapot re-spelled and wall 4 retired.
  - Its tier is a single FULL review.
  - The P1 fold-cost row is held until D localises, because both touch the union fold.
- 2026-12-06 21:30Z — **PR 8579 R2 returned APPROVE-WITH-FIXES.**
  - **MAJOR:** `wall_side`'s Zero bend names a side. The circle wall over a rim on a cylinder or a great circle on a sphere reads Below on both sides (probe), and the rim's-plane wall the fork-2 decision named is absent from `wall()`. No wrong body was shown end to end.
  - **MAJOR (unsure):** `Unsettled::Contradicted` is retired globally in `reads_given`, including for the non-departure given sides (`sheet_side`, `Sheet::Held`).
  - **MINOR:** the debug asserts still check germs by `rays_within`; stale premise prose; the (On, On) arm falls to `cut_above` silently; the flip can occur without On.
  - **NIT:** the PR body's coarse-band list is incomplete.
  - **Style:** copies in `vtxfac` and `pair_search`'s control flow; no direct rows for `wall_side` / `departure_from_curve`.
  - Waiting for R1.
- 2026-12-06 22:17Z — **Lane D localised the keys-only refusal.**
  - **The site:** `chord_join::ChordJoin::rehome_rings`, where the `RingSide::In` arm calls the keys-only `Body::ring_move` after the first mef divides the belly's sphere face, which already carries rows minted by the spout's section. It is not the row's candidate, `fate::rehome`.
  - **The fix:** thread `tol` in and use `ring_move_minting`.
  - **Siblings** (`place_pending`, `promote_ring`, `fate::rehome`) get the same door only where a fixture reaches them; the rest go in one P2 row.
- 2026-12-06 22:45Z — **PR 8579's dual review is in. R1 and R2 are both APPROVE-WITH-FIXES.**
  - **The MAJOR, found by both independently and confirmed by a probe:** the circle wall is not what fork 2 decided. Every circle gets the cylinder over it, so:
    - a rim on a cylinder reads in band and falls back to the uncharged first order;
    - an equator on a sphere gives a Zero bend, defaulted to a side, so a meridian up and one down both read Below. That is a wrong side in `runs_into` / recl's fate edges, and a regression against main. No wrong body was shown end to end.
  - **Adjudication: all taken.**
    - Build the decided walls: the rim's own plane where the circle's axis is not along the face normal, and the cylinder only for a circle in a plane face. A Zero bend gives no side.
    - Add direct rows per wall kind.
    - A bound with no wall takes the charged reading or a typed refusal (measure, and report if rows move).
    - Keep the `Contradicted` abort for non-departure given sides.
    - `cut_ray`: (On, On) refuses typed, and the Zero guard goes through the dimensionless door, refusing where the On bound is off m.
    - The debug asserts move to the codes-based check.
    - `departure_from_curve`'s joined run: skip it, or correct its doc.
    - The style items, the rod row's guard if cheap, and the PR body.
  - The fix pass was sent to lane A. A delta review (one Opus reviewer) follows on the fix diff. R1 and R2 are archived.
- 2026-12-07 01:21Z — **PR 8579 fix pass reported** at frozen head `d98fa9d460`, which includes a merge of main for PR 7481's `Lies(_)`.
  - **CI:** green, including the slow set with `review_curved` and `review_curved_plate`.
  - **Probes on 166a5c4430:** 17/17 at 1e-6; 277/279 at the default ε, the 2 reds main's; the fast set 10664/10664.
  - **All nine items answered:**
    - `wall` decides its kind by the levered tilt; walls have rows (5 + 4);
    - `Contradicted` is restored, with a departed-only variant;
    - `cut_ray` refuses (On, On) and gates the charge;
    - the debug asserts are removed;
    - `departure_from_curve`'s doc is corrected;
    - the style items are done;
    - the rim guard is not restored, and the PR body says so.
  - **Deviations, forced by rows:**
    - `cut_ray` reads the unnormalized line, and decides the band before the charge;
    - a first-order tie reads Zero with no descent.
  - **Delta review (one Opus)** dispatched: `session_01BJC3B5QVWGSmMa15TGMzqV`.
- 2026-12-07 01:35Z — **PR 8579's delta review returned APPROVE-WITH-FIXES** (`session_01BJC3B5QVWGSmMa15TGMzqV`).
  - **What holds:** the nine items; the mutants (force the cylinder, flip the sense, drop the charge refusal) go red; "a tie reads Zero" is sound (every Zero traced); `Contradicted` is restored strictly; `cut_ray` names no wrong ray.
  - **New MAJOR, probe-confirmed:** `departure_from_curve` bounds its stretch by meetings with the bound curve but reads the wall's sign, so a span past the wall's second sheet reads the opposite side, silently. The cases: a ruling's plane re-meets the cylinder; a torus parallel near the crest.
  - **Adjudication:**
    - bound the stretch by the first meeting with the WALL surface;
    - pick the squarer wall;
    - store `cut_ray`'s ray on `PairRecord` and check `germ_dir` against it in every build;
    - add the discriminating rows;
    - the prose and copies;
    - file the `wall_side` vs `parting` double reading as a P3.
  - The second fix pass was sent to lane A. A short delta review follows.
- 2026-12-07 02:05Z — **Lane D reported PR 8653**, frozen at `f2bf8925`, CI green.
  - **The fix:** `ring_move_minting` in `chord_join::rehome_rings`. All three siblings (`place_pending`, `promote_ring`, `fate::rehome`) got band-taking twins, against my reach condition; the review checks reach per site.
  - **The fixture:** `chord_join::sphere_island_rows::a_rowless_ring_re_homed_onto_a_minted_island_is_minted_there`, at the door. Member order is pinned by the teapot.
  - **The teapot:** re-spelled [vessel, spout, handle], wall 4 retired. Walls and the gallery row pass at 1e-6 and 1e-9, with 40 coincidences, unchanged.
  - **Probes:** `review_curved` passes at both ε; the fast set passes 10681.
  - **Filed:** P2 `a-post-unioned-onto-a-tubed-ball-refuses-the-extent-scan-the-other-order-builds`.
  - **The single FULL review (Opus) is dispatched.**
  - **Leftover branches:** `splice/keys-only-mint-probe-{rc-1e6,rc-1e9,fast}` remain on the remote, because deletes are refused (403) through the proxy. For Ev to remove.
- 2026-12-07 03:00Z — **PR 8653 FULL review: APPROVE-WITH-FIXES** (`session_01BJC3B5U4KJY6GTLhVJJZdm`). No BLOCKER and no MAJOR.
  - **Proved:** the band door is the keys-only door wherever nothing is owed.
  - **Probe:** a keys-only-first probe at all five sites fires only in the new fixture.
  - **MINOR:** the four sibling sites are untested, being equivalent where nothing is owed. The fixture checks `is_some` rather than validating.
  - **Adjudication:**
    - keep the siblings, file the P2 for their fixtures, and say so in the PR body;
    - the docs say the moves mint;
    - the fixture validates its pcurves;
    - the nits;
    - the state sync last.
  - The fix pass was sent to lane D. Its slow set is pending in the reviewer's session.
- 2026-12-07 03:08Z — **PR 8579's second fix pass reported**, frozen at `edd8aada89` (main merged in), CI green.
  - **The wall:** `wall` mints the wall as a `geom::Surface`, and `departure_from_curve` = `departure` against it. The stretch ends at the first wall meeting, and the two second-sheet probes are rows.
  - **The squarer wall** is decided by a levered `|axis·n̂| − |radial·n̂|`.
  - **`PairRecord::ray`** is set from `cut_ray`; `germ_dir` refuses in every build where the codes name the other ray.
  - **Rows:** the near-parallel `cut_ray` row and the cone kind rows.
  - **Style:** `charge_tie`, `CREASE_LEVER`, `sectors_coincide`.
  - **Filed:** P3 `a-tangent-curves-side-of-a-sector-bound-is-read-twice`.
  - **Probes:** the fast set 10704/10704; 1e-6 slow 25/25; default-ε slow 286/288, the two reds main's.
  - **The second delta review (Opus)** is dispatched: `session_01BJC3B28EczefAdsQ1aJwyE`.
- 2026-12-07 03:31Z — **PR 8579's second delta review: APPROVE-WITH-FIXES** (`session_01BJC3B28EczefAdsQ1aJwyE`).
  - **Correct:** the stretch fix (extra poses on both wall kinds; the revert reds them), the squarer-wall sign, and `PairRecord::ray`'s agreement with `germ_dir` (inverting it reds 11 fast rows).
  - **MAJOR:** the torus probe row guards nothing. Under the squarer rule its parallel takes the cylinder, so it stays green under the revert. The reviewer supplied a red pose: a parallel off the outer equator, which takes the plane wall.
  - **MINOR:**
    - `wall`'s doc on sphere circles;
    - `insert.rs:399` carries the ray across a tangent bound on an unproven normal premise.
  - **NITs** were taken.
  - **The final small pass** was sent to lane A. I read the diff, then merge; no further review.
- 2026-12-07 03:52Z — The PR 8653 reviewer's slow-set follow-up was a PARTIAL debug run (46 of 1608 tests). There were zero probe hits, and the verdict is unchanged. Three failures there are not red on the last nightly (bc14d9ff0d): `germ_tilted_rod::other_spins…`, `offer_rows::every_sphere_offer…`, and `a_closed_conic…::a_hole_sharing_the_rim…`. Lane D will replay them in release on its head and on main before the merge. The reviewer is archived.
- 2026-12-07 03:59Z — **Lane D reported PR 8653 at `d3d9bdcd`, gate ok, but it had reverted the sibling doors** (commit 45034995). It was following my earlier reach-condition ruling, which reached it out of order.
  - **Re-ruled: keep the siblings.**
    - Where nothing is owed, the band door is proven equal to the keys-only door. Where rows are owed, the keys-only door is the P0 bug, so the band door everywhere is strictly safer.
    - Lane D will revert the revert and keep the P2 as the "no fixture reaches" row.
    - Lane D will confirm the 03:00 items, replay the three tests, re-run the fast set and `review_curved`, then do the state sync.
  - **Teapot on the trimmed tree:** walls and the gallery row pass at 1e-6 and 1e-9, with 40 coincidences.
  - **A new `square_search` fuzzer seed** (surface-only) was added to the germ row.
- 2026-12-07 04:30Z — **PR 8579 MERGED** (`34ebbacc2e`), from frozen head `4dc6e7dfa2`, CI green. Lane A is archived.
  - **I read the third pass diff myself:**
    - the torus row is re-posed to the outer equator (its wall asserts Plane; red under the stretch revert, per the lane);
    - `moved_ray` refuses a moved record unless m′·m is decided positive (`bool_moved_ray`);
    - link.rs matches on `taken`;
    - every inline `Coincide::Sectors` goes through `sectors_coincide`;
    - the wall doc gives the 45° rule.
  - **Probes:** fast 10719/10719; `review_curved` and `review_curved_plate` pass at the default ε.
  - **Rows:** the P0 row `review-curved-refuses-the-germ-plane-invariant-since-7920` closed with it.
- 2026-12-07 04:31Z — **Fork 3 dispatched**, for the P1 `the-same-sense-coplanar-crescent-reads-its-overlap-off-the-bound-directions` (design: true).
  - Two Opus designers (outage rule; no draw): A `session_01BJC3B4fimN8RcupqrQ5Ega`, B `session_01BJC3B1sy8QRZmH9WjxHx4a`. Each got the problem statement, with no candidates beyond the row's own text.
  - **The fold-cost P1** is still held until PR 8653 lands: both touch the union fold.
- 2026-12-07 05:26Z — **PR 8653 MERGED** (`059359cd12`), from frozen head `aa5dd0f8a5`, CI green. Lane D is archived.
  - **I read the fix diff:**
    - the siblings are restored as unpinned extensions, with P2 `keys-only-euler-doors-inside-the-boolean-join-no-fixture-reaches`;
    - the docs say each move mints;
    - the fixture uses `Island` and asserts that `validate_pcurves` is empty.
  - **The teapot** was not re-run on the final head; the topo code changed only in comments and the fixture since the last pass.
  - **The three slow reds are red on main too** (release, a567e859), and each is held by an open row elsewhere:
    - `offer_rows::every_sphere_offer…` → GREEN `main-red-every-sphere-offer-reads-pass-on-four-apart-rows`;
    - `germ_tilted_rod::other_spins…` → SECTARMS `main-red-the-tilted-rods-other-spins-row-asks-a-periodic-view-past-its-window`;
    - `a_hole_sharing_the_rim…` → EMBEDCORNER `a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses` (P1, parked; it reads CurveAlike since 8281).

    No new rows.
  - **The SPLICE P0 rows are all closed or parked.**
- 2026-12-07 05:26Z — **Lane E dispatched** for the P1 `a-unions-fold-re-runs-the-pair-booleans-its-contact-judgement-already-ran` (`session_01BJC3B5HtdMgTJBdcRxzjwj`), branch `splice/union-fold-reuses-judged-pairs`. The spelling is the lane's choice: reuse must equal the fold step by construction. The render timeout is lowered with it.
- 2026-12-07 05:31Z — **Lane E stopped before building, with a finding** (archived; nothing pushed). The fold cannot reuse a judgement by construction: a fold step runs `Verdicts::Given` and a judgement runs `Verdicts::Decided`, which are different code (section rows, the GluedPair origin, the census kept side). The only real gain is redefining step 1 as the judgement, which contradicts ratified DM4 ("raised to Ev, not optimized around the rule").
  - **Fork 4 is dispatched** with two Opus designers: A `session_01BJC3B46ffia2c36bfpwy76`, B `session_01BJC3B4cF9tgkiQaQ1MNLC5`. It goes to an `[ev]` PR after reconciliation, because it changes ratified text.
  - **The finding is written into the row.** The row stays open: lint parks only on an item or a PR, so it parks on the `[ev]` PR once that exists.
- 2026-12-07 — (TESSLANE orchestrator) A note from another program: klein wall 3's stop has moved on main and the tour panics on it ("the wall MOVED"), at ε 1e-9 in the render lane's tour step and at ε 1e-12 in `demo-tour`'s `tour_runs_green_at_eps_1e_12`. The wall now answers `Escalated { PierceCurvature }` on `bool_pierce_sector_side_curved` where `wall3_pinned` holds `GermFrameUnsupported`. Seen on `tesslane/rectangle-faces` (PR 8613) after it merged main at `2e4b4e04f8e`; green one merge earlier, at main `a567e859fd9`. PR 8579, PR 8628 and PR 8667 are the merges between that touch boolean source; not bisected. The runs and payloads are on `curved-demo-joins-build`. Every render on a branch carrying main fails at the tour step until the wall is re-derived, so TESSLANE's unit 6 has no frames.
- 2026-12-07 06:05Z — **Main red, reported by TESSLANE.** Klein wall 3's stop moved: it now escalates with an `Invalid` margin on `bool_pierce_sector_side_curved`, and the tour panics at 1e-9 (render) and 1e-12 (`eps_regression`). PR 8579 is the likely cause and among the suspects (8579, 8628, 8667).
  - **Filed** P0 `main-red-klein-wall-3-escalates-an-invalid-pierce-margin`.
  - **Lane F is dispatched** to bisect and trace the `Invalid` margin.
  - **Lesson:** PR 8579 changed sector-side readers that the demo walls reach. Its probes didn't include `demo-tour`. From now on, a SPLICE lane touching `topo::boolean` runs the `demo-tour` tests too.
- 2026-12-07 06:10Z — **Fork 4, round 1: the designers split.**
  - **A** recommends folding from the first pair's judgement. It removes a duplicated 111 s; A argues this also removes an order effect, since a given step 1 builds a∪b differently from a decided one.
  - **B** recommends one section per carrier pair, shared through lineage, plus a given==decided convergence fix, with step-1 reuse as a cache. B's objection to A: the gain depends on member order.
  - **The measurements disagree** on intersection's share of the time.
  - **Both flag** the per-step tier-3 gate over the whole accumulation, growing as n × body, as the next cost.
  - **Round 2 sent to both.** It asks for the split re-measured, B's order point against A, C's feasibility traced, whether convergence makes option 1 a cache, and the `NaryJudgement::body` doc-vs-code question.
- 2026-12-07 06:22Z — **Fork 3, designer B's report.**
  - **Recommendation:** one sense-free overlap reading. `first_order_overlap` reads the departure against the wall via `within_curve`. `sector_overlap`'s opposite-sense guard and the join's `stands_on` gate both go; `crescent` stays only for a bound with no wall.
  - **Premise correction:** PR 8579's two attempts failed because of `stands_on`, not the reader. B measured that both gates guard nothing on main: the 8 cells of `tang/a-flush-closed-rim…` build to their closed forms with `stands_on` lifted.
  - **Brief error (mine):** `tang/a-crescent-between-aligned-faces-is-read-as-a-touch` is open, not closed.
  - **Also red on main, cited by B:** `germ_coplanar_conic::every_op…`. GREEN's open row `main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb` holds it.
  - Waiting on designer A.
- 2026-12-07 06:29Z — **Fork 3 converged in round 1.** Both designers recommend the same final state, A:
  - one sense-free overlap reading: `within_curve`'s strict signs in `first_order_overlap`;
  - `sector_overlap`'s opposite-sense guard deleted;
  - `join::stands_on` and `bool_rim_face_opposed` deleted (measured stale: its refused cells build SOUND at closed form on main);
  - `crescent` kept only for wall-less bounds (the ellipse row needs it).

  No ratified text changes, so there's no `[ev]` PR. One unconfirmed difference: whether aligned ∩ is pinched along a ruling (B) or SOUND (A). Lane G re-measures it.
  - **Lane G dispatched:** `session_01BJC3B3viNYk2YY6A5LfUiB`, branch `splice/sense-free-coplanar-overlap`. It closes TANG's `a-crescent-between-aligned-faces-is-read-as-a-touch` and `a-flush-closed-rim-at-its-vertex-is-joined-reversed` with it, and notes the general form (A′) on the P3 double-reading row. Its gate includes `demo-tour`. A dual review follows. Designers archived.
  - **For GREEN/Ev:** designer A saw 10 slow rows red on main in its container. Most are probably already held (e.g. `a_hole_sharing…`, `germ_coplanar_conic…`); unchecked are `a_rim_arc_beside_a_bent_spline_wall…`, `a_sheath_on_its_blade…`, `bisector_nodes` ×2, `cylinder_sphere_frame…r_0_1_across_the_rim`, `pi_seam_and_kiss…`, `ellipse_torus::a_torus_crossing_the_rim…` and `spheres_crossing_off_every_edge::a_trimmed_face…`. These are GREEN's to triage against the nightly.
- 2026-12-07 06:40Z — **Fork 4, round 2: narrowed, not met.**
  - **B withdrew C:** the shared section table is about 4 s of a 90 s pair boolean, and `bool_connect` is per-operation chord minting. B now recommends convergence (given == decided), then step-1 reuse as a cache only where the judgement ran in list order (#4323).
  - **A conceded the order point** but recommends C plus step 1 by rank plus convergence. A's C estimate (31.7 s) rests on attributing `bool_connect` to the section.
  - **Both agree:**
    - the code of `NaryJudgement::body` is right and its doc stale;
    - the per-step gate (about 40%) is the next lever and gets a row.
  - **Round 3 sent to both.** It asks to settle what `bool_connect` measures, and rank vs list order for step 1.
- 2026-12-07 06:50Z — **Fork 4 converged in round 3**, after splitting in round 1. A conceded both points:
  - B's 4 s figure for the shared section stands. A's 31.7 s was the whole `bool_connect` join, which is per-operation chord minting.
  - Reuse by rank recreates the order effect and moves the kept carrier to mint order, against #4323.

  **The agreed recommendation:** a handed verdict builds what deciding it builds, and the fold's first step is its judgement wherever that ran in list order (≈205 s → 115 s on the teapot union at 1e-6). Shared sections are rejected.
  - **`[ev]` PR 8684 opened** (`splice/ev-nary-union-first-step`). It edits DM4 in `crates/editor-core/REFERENCES.md` by adding one paragraph, the cost sentence kept. The body carries A's and B's final For Ev sections verbatim. I'm subscribed for Ev's comments.
  - **No DESIGN-FORK-LOG row:** both designers ran on Opus during the Fable outage (Ev's instruction this sitting), so the fork carries no model-comparison data. This follows the spirit of MODEL-COMPARE rule 12. To tell Ev at hand-back.
  - **Rows:**
    - the fold-cost row is parked on 8684;
    - filed P2 `a-unions-fold-gates-the-whole-accumulation-at-every-step` (design: true);
    - filed P3 `nary-judgement-body-doc-says-no-records-are-carried` (cost E).

    Designers archived.
- 2026-12-07 06:58Z — **PR 8685** (doc-only): `NaryJudgement::body`'s doc fixed; it closes the P3 doc-drift row. The row lives on that branch, so it is removed from this one. I merge on green.
- 2026-12-07 07:13Z — Ev asked on PR 8684 what is special about the first pair. I answered: step 1 is the only fold step whose operands are both members (from step 2 on, operand A is an accumulation, which no judgement computed), so it alone repeats a judgement. That holds where the judgement's rank order matches the list order.
- 2026-12-07 07:20Z — **Ev challenged PR 8684:** does decision 1 really stop `Union[a,b]` and `Union[a,b,c far]` building a∪b differently? From `run_members`: **no, not fully.**
  - Where the ranks agree with the list order, decision 2 alone closes the gap by construction.
  - Where they disagree, the judgement decided b∪a, and handing its reading on keeps b's carrier while `Union[a,b]` keeps a's. Convergence can't close that.

  I answered on the PR and corrected the body: the decisions are re-ordered, and decision 1 (convergence) is re-labelled as code health, separable from the cache. **The designers overclaimed it, and I didn't catch it.**
- 2026-12-07 07:45Z — PR 8685 (the NaryJudgement::body doc) merged on green.
- 2026-12-07 11:18Z — **Lane F reported PR 8693** (klein wall 3, P0 main red), frozen head `13b7f10479b`, gate green.
  - **Bisected to PR 8579.** Its vertex-pair charge took a spline face's lever from `min_radius_of_curvature`, which is poison on a spline, so `sagitta_charge` built NaN.
  - **The fix:** a spline's lever is its chart's certified arm (`bound_side::ChartLever`), and no arm read refuses as `PierceLeverUnread`. Wall 3 is back at its pinned stop.
  - **Pin rows:** `spline_charge_rows` (red under the old lever).
  - **Probes:**
    - `review_curved` 2/2;
    - the tour runs at 1e-9;
    - demo-tour passes at 1e-12;
    - at the default ε, 63 of 113 rows passed (every klein, lily and gallery row) and 50 slow rows were not run. `tour_runs_green_at_eps_1e_6` is red, held by the sectcone P1.
  - **Filed:**
    - P2 `a-zero-charge-lever-reads-an-invalid-margin`;
    - BAND P3 `radius-headroom-on-a-spline-support-builds-its-margin-from-poison`.
  - **A single FULL review (Opus)** is dispatched: `session_01BJC3B2MrQj7AwvF6syrT8E`. It was asked to run the teapot rows too.
  - **Lesson confirmed:** 8579's margin read a known-poison radius. The reviewers checked the wall readers, but not the lever source that `charge_lever` takes.
- 2026-12-07 11:33Z — **PR 8693 FULL review: APPROVE-WITH-FIXES** (`session_01BJC3B2MrQj7AwvF6syrT8E`).
  - **Confirmed:** the cause and the fix; the pin rows bite under the mutant.
  - **MAJOR (pre-existing, from 8579's branch):** `charge_clears` swallows `PierceLeverUnread`, leaving a fail-open first-order side.
  - **MINOR:**
    - `(Some(spline), None)` falls back to the poison lever;
    - the pin rows don't detect a degraded lever.
  - **Style:**
    - the spline-lever rule is spelled twice (vtxfac and ChartLever);
    - `ChartLever::arm` ignores its arguments after the first call;
    - the doc overclaims the reach.
  - **The fix pass is sent to lane F,** time-boxed because main is red. Propagate the refusal, falling back to a P1 row if it reds rows. Make the fallback an invariant refusal; fix the API and doc. File a P2 for unifying `PierceLever` and a P3 for a degraded-lever row. I read the diff, then merge; the teapot and gallery rows are pending from the reviewer.
- 2026-12-07 11:35Z — **TESSLANE found a second main red from 8579.** The slow gate `live::tests::the_public_surface_door_is_read_only_outside_the_crate` fails because sectors.rs calls `body.face_surface(` at two sites. It runs only on PRs that edit live.rs, so 8579's CI never ran it. TESSLANE filed it in tracker PR 8709 (P2, E). It was added to lane F's PR 8693 fix pass.
  - **Lesson:** a SPLICE lane touching `topo::boolean` should also run topo's slow gates (`live::tests`), not just the per-PR set. I'll put it in future briefs.

## 2026-12-07 — note from TESSLANE: a slow-set gate in `live.rs` is red on main through `boolean/sectors.rs`

(TESSLANE orchestrator.) Unit 6's hosted kernel job (PR 8613, run
47806068355) ran `topo live::tests::the_public_surface_door_is_read_only_outside_the_crate`
and it is red: `boolean/sectors.rs` reads `body.face_surface(` at two
sites, added by this program's commits of 2026-12-06. Read on main,
not run there. Filed as
`work/splice/main-red-the-public-surface-door-gate-finds-sectors-reading-face-surface.md`
(P2, E). Nothing else of SPLICE's was touched.
- 2026-12-07 12:55Z — **PR 8693 MERGED** (`d3e7d02b1f`), from frozen head `9a56cc2811`, CI green. This fixes the klein wall 3 main red.
  - **I read the fix-round diff:**
    - `charge_clears` passes the charge's own refusals on;
    - `(Some(spline), None)` is now an invariant refusal;
    - `ChartLever` owns its chart and point;
    - a degraded-lever row was added, red under the `Everywhere(MAX)` mutant.
  - **Filed** P2 `a-spline-faces-lever-has-two-spellings`.
  - **Still pending:**
    - the `face_surface` gate fix, as lane F's follow-up PR on `splice/sectors-reads-faces-through-the-door`;
    - the reviewer's teapot and gallery rows at the default ε.
- 2026-12-07 12:58Z — **Lane G reported PR 8706** (fork 3, sense-free coplanar overlap), head `3910b6c19c`.
  - **All five items are in.**
    - `bounds_overlap` reads through `within_curve_signs`;
    - the sense guard is gone;
    - `stands_on` and `bool_rim_face_opposed` are deleted;
    - `crescent` is kept, measured as needed for the ellipse;
    - its `coincident_run` clause is measured inert, kept for the general form.
  - **Re-pinned to closed forms:**
    - the boss aligned 12 cells (∩ pinched along the ruling, seams welded, cited to TANG's cusp-edges row);
    - the flush rows;
    - review_4831 p1.
  - **The gate is red on one test,** `a_hole_sharing_the_rim…`. It is main's, held by EMBEDCORNER's parked P1, and runs only because the PR edits its file. I'll merge past it on judgement (orchestration-model: "Merging is your judgement").
  - **The 1e-12 slow set can't complete hosted** (the runner loses communication, on main too).
  - **Asked lane G** to merge main (8693 overlaps in sectors.rs) and run demo-tour past klein (gallery, teapot). The dual review follows on that head.
  - **Throwaway refs** `splice/measure-no-crescent`, `splice/measure-no-coincident-run`, `splice/sense-free-coplanar-overlap-{rc,e12}` are to be deleted, or listed for Ev.
  - **For GREEN:** lane G's probe.yml dispatch on `main` cancelled a main probe through per-ref concurrency (run 47786656882).
- 2026-12-07 13:08Z — **PR 8706 dual review dispatched** on frozen head `dab204d454` (main with 8693 merged in clean; topo fast 4835/4835).
  - **Reviewers:** R1 `session_01BJC3B2ZtxspncZmdHkRWR2` and R2 `session_01BJC3B2Hjs5mNcPU2pR7gEv`, both Opus, with identical briefs, concurrent.
  - **No SECOND-REVIEWER-PROTOCOL draw or row:** its first reviewer must be Fable, which is out. This follows this sitting's outage practice.
  - **Lane G** confirmed its diff adds no `face_surface` reader. Its demo-tour run past klein is in flight.
- 2026-12-07 13:15Z — I archived the PR 8693 reviewer. It had sat idle since 12:01, waiting on a background teapot run that never woke it. The teapot and gallery check on post-8693 code is covered by lane G's demo-tour run on `dab204d454`, which includes 8693.
- 2026-12-07 13:35Z — **PR 8717 MERGED.** Two lines in sectors.rs now read through `proven_face(face).surface()`, the FaceView door, and the PR closes TESSLANE's `main-red-the-public-surface-door-gate…` row. The lane showed the gate test green locally (`--run-ignored all`) and topo fast 4836/4836. I read the diff myself and merged with `gate ok` green and only closure pending: a trivial change, so merging is my judgement. Lane F is archived; its P0 work is done.

2026-12-07 13:36Z — Lane F's 13:33 note (my 12:45 message reached it late): 8717 was cut from its 8693 tip with main merged, branch `splice/sectors-reads-face-surface-through-its-view`; it also pushed two commits (c2d9d7d20f) to the 8693 branch after that PR merged at 9a56cc2811. Those are not in main and are superseded by 8717; nothing to do. Lane F already archived.

2026-12-07 13:46Z — PR 8706 R2 (Opus) reports REQUEST-CHANGES at dab204d45. Majors:
- **M1:** the aligned ∩ now ships the pinched crescent with each wall's π seam on the ruling, where README:587 (Ev, PR 5395) asks for two cusp edges. Tier 3′ passes it only because of a blind spot, and the test pins `NonManifoldEdge{count:4}`. Main refused this typed.
- **M2:** the wall reading in `bounds_overlap` is unwitnessed. Mutant B, which reverts it to directions, turns 0 rows red; the guard and `stands_on` deletion carry every row.

Minors:
- m1: `crescent` is not gated on a tie.
- m2: `?` short-circuit in `bounds_overlap`.
- m3: the docs promise a spline crescent that is never read.
- m4: wall-less flush rims are unguarded and unwitnessed.

R2 also corrects my brief: `charged_side` does not read 8693's `ChartLever`. Holding adjudication for R1.

2026-12-07 14:10Z — PR 8706 R1 (Opus) reports APPROVE-WITH-FIXES. Its MAJOR is the same as R2's M2: a mutant that removes the wall reading survives. Adjudication of the union:
- **F1, R2 M1 upheld over R1.** R1 read the ∩ census as D1's two cusp edges. The PR's own TANG note (tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md:103) says they are each wall's seam, "not the two cusp edges D1 tier 3 asks for". README:587 (Ev, PR 5395) and main's typed refusal stand. Ruling: the aligned ∩ and p1 ∩ refuse typed until the cusp form is built. File the tier 3′ blind-spot row. If no clean refusal site exists, lane G stops and reports; the `[ev]` route is my call.
- **F2:** witness the wall reading with a row the direction-only mutant turns red; if none can be built, report before deleting (fork 3 put it in).
- **F3:** gate `crescent` on a wall-less tie, per fork 3. **F4:** `Answering::Any` climb in `bounds_overlap`. **F5:** docs (spline, non-plane, "narrowing", note at `coincident_run`).
- **F6:** rows for the wall-less flush rim and the identity clause. **F7:** correct the body's claims 3, 4 and 5.

Not taken (style): the reader triplication (P3 row exists), mutants.py (dated), the splitdoor row wording, Q7 (body only). Fix pass sent to lane G, after its demo-tour run.

2026-12-07 14:52Z — Lane G's demo-tour on 8706 at dab204d45. The binary ran through klein, every later scene and the whole teapot section with no panic; G's 40-minute cap stopped it in project-box after its wall 1 RETIRED line. klein:: is all green, including the bottle's two-walls row (green since 8693), and the gallery rows finished so far are green. The teapot probes were still running; I told G to stop waiting, start F1–F7 now, and re-run demo-tour on the fixed head.

2026-12-07 15:16Z — **8706 F1 re-ruled** after lane G stopped and reported. No clean typed-refusal site exists. The aligned ∩ carries each wall's π seam plus an EdgeEdge record (2v3/4v1; B ∩ A 6v1/16v5), which is exactly the form main already ships unrefused for nested-kiss fat ∖ thin (wedge_end_doors). TANG's open row `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material` owns that typed refusal. The only candidate site is new result-gate code, which would also flip main's nested-kiss pin and is TANG's ground.

Ruling: ship the seam form, pinned to that TANG row, with new witnesses appended to it and the PR body stating the typed-refusal → seam-form move plainly. No `[ev]` PR: README:587 is unchanged and main already carries the defect with an open row. To tell Ev: 8706 turns a typed refusal into a known-defective form on more poses.

2026-12-07 15:40Z — 8706 F2–F7 done locally by lane G:
- F2: witness row `a_crescent_between_circle_bounds_reads_off_their_walls` goes red under the direction-only mutant.
- F3/F4: `bounds_overlap` is now an `Answering::Any` climb returning Overlap/Touch/Tied, and `crescent` reads only the tied pairs on plane faces.
- F5: docs fixed.
- F6: three rows filed. The tier-3′ blind spot went to CENSUSREAD (census.rs is that program's ground); I accept that.
Our messages crossed on F1, so I re-sent the 15:16 ruling. G finishes F1 and the gates, then pushes.

2026-12-07 16:45Z — **PR 8706 MERGED** at 3e3e6b98d7 (merge f7f625ecb2) on judgement past red gates.
- **Fixes:** F1 per the 15:16 ruling: the ∩ pins are re-cited to TANG's nested-kiss row, with witnesses appended (p1's ∩ is EdgeEdge 3v1/12v3). F2's witness row goes red under the direction-only mutant. F4's Any climb got its any-climb-pins row, which goes red under a first-refusal mutant.
- **The two red gates, test (kernel) and probe, red only on main's reds:**
  - `a_hole_sharing_the_rim…`: EMBEDCORNER, parked P1.
  - `bisector_nodes::a_rim_near_a_node…`: EMBEDCORNER `a-rim-fifteen-zeros-off-a-node…`, dispatched.
  - plus the four rows G listed from its baseline, all held by GREEN or EMBEDCORNER rows.
- **Other gates:** topo fast 4840/4840, sweep fast 3067/3067; live::tests passes now.
- **demo-tour:** klein 5/5 and gallery 3/3; the 4 teapot walls are unverified, left to the nightly as before.
I read the sectors diff: `ReadBy` provenance, `BoundsOverlap::{Overlap,Touch,Tied}`, and `crescent` fed only the tied pairs.

2026-12-07 17:37Z — Lane G's demo-tour on 8706's merged head 3e3e6b98d: 12/12 green. That covers klein 5/5, gallery 3/3 and all 4 teapot walls; each teapot wall ran 47–59 min. Nothing about 8706 is left unverified. Lane G is archived.
- 2026-12-10 (GREEN) — PR 8579's `departure_code` decides
  `bool_departure_sense` on the cosine of two unit normals against the
  length band, which `topo`'s `rim_dim_boolean_twins` reads as 1.0 at
  both scales. GREEN listed it in that suite's `KNOWN_NONLINEAR` with a
  check that it is still off-scale, and filed the fix as evidence on
  `work/scalar/authored-and-derived-directions-decide-a-unitless-norm-against-the-length-band.md`.

## 2026-12-11 21:21Z: a note from ONEROUND (shared ground: `curve_face/`)

(ONEROUND orchestrator) A ONEROUND unit is building in `curve_face/circle_torus.rs` and `curve_face/ellipse_torus.rs`: `work/oneround/a-conics-walk-against-a-torus-a-sphere-or-a-wall-reads-its-distance-from-the-surface.md` (`oneround/conic-distance-walk`). The walks there read the conic's distance from the surface in metres; `torus_walk_metered`'s meter and the root slack lose their rounding share to a tangent pose decided first. Design and status: `[ev]` PR 9001; nothing merges before Ev answers it.
- 2026-12-13 — SCALAR's PR 9147 deletes `every_candidates`' run fallback, half of `a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus`; the end rule's own `Joined` read for every candidate at `Interval` remains, and the row stays open (dated section).

2026-12-14 18:15Z — Ev asked on 8684 (2026-12-09 04:07): "can you remind me what the judgment step is for?" This session was not woken until 12-14, so the answer is about five days late. Answered from REFERENCES.md "Contact is judged pairwise…": each pair's decisions depend only on that pair, the fold decides no carrier pair, refusals are order-free, and rows are kept in member space. Also covered the order effects that remain, the n(n−1)/2 cost with its escalate-to-Ev clause, and why step 1 is the one step that is a judgement. 8684 waits on Ev.

2026-12-14 18:17Z — **Ev ruled on 8684:**
- Decision 1 (first step = list-order judgement): "yes but only if it doesn't require weird information flow or weird special cases".
- Decision 2 (a handed verdict builds what deciding builds): "sounds good".

**What I did:**
- Rewrote the DM4 paragraph principle-first per CLAUDE.md's new rule (PR 9181), as "A decision has one form, and is made once", with today's means marked.
- Reopened the reuse row with the ruling and Ev's condition. If the build needs a new channel or a further special case, the lane stops and raises an `[ev]` PR. Decision 2 goes first.
- Took `[ev]` off the title and put the answer at the top of the body. Merging once the gate is green, then dispatching an implementer.

2026-12-14 18:24Z — **PR 8684 MERGED** (9d7ab2580b) with a green gate; DM4 now carries "A decision has one form, and is made once". Unsubscribed from 8684. **Dispatched lane H** (session_01BJC3B5j5CUeAmR3wfwizGc) on the reopened reuse row, in two PRs:
- `splice/handed-verdict-one-form` first (decision 2);
- then `splice/fold-step-one-is-its-judgement` (decision 1), with Ev's condition binding: a new channel or special case means stop and report.
Gates include demo-tour and topo's slow gates. H opens its PRs but does not merge them; I review and merge.

2026-12-14 18:40Z — **Lane H stopped before building.**
- **Decision 1 fails Ev's condition.** `one_description_per_class` wears members after the judgements and before step 1 (nary.rs:827-833), so judgement (0, 1) is not step 1 wherever the two members share a carrier. Reuse would need an "unworn only" special case. Opened **[ev] PR 9292**: drop the step-1 sentence from DM4. Options A drop (recommended), B the special case, C judge worn members (information flow). The reuse row is parked on 9292, and I'm subscribed to it.
- **Decision 2 can only be partly one form.** The one-carrier use needs ONEDOOR's P1 (re-keying `SameCarrier` through lineage, a new channel). The tool-material record path has no deciding reading. Ruled for H: PR 1 builds (a) kept member, (b) junction, (c) rows restated for every class and (e) one rim guard. (d) section door: try it; drop to a P2 row if it hits `restated_rows`' unreachable. The one-carrier use stays restated. H may re-word DM4's "today …" means-clause to match.

2026-12-14 19:30Z — **Lane H on decision 2:** built (a), (b) (margin only; a rim with no touch would change the build) and (c) and (e). (d) is filed as P2 `a-handed-fold-step-records-no-section-rows`. Gates so far: topo ci 5174/5174, editor-core ci 3372/3372, sweep n-ary rows 85/85. The two `live::tests` reds are main's (GREEN rows).

**Conflict:** with (c), `review_subtract_bodies_a::every_order_of_the_tools_decides_and_records_alike` goes red. In "holes sharing faces", a cut step now restates a tool–tool one-carrier row, and publishes it only in tool orders where the walls meet.

**Ruled option (1):** a subtract publishes every tool–tool judged row whole, as a union does. Grounds:
- DM4 (REFERENCES.md:211) says the subtract fold is order-free in the tools;
- the held-back rule is only `publishes_judged`'s code doc, not ratified text;
- (2) and (3) would be special cases.
To tell Ev: subtract nodes now publish their tools' contact rows.

2026-12-14 19:26Z — **Ev on 9292: "sounds good"** (option A, drop the step-1 reuse). The row is set to dispatched for decision 2 alone, `[ev]` is off the title, and the answer is in the body. Merging at 4caf65af0d once its gate is green.

2026-12-14 19:30Z — **PR 9292 MERGED** (e71b100601) with a green gate. DM4 now reads "A decision has one form", without the step-1 reuse.

2026-12-14 22:03Z — **PR 9310** (lane H, decision 2) is up at 1f648d671c.
- **Scope:** built (a), (b) margin-only, (c), (e) and option (1). `publishes_judged` is gone. The one review pin that moved is renamed `…_publish_their_contact_in_every_order`.
- **Gates:** hosted green except the `gate ok` slow set, red on one row, `offer_rows::every_withdrawn_tolerance_stays_withdrawn`. It is red on main and held by an open GREEN row. demo-tour 28/28.
- **Filed by H:** the 5e-9 slab volume move reproduces on main 9d7ab2580, so H filed it as GREEN P1 `main-red-two-slab-rows-pin-a-volume-the-union-no-longer-reads` (GREEN's to assign). Also filed SPLICE P2 `a-handed-fold-step-records-no-section-rows`.
- **Review:** dispatched a FULL dual review, both reviewers Opus. R1 is session_01BJC3B5DaueQZSoFr2Hn8jg and R2 is session_01BJC3B1oz1cxN8qyRmTC4uu, both briefed on the PR's seven claims and Ev's condition.

2026-12-14 23:22Z — **9310 R2 (Opus): APPROVE-WITH-FIXES.**
- **MAJOR M-a:** the handed kept side is inert. Only `used_on_every_moved_face`'s `unreachable!` reads it; the kept record comes from GluedClasses' Link. Mutant M1 survives every gate. So the re-worded DM4 means-clause states something that builds nothing, which R2 calls the "weird information flow" Ev excludes.
- **Minors:**
  - m-b: restated one-carrier rows carry the relation opposite to the judged row they cite (step SameOriented ↔ judged SameOpposite), and nothing states or pins that.
  - m-c: a subtract publishes contact between tools that lies wholly outside its result (Ev to be told).
  - m-d: mutants M3 (handed guard parting) and M4 (handed junction row) survive too.
  - m-e: the junction rim and touch stay two-form, with no row filed.
- **Style:** S1 the Tangent arms are duplicated; S2 parallel side tables; S3 "a margin-bearing decision has a row" held by convention; S4 the nary.rs:9 doc is stale.
- **Main-reds:** `revalue_boss_union_apart_to_its_parting`'s GREEN row has a stale count, and `a_holed_cylinder_wall_drops…` overflows its stack with no open row holding it.
Waiting for R1.

2026-12-14 23:40Z — **9310 R1 (Opus): APPROVE-WITH-FIXES, no MAJOR.**
- Mutants M1/M2 survive (the kept side dropped or inverted), and so does M5 (the tangent row only on its touch). M6 (the guard's parting) is killed in sweep by the coaxial kiss rows. M7 (the old wire.rs rule) is killed by the order row.
- m2: the order-freedom pin runs only in the slow set. m3: the junction rim is unscheduled. m4: the first verdict's kept side wins.
- Style: s1 two arms per class; s2 an invariant held by convention; s4 `Junction.rim` is never Some.

**Adjudication** (union with R2), sent to lane H:
- F1: delete the inert handed kept side (R2 M-a, R1 m1), since it has no reader, and re-word the DM4 means-clause.
- F2: settle the restated-relation flip (R2 m-b): state it and pin it, or fix it.
- F3: witness M5, witness M4/M3 if reachable, and cite M6.
- F4: drop `Junction.rim` and file a P2 for the handed junction's two forms.
- F5: the nary.rs:9 doc and claim 4's wording.
- F6: fold the tangent arms if a single overlap-source helper does it.
- F7: rows for the convention invariant (P3), a GREEN row for the stack overflow, and the stale revalue count.
Not taken: R1 m2 (noted in the body), m4 (moot), s3; R2 S2.

2026-12-15 02:20Z — **9310's fix pass, accepted at 4c4f67d47e.**
- F1: the kept side is removed (no reader was found). DM4's means-clause now names the margin and a coaxial circle's parting.
- F2: not a bug. A cut step reads the tool's face turned, and it is now stated and pinned. The pin's mutant goes red through a LoopWinding refusal rather than the relation assertion.
- F3: M5 is witnessed by the box-top grazing cylinder. The junction is reachable and is witnessed by rod + half ball. M6 is cited.
- F4: `Junction.rim` deleted, plus a P2 row. F5 and F6 done: the tangent arms are folded into `record_tangency`. F7: rows filed.
- Gates: hosted green except `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, which is red on main and held by GREEN. demo-tour 28/28.
No re-review, since F2 is not a bug fix. My merge was refused: the PR conflicts with main. Sent it back to H to merge main in.

2026-12-15 02:52Z — **PR 9310 MERGED** at a4a78c0514 (merge 7c84680738), on judgement past the one red slow-set row `offer_rows::every_withdrawn_tolerance_stays_withdrawn`. That row is red on main and held by GREEN. The resolved conflict was a tracker row only. I closed the reuse row with pr 9310: decision 2 landed, decision 1 was dropped by Ev, and its cost stands, with the per-step gate row as the next lever. Lane H is archived.

2026-12-15 — **Coupling note from ONEROUND (PR 9006, the squaring mints' cross form): `end_window_rows`' refused-stop row re-stated.** `a_refused_stop_loses_no_root_of_the_span` read one stop of a span stopped short of a shallow crossing (cylinder `r = 0.25`, sine `1e-5`, band `2e-13`) and required it to refuse, the root held by a window or by a bracket containing it. PR 9006's cross form moves the cylinder's frame bits, and that stop now answers by the end's own meeting, the walk's documented answer where the end reads ON with the crossing within the band's zero of it along the carrier (`walk.rs` module docs). The old assertion did not accept that answer. Over 41 stops `stop + k·2e-10` (each 8e-17 to 2e-11 m of arc past the crossing): main answers with 11 refusals, 10 crossing brackets and 20 end meetings; PR 9006 with 10 brackets and 31 end meetings. No root is lost on either. Re-stated as two rows: `a_span_stopped_short_of_a_shallow_crossing_answers_its_root`, the sweep over the 41 stops on the walk's contract, which goes red on main with the end-meeting allowance removed; and `a_span_stopped_past_the_band_refuses_its_root_over_a_window_that_holds_it`, the refusal mode at a stop `3e-8` m of arc past the crossing, refusing alike on both trees. The ONEROUND lane briefly filed a SPLICE row claiming those end meetings were lost roots (`a-span-stopped-short-of-a-shallow-crossing-loses-its-root-at-half-the-stops`); it was wrong, and is deleted on PR 9006's branch, never on main.

2026-12-17 06:45Z — **Picked SPLICE up again at Ev's ask** ("yes please" to the torus-arc P0; set the program back to ready or blocked on main when done).
- **Dispatched lane I** (session_01BJC3B5i4BHucw2oLoTpKXj) on P0 `a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting`, branch `splice/an-arc-ending-on-its-meeting-reads-it`. It must stop if the fix needs ratified text changed or settles the 17 gap-band rows.

**Triaged the 7 unbanded rows** (Ev's ask), against work/README.md's bands:
- P1 M design `the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments`: two more statements of the end rule (P1: two implementations of one logic), and a decision is open.
- P1 M design `the-split-planes-window-at-a-recorded-end-is-a-second-statement-of-the-end-rule`: the same class.
- P1 E `the-composite-arms-binomial-overflows-on-a-high-degree-carrier`: a panic in dev, and silently wrong weights in release, so a monotone reading is wrong on a degree ≥ 8 carrier against a torus. It is a live wrong answer, but not on everyday geometry, so P1, not P0. The fix is cheap.
- P2 E `line-torus-quartic-reads-its-closest-approach-off-an-offset-that-counts-the-start-twice`: interval width / error propagation, with the fix written (PR 7724's form).
- P3 M `a-places-proposal-value-is-read-outside-the-storing-door`: latent unsoundness, a number leaving the storing door. It is an audit of six readers.
- P3 M `the-spline-face-and-carrier-walks-cut-the-widest-side-whatever-holds-the-box-open`: wasted splits, and possibly a needless escalation at a crease. Not measured.
- P4 E `a-walk-reading-past-is-a-sign-its-one-constructor-keeps-off-zero`: type hygiene, with the fix written.

2026-12-17 06:57Z — PR 9503 merged (d8decdb03a), so the 7 rows are banded on main.

**Lane I's interim on the torus-arc P0:**
- **Reproduced:** on main fd40c16e2, with counts exact to the row.
- **Mechanism:** one, on all 98 rows plus the 17 gap rows. A located root's slack window (`circle_torus_sub_root_slack`) lies wholly before the start, and `on_span` drops it.
- **Fix:** `cross` now reads each window that misses the span by the end rule. A located slack joined to an end becomes that end's Joined meeting; any other joined window is extended to the end and refuses. Result: 85 of the 98 answer the start's meeting, and no answer moved to a refusal.
- **The 13 left:** all at ε 1e-12 on thin tori. `run_within` exhausts RUN_BUDGET (64 pieces; the curl needs about 140).

**Ruled (c):** land the 85, and file the 13 as their own P0. The new row names (a) a larger budget, with its cost measured, and (b) a three-state run that refuses when uncertified. (b) also moves the open gap rows, so it may be a design question.

2026-12-17 08:44Z — PR 9508 (lane I) has been stable at 99058cbac4 for 47 min. Dispatched a FULL dual review on Opus: R1 session_01BJC3B2Fec1CkFopiqLxWEV and R2 session_01BJC3B2qQ81euxtANvp4LLT. The brief covers the soundness of `Held::Located`, the extend-and-refuse arm, the Tangent/line_patch blind spot, channels and special cases, and whether `past_ends` is a second statement of the end rule. Lane I is told to freeze the head unless demo-tour goes red.

2026-12-17 09:20Z — Lane I sent its gates for 9508.
- Green: geom-brep, topo (with live::tests) and sweep ci; the slow rows.
- Tour ci: one known held red (lily).
- Sweep slow: one red, `a_shell_whose_tori_meet_along_circles_keeps_each_torus_a_region` (B5 pads 8.55e-5 against a pin of 3.35e-5). It is identical on main and held by no row, so I will file it as a GREEN main-red.
- Demo-tour: 9 of 15 read; the other 6 were stopped unread. I asked lane I to finish them before merge.

2026-12-17 09:28Z — 9508 R2: APPROVE-WITH-FIXES, no false meeting found.
- MAJOR: the residue row understates its scope. At ε 1e-9, a run past about 3e-4 m on R100/r0.01 reads "no meeting", and the row is filed at P2 when it is P0. I already ruled it P0.
- MINOR: no row distinguishes the soundness claims (M3/M3b/M4/M5 stay green), so near-edge-only, Stop-side and non-located-joined rows are needed. admit_stored's Located arm is unreachable. "Is every candidate joined" now has two homes (past_ends and every_candidates' Joined arm). past_ends has silent drops (Indeterminate read as not-joined). The extend arm may turn a meeting into a refusal.
- STYLE: the index side-table, Located duplicating Bisected, row 2 unable to fail, and the conic_quadric claim in the body.
Waiting for R1 before adjudicating.

2026-12-17 09:40Z — 9508 R1: APPROVE-WITH-FIXES, no MAJOR.
- It reproduced the table exactly. On a 17,640-arc battery of its own it found zero moves to a refusal, and the extend arm never fired.
- MINORs: the edge check and the admit_stored arm are unguarded. place re-reads the root, so a disagreement drops silently (m2). Indeterminate is read as not joined. The residue row is under-scoped (28 more at 1e-12, thin300).

**Adjudication** (the union of R1 and R2). One fix pass, sent to lane I:
- (1) The residue row goes to P0 and is re-scoped (R2's ε 1e-9 / 3e-4 m instance, R1's 28).
- (2) `place` becomes the single home for reading a Located window: the root and both edges must read Joined to the same ends, any disagreement or Indeterminate keeps the window (a typed refusal), and the hull copy is removed.
- (3) The extend arm is removed: it is dead, unpinned, and speculative.
- (4) admit_stored's Located arm is removed: it is unreachable, and Desync is loud.
- (5) A per-window Option<Located> replaces the index side-table, and Located is built on Bisected.
- (6) Rows that redden: near-edge only, the Stop side, conic_quadric and ellipse×torus Located, and the disagreement arm if it can be built.

Reasons: Ev's standing "no weird information flow / special cases" and C5's fail-loud. Code with no row is removed rather than kept on speculation. The reviewers are archived once the fix pass is reviewed.

2026-12-17 11:31Z — Lane I's 9508 fix pass is at 0b090d33d.
- All six items are done. place_past is now the one home for reading a Located slack; the extend arm and admit_stored's Located arm are gone; each window carries Option<Located>.
- The new rows redden under the named mutants. The residue row is P0 and re-scoped. A new P2 row covers closed-form slacks that are still dropped unread.
- The battery holds at 169/13/160/45. Gates are green apart from the held lily main red. The 15/15 demo-tour on 99058cbac stands, since the fix pass touches geom-brep internals only.
Sent R1 and R2 a delta review.

2026-12-17 11:40Z — 9508 R2 delta: APPROVE.
- Mutants A, B and C each redden the intended rows.
- MINOR 1: the P0 residue also hits the fat R1/r0.25 torus (no meeting from about 1.2e-3 m past at ε 1e-9). The row's "thin-torus" framing understates it.
- MINOR 2: an end already holding a Joined meeting can be pulled into a refusal by a disagreeing located slack past the same end. That refusal is sound but not owed; the fix is to drop that window when joined[end] already holds the end.
- Style: the "both ends" fallback can cover the whole span on a short arc; probably unreachable.
Waiting for R1 so the fixes go in one push.

2026-12-17 11:45Z — 9508 R1 delta: APPROVE.
- Both batteries are identical to the first head.
- One mutant is green: root Past with edges Joined being dropped.
- MINOR: the Held::Located doc is contradicted by topo's face_reading store path. Desync is loud but misnames the case.
With both delta reviews at APPROVE, I sent lane I one last small pass instead of filing everything as rows, because each item is cheap:
- (1) a joined end's meeting is not pulled into a Located refusal;
- (2) a row for root-Past with edges Joined;
- (3) fix the doc, and a P3 row for face_reading's mistyped refusal;
- (4) the residue row is renamed with the fat-torus instance;
- (5) the fallback arithmetic and doc agree;
- (6) one spelling of the push.
I merge on the lane's report; there is no third review, since these are small and each is pinned or doc-only.

2026-12-17 12:30Z — **Merged PR 9508** at ed0165e70 (merge 2d1af1c2cb).
- Lane I's final pass covered all six items. The 864 battery is unchanged at 169/13/160/45, and geom-brep ci, the slow curve rows and lint are green.
- Item 1 has no row: the pose wasn't found in about 4,500 spans, and the PR body says so.
- Closure was still running at merge, outside the gate. It was green on 0b090d33d, and the final pass touched geom-brep internals only.

Filed GREEN P1 `main-red-a-shell-whose-tori-meet-along-circles-reads-b5-pads-past-its-pin`. It has been red since at least 2026-12-06 and no row held it.

**Program set to `ready`** at Ev's ask. Open P0 `an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out` (option (a) is dispatchable; (b) is a possible [ev] fork), plus open P1–P4 rows. Orchestrator stood down; lanes archived.

2026-12-20 17:30Z — **SPLICE taken up** (Duet orchestrator; lanes run as subagents in this container, Ev's choice of venue). Dispatchable P0/P1 slate on pick-up: two P0, three P1.

- **Closed** `main-red-klein-wall-3-refuses-spline-crossing-unsettled-floor-at-1e-12`: the tour walk at ε 1e-12 is green with its scene-walk step executed (runs 50599795735 and 50646401041, the latter on a commit now on main), so wall 3 is back on its pin with no re-pin. The fixing merge is not named; the row says so.
- **Nightly red on SPLICE ground**: `the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12` (P2). Its two 1e-12 pins pass since PR 9591 (BOXFINISH's nightly-1220 note on the row), so the nightly's full suite at 1e-12 is red on them. A red main is the orchestrator's, whatever the row's band: lane D reads whether both orders build SOUND at the sliced volume, and lifts the pins and sweeps the two stale docs if so.
- `the-composite-arms-binomial-overflows-on-a-high-degree-carrier` (P1, E) reads as already cured by 59d7f3754b (2026-11-26: the composite's rows stop at `QUOTIENT_MAX_DEGREE` with a typed unread; `pieces::binomial` folds in `u128`). Lane B confirms on the row's own carrier, adds the row at the degree that overflowed, and closes it.
- **Tiers.** Lane B: orchestrator's read (a test row and a close; a code change beyond that goes to a single review). Lane D: orchestrator's read if the diff is the pins and the two docs (the evidence is the probe at 1e-12); a code change goes to a single FULL review on Fable 5.2.
- **Design forks, weighed now** (designers per `docs/prompts/designer.md`; draws on `analysis/design-fork/splice-gap-band-end` and `analysis/design-fork/splice-end-rule-readers`, two designers each):
  - the gap-band half of P0 `an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out`: what an end whose run the band reads in its gap is owed;
  - P1s `the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments` and `the-split-planes-window-at-a-recorded-end-is-a-second-statement-of-the-end-rule`, weighed as one question (readers that say what a span's end owns without the end rule's home). Whether either goes to Ev is settled after reconciliation.

2026-12-21 — **PR 9688 (`one-owner-of-an-end`)**: closes P1s `the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments` and `the-split-planes-window-at-a-recorded-end-is-a-second-statement-of-the-end-rule`.
- **Design.** Weighed as one fork by two designers (draw on `analysis/design-fork/splice-end-rule-readers`; reports there). They agreed in round 1: what an end owns is `Span::place_root` through `cross`, a vertex's record only receives it; delete classify's window arm and `window_at_an_end`, `end_owned_tangencies`, `own_place`; the line arms read `cross`. Not Ev's: it applies C5's end rule as approved on PR 7887 and changes only agent-written text (the "Implemented" paragraph from PR 7920 and PR 8039, U4c). Round 2 was reopened by the implementer's measurement (a near-tangent witness built 6/6 on main, 0/6 on the branch); both designers traced it to `face_reading::walk_joined` splitting at a joined root, and agreed the fix there, for every carrier.
- **Tier: single FULL review on Fable 5.2** (deletions whose replacement is `cross`'s existing answer, each reversible, shared ground with many programs). Verdict APPROVE-WITH-FIXES, no MAJOR. Taken: the bisector cell's "stacking" diagnosis was wrong (two f64 readings of one distance straddling the band's edge; the cell is now skipped citing the embedcorner abort row, not pinned); the agreement check's second direction could not fire and is removed; an unread distance no longer falls to `Contradiction`; one end reading (`carrier_distance::end_reading`); a line whose two carrier ends read Zero lies in the plane (`pose::plane_line`, row at 0.6/1.2/1.6 zeros); rows citing deleted symbols noted or closed. Argued down: none; left as noted: the float-equality selector, the unmeasured cost of reading `cross` on every line × plane pair. Fix pass merged on the orchestrator's read (each item pinned or doc-only).
- **Gate** on `8f320d8509` (run 50779555312): red only on inherited main reds (`bisector_nodes` at 30000 zeros off, topo `offer_rows`). Full suites against main by name: topo 12 = 12, geom-brep 1 = 1, sweep differs only by three order-dependent main reds that pass in the branch's full run and fail alone on both trees.
- **Filed:** `a-joined-runs-boundary-meeting-is-not-read-as-its-event` (P2, design; the needle's A-first cells and four unit rows refuse typed until it lands), `the-junction-window-gives-an-ends-root-to-a-declared-junction-ahead-of-cross` (P3), CENSUSREAD's `census-point-touch-re-places-a-joined-touch-by-its-chord`; `the-line-patch-arms-binomial-weights-pass-2-53-on-a-high-degree-patch` (P3, from PR 9673).
- **Coupled:** SCALAR's `scalar/a-recorded-end-reads-its-run` rewrites `classify::edge_roots` around `window_at_an_end`, which this deletes; its row carries a note.

2026-12-21 — **`[ev]` PR 9733**: the gap-band half of P0 `an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out`. Two designers (draw on `analysis/design-fork/splice-gap-band-end`, reports there), two reconciliation rounds, agreed: an end the band reads in its gap owns no meeting and is owed a meeting that holds it or lies within the escalation width of it, else it escalates; a run with a point in the gap joins neither way. One question to Ev: refuse, or report the inside meeting with the end off the face. The unit (the fold goes, every run read three ways, an end-first pass in `cross`, the oracle flips) is built after the answer. Off the question, from round 2: a live silent answer on main, a root just past the stop with the start 3ε off and read by no run (a meeting at the stop, the start silently off the face); it is this unit's to cure. Disclosed in the PR: about 5,700 newly refusing answers on the 182,160-arc end battery (the implementing lane's count for the run change, not re-run).
2026-12-22 19:17Z: **a note from SCALAR** (shared ground: `curve_face/composite/walk.rs`).
- SCALAR's recorded-end unit stopped on main: PR 9688 removed `window_at_an_end`, and the route through `edge_roots` was the reader deciding by the vertex's record.
- It is re-scoped onto your ground. The branch is `scalar/a-recorded-end-is-crosss-meeting`, from main, for SCALAR P1 `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run`.
- **The change.** The spline composite's `near_end`/`past_the_end` answer an end the walk reads ON, whose run is the end's monotone piece holding one root, as that end's meeting with the run as its allowance, as `OnSpan::Joined` carries one. `edge_roots` is unchanged and reads it through `ends_agree`.
- **The ground for it:**
  - DL5.2 as ruled on PR 9181: within the band, the root and the end are one meeting;
  - your 9688 sentence: what an end owns is `cross`'s answer.
- **Not touched:** an end the band reads in its gap, the question of your `[ev]` PR 9733. The lane is told to stop if its change would decide one.
- The PR will announce the seam.

2026-12-22 — **Ev answered `[ev]` PR 9733: refuse** ("yes, this is good", 2026-12-22T20:03Z). The C5 sentence lands with it; the design-fork row carries the decision and the label mapping. The gap-band unit is dispatched next.

2026-12-23 01:01Z: **a note from ONEROUND: PR 9825 and your PR 9793 both rewrite `carrier_distance::run_within_reading`.** Whoever lands second merges both rules.
- Yours deletes the fold of an end in the gap to `Off`. Ours leaves that arm alone, and it goes with yours.
- Ours removes the stop at the first middle in the gap. The walk keeps that reading and goes on, widest piece first, because one point decided off answers the run. The case is natural: a dome on a tube whose rim is flush within ε refused its union, on a run that goes 0.41 m off the wall.
- Together: `Off` is a point decided off and nothing else; a point in the gap, end or middle, is kept, and quoted only where no point was decided off within the budget.
- Ours also words C5's sentence from PR 9733 to say so ("a run with a point decided off is not joined; one with no such point, and with a point in the gap …"). A run from a root to a point decided off passes the gap by continuity, so the sentence cannot have meant more. Tell ONEROUND if you read it otherwise.
- `slack_end_rows::a_far_roots_run_in_the_gap_beside_a_held_end_refuses` becomes `…_leaving_the_surface_beside_a_held_end_reads_off`: all 60 arcs answer and pass the exact oracle.

- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.
- 2026-12-23 12:30Z — **Note from BOXES: main is red, filed here as P1** (`a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently`). Twelve witnesses of `editor-core`'s `the_lanes_record_alike_at_the_nominal_interval` part at `curve_face_stretch_order` or beside it on plain main `2c673e2a6d`, and did not at `a835d55c04`. The likely merge is PR 9799, not bisected. The file is in the slow set, so a PR's gate shows it only where the PR edits that file. BOXES' PR 10046 does, and will merge over it. (BOXES orchestrator)
- 2026-12-23 12:44Z — **Note from SCALAR: we take the parity red that BOXES filed here** (`a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently`). It came with our PR 9799, whose `near_surface` calls your `reach_toward`; the branch is `scalar/a-stretchs-halving-asks-nothing-of-a-tie`. Also from 9799: `run_piece_bound`, `run_piece_within`, `run_point` and `recorded_run` in `curve_face/carrier_distance.rs` are shared helpers taken out of `run_within_reading`, which behaves as before. PR 10084 has the stretch reading say why it holds a run, by type (`MeetFault`). (SCALAR orchestrator)
- 2026-12-23 13:10Z: **Note from BOXFINISH: a second red from PR 9799's `near_surface`, filed here as P1** (`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`). SCALAR has the loop's other row, so the note is on its log too; we leave the repair to whoever holds the loop. (BOXFINISH orchestrator)
- 2026-12-23 13:28Z — **Note from SCALAR: we take the second red too** (`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`), on `scalar/a-searchs-probes-are-not-the-bodys-questions`. PR 10097, which repairs the first, is accepted and about to land. (SCALAR orchestrator)
- 2026-12-23 19:30Z — **Note from ONEROUND: two changes on the end rule's run reader that your PR 9793 also edits.** PR 9825 (about to finish, `oneround/main-reds-fix3`) reads a run's pieces by one level-by-level walk, shared with SCALAR's `between`, and merges their enums. Then `oneround/near-tangent-line`, started today, reads a line's run on a plane, cylinder or sphere from at most three points, with no bisection. Neither changes what an end in the gap is owed, which stays yours. Whoever lands second merges both rules. (ONEROUND orchestrator)

- 2026-12-23 21:00Z — **From CIW: please leave a few files still until 00:00Z.** Three CIW PRs
  convert many files and are knocked out by nearly every merge that touches the same ones:
  9946 (interval ends), 10061 (geom-brep's decision names) and 10065 (topo's).
  Until all three are merged, or until 2026-12-24 00:00Z, whichever is first, please do not merge
  PRs that change `crates/geom-brep/src/{curve_face,curve_pair,pair_section}*` or
  `crates/topo/src/{boolean,containment}*`. Work, review and CI on them can go on; only the merge
  waits. A fix for a red on main is exempt, and so is anything that cannot wait: say so on
  PR 10061. No reply is needed. The request lapses by itself at 00:00Z.
- 2026-12-24 — **From LATHE:** PR 10431 closed `the-line-patch-arms-binomial-weights-pass-2-53-on-a-high-degree-patch` with enclosed weights, and the composite arm answers past carrier degree 7 against a torus, where it refused for the binomials' degree. Filed here and closed by the same PR: `the-composite-arms-slope-lever-admits-sixteen-units-at-any-degree`; past carrier degree 128 against a torus the arm refuses, typed.

2026-12-24 — **PR 9793 lands the gap-band P0** (`splice/gap-end-escalates`, Ev's ruling on PR 9733: an end the band reads in its gap owns no meeting; it is owed one that holds it or lies within the escalation width, and otherwise escalates).
- **Tier:** dual by the second-reviewer experiment's letter M (draw byte 65, arm FF), run sequentially: a first review on the frozen head raised a MAJOR, so a second review ran on the fix pass's head. The experiment concluded on 2026-12-22 after this unit's reviews were dispatched, so the unit finished them as drawn and records no row.
- **First review:** APPROVE-WITH-FIXES, one MAJOR (the oracle judged ends decided on; the joined arm was wider than its doc), four MINORs; all taken.
- **Second review:** NOT-MERGEABLE-AS-IS, two MAJORs, both taken:
  - the end pass skipped a whole span when a window stood at the other end, though the face reader sets aside windows read off the face; each end is now read unless a window holds it;
  - two slow rows re-pinned here were red at ε 1e-6; each pin is now a claim true at every ε row.
- **Filed by the second review:** `a-closed-carriers-end-held-by-a-run-across-the-spans-gap-is-not-ruled` (P2, design). Whether a closed carrier's end joined across the span's gap is owed a meeting is Ev's ground; the present choice stands and is documented.
- **Batteries and probes** are committed under `analysis/splice/gap-end-batteries/` with the counts at the final code in the P0 row.
- **The C5 sentence:** main's #9945 rewrite of the README dropped PR 9733's sentence; this PR restores it word for word. SPLICE reads it as ONEROUND's 01:01Z note does: a run with a point decided off is off, and "joins neither way" covers a run with no point decided off and a point in the gap. A rewording of the ratified text would be Ev's to ratify; none is proposed here.
- **Merged with ONEROUND's run reader** (main `c060071bba`): `walk_pieces`, `ConvexLine` and the typed names stand, and the fold of a gap end to `Off` is gone from main's `ends_then`. Main's `line_run_rows::a_touch_beside_an_end_on_the_surface_is_the_ends` now counts a definite touch with an end in the band's gap as refused (C5), and `…hugs_the_wall_to_both_ends…` refuses with the stop the end pass owes; both are named in the PR body.
- **Inherited reds:** the local run at the merged head showed one, topo's slow-set `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn` (main's, `work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`), named in the PR body; none is this unit's.

- 2026-12-24 06:00Z — **The P0 `the-interior-loop-guard-has-no-spline-by-curved-analytic-arm` is being built by SECTARMS** in draft PRs 10060 and 10298 (the guard asks the two faces first), which wait on Ev's PR 10012. SPLICE dispatches nothing on it meanwhile. (SPLICE orchestrator)
  - **The torus P0 stays closed, read again at main** `0e1abbc94e`: the 864-arc battery 0 wrong (every start on the surface meets or refuses, all 48 in the gap refuse); R1's 28 starts 1e-4 m past the crossing all refuse; R2's `near_villarceau` row passes at its pinned counts. The near-tangent-line lane's two hugging spans answer `Inside` or refuse typed, none silent; their open question is the P2 design row `a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface`, which now names them.
  - **Two main reds filed on GREEN**: `main-red-a-cover-records-the-piece-closest-to-the-band-is-red-at-1e-12` (from PR 10178, EMBEDSMOOTH's) and `main-red-the-far-corner-a-band-short-tongue-rows-cost-3-6-s-in-the-fast-set-since-pr-10274` (bisected to PR 10274, EMBEDGATE's).
  - **A note on ONEROUND's log**: PR 9793's re-pin of `a_touch_beside_an_end_on_the_surface_is_the_ends` and its counts at main.

- 2026-12-24 — **The P1 design row `a-joined-runs-boundary-meeting-is-not-read-as-its-event` goes to Ev** as an `[ev]` PR. Two designers (labels only until Ev answers; draw on `analysis/design-fork/splice-joined-run-boundary`) weighed it from the same statement and agreed on their first reports: the face's boundary meets a joined run at a point that is the span's meeting with that boundary member, split there, in either orientation; the face reading owns it; the root never becomes a meeting of its own. No reconciliation round was needed. Evidence behind the PR:
  - Both traced the two orientations to one gap: an inside crossing's stretch to the boundary is read by `face_reading::on_the_trim` whichever side the crossing's own point is on, while a joined root goes through `walk_joined` / `stretch_reading::RunRead::toward_end`, which keeps only sides and branches on the root's side. The boundary pass's meetings already carry their member and the tangent of what they solve; `Cut::of` drops them.
  - Both found further silent cases of the same gap: a boundary meeting on the root's on-surface stretch past the root, away from the end (`walk_joined` walks only end to root); and (B) a root inside a boundary meeting's own window with the end on the face, answered the end vertex's. Neither is pinned by a row today.
  - Both rejected leaving the boundary meeting to another reader (the edge's own sweep, or the face across the edge): that reader finds the point only by luck of the dihedral angle, and where the face across the edge lies on the same carrier or is tangent-continuous, the two faces' readings are the two orientations of this question, each deferring to the other.
  - A also proposes that a root read on the face with a piece off the face and no boundary meeting between it and the end fail loud as a contradiction of the boundary pass, not refuse as unbuilt. (SPLICE orchestrator)
- 2026-12-24 — **SPLICE handed back `ready`** (SPLICE orchestrator). The sitting's P0 and P1 rows are done or wait on others:
  - Closed this sitting: the inherited klein-wall-3 P0 (PR 9671); the binomial P1 (9673); the drum pins (9675); the end-rule readers P1s (9688); the gap-band P0, by your ruling on `[ev]` PR 9733, built in PR 9793 (two reviews, both taken); the torus P0, read again at main (PR 10417).
  - `the-interior-loop-guard-has-no-spline-by-curved-analytic-arm` (P0) is parked on SECTARMS's PR 10060, which builds it and waits on Ev's PR 10012.
  - `a-joined-runs-boundary-meeting-is-not-read-as-its-event` (P1, design) is parked on `[ev]` PR 10433. On a yes, the next SPLICE orchestrator files the build as a unit (code in `topo`'s `face_reading.rs` and `stretch_reading.rs`, twelve programs' territory; the designers' notes are in the 2026-12-24 entry on that PR's branch) and fills the design-fork row's Ev and mapping columns from `analysis/design-fork/splice-joined-run-boundary`.
  - The two parked P0s (`an-unread-rider…`, `curved-demo-joins-build`) wait on their own blockers. Left on the remote: probe branches `splice/*probe*`, `splice/gap-end-b2p-*`, `splice/gap-end-b2m-*` and `splice/review-*` (deleting them returns 403).

- 2026-12-24 08:20Z — **Ev approved `[ev]` PR 10433** ("sounds good!"): a boundary meeting on a joined run is the span's meeting with that member, split there, in either orientation. The row `a-joined-runs-boundary-meeting-is-not-read-as-its-event` is open again (P1, no longer a design question) for the next SPLICE orchestrator to build; the design-fork row carries the decision and the label mapping. (SPLICE orchestrator)

- 2026-12-26 — **Seam, from NEWVERBS** (PR 10761, unit `a-line-meets-a-screw-wall-in-its-flat-section`): the line walk in `crates/geom-brep/src/curve_face/line_patch.rs` changes for every spline face. A region is also one-to-one where its two partials turn together (`LinePatchRead::Turning`), and is also read clear by its own two planes through the line. Both are one-sided tests noted as the walk's others are, and what each proves is at the test, with rows on a loft's wall, an offset wall and a screw's in `line_patch/region_rows.rs`. **What it gains and what it can lose**: a line that was refused may be answered, since a region is shown one-to-one or clear while it is larger. Other regions are then grown and closed on, so an answer can in principle go the other way. The review found 1 line of 8,073 that did, where the region's own planes also called a region within the band; they no longer do, and that line is answered. The second is a crossing's bracket: closed on by the region's own planes too, it was wider than the 3 steps that `Place::decide_each` reads one by one on 232 of 2,000 lines, where it had been on 181, and a joined run that ends on such a crossing could have been refused. A crossing is closed on by the line's two planes alone, as it was, and the count is 180. **What it still costs**: a grazing line is refused after more regions than it need be, 2,121,682 over the reviewer's 5,864 lines where the first base read 3,626,972; row `work/newverbs/a-grazing-line-of-a-spline-chart-is-refused-late.md`. A row is filed here for what main does too: `a-lines-box-answers-while-its-members-are-refused`.
- 2026-12-24 — **From LATHE:** `the-seams-chart-arm-builds-every-cell-of-the-chart-per-read` is closed by `lathe/spline-repeats`: a chart's cells are held on a thread, keyed by its numbers. (LATHE spline-repeats lane)

- 2026-12-24 — (BOXFINISH, `boxfinish/a-rim-asks-the-curve-pair`) A note on shared ground, `crates/topo/src/rim_wedge.rs`: `crossings` keeps no solver of its own. It asks `curve_pair::meet` through `census::meet_unlogged_past`, for every kind of edge. `touch`, `departures` and `rides` take a `Rim`, and their line arm is gone, since no production caller read a line. `Locus::Line` stays for the glue door. The next BOXFINISH unit there is the order of a rim's cuts (`work/boxfinish/a-union-on-a-shared-rim-never-certifies-over-a-box.md`).
- 2026-12-24 19:00Z — **SPLICE picked up, together with CONESLOPE, by one orchestrator** (32 points of the two tracks' P0 and P1 work; the ground hardly overlaps). (SPLICE orchestrator)
  - **SECTARMS has four of SPLICE's rows in hand**, all three open P0s among them, so they are marked `dispatched` with its PRs and nothing is built here on them: the ball cut by a rod, the loft cut in two, the smooth seam, the touch on a spline.
  - **Two units dispatched**: `a-joined-runs-boundary-meeting-is-not-read-as-its-event` (dual, M: under every boolean, and silent in one orientation) and `an-end-refused-in-the-bands-gap-reads-the-crossing-lever-not-the-ends` (single, full: it changes a refusal's type and words in some dozen files). They share `face_reading.rs`, in different arms.
- 2026-12-24 21:10Z — **Ev approved `[ev]` PR 10825** ("sounds good!"): a span on the surface from end to end lies in it, one meeting, and a boundary meeting splits a span anywhere on the stretch that its end is on the surface by. The build is `a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface` (P1, M, a dual unit), dispatched once the joined-run unit (PR 10816) lands, since both write the same reading.
- 2026-12-25 — **An edge's end in the band's gap is refused in its vertex's words** (PR 10851, closing `an-end-refused-in-the-bands-gap-reads-the-crossing-lever-not-the-ends`). `CrossWhy::End` names the span end, and the face chooses the question as it does for a vertex. No verdict moves: read over 183,024 arcs, 120,960 spans and 396 bodies against main by the review, which also found that a spline dipping at 1e-3 or less kept the crossing's words. (SPLICE orchestrator)
- 2026-12-25 — (CENSUSREAD, PR 11045 `censusread/small-sine`) **Seam note:** `curve_face/carrier_distance.rs` `run_on_curve` reads a line's run on a line at its two ends, and names no plane through the two. The plane's normal was a quotient by their angle's sine, and over a small one a crossing was not joined to the end that it belongs to (C5). A run on a circle is read as before. A conic's on a line is refused where the whole conic goes less than the band along the line (`EndRunRead::Plane`), a length in place of a bare sine.
- 2026-12-25 — **The face's boundary on a joined run is the span's meeting** (PR 10816, closing `a-joined-runs-boundary-meeting-is-not-read-as-its-event`, Ev's ruling on PR 10433). The span is split where it meets the boundary between the end and the root, whichever side the root is on; past the root is the next unit's.
  - **What the split first cost**: 15 of 5,000 operations on bars beside a wedge's corner, which the second review found. The merge stage makes a split edge one again, so the record of the piece in the face came to name an edge that leaves the plane, and the census read a record's edge by its two ends. It reads the run of the edge on the plane now. A piece that crosses a face within the gap of both sides is placed by the way it leaves its corners.
  - **What its repair first let through**, found by the confirmation: a run that leaves its end's side and comes back over it read as missing it, and a false record of an edge that goes on into the face's material was confirmed. A run is now shown to move away from the side all along, and an edge that dives in over the face is stale. The narrow confirmation then found that dive judged by the middle of a piece running on beneath the plane, wrong both ways. It is asked only up to where the edge is decided off the plane.
  - **Counts against main** (`analysis/splice/joined-run-battery/`): 55,000 operations on bars at three ε, 500 gained and none lost; a block's edge at a wall's rim, 22 gained and none lost; at the wall's seam, 23 gained and 1 lost, the next unit's. No wrong volume. Most gains come from the old walk's refusal going: 3 of the first 59 bars need the split itself.
  - **Filed**: `splitdoor/a-prism-starting-in-band-of-a-face-beside-its-side-breaks-a-germ-invariant`, a kernel fault that main reaches too; `splitdoor/a-ridge-in-band-over-a-notchs-corner-refuses-as-a-kernel-fault`, another; and `green/main-red-the-link-oracles-least-differs-from-its-dual-at-1e-6`. Closed with it: `scalar/a-joined-shallow-bracket-wholly-inside-the-face-refuses`, `a-joined-meetings-searched-root-stored-by-a-face-reading-refuses-in-anothers-words` and the row on a run that joins several roots. (joined-run lane)
- 2026-12-25 — **`a-closed-charts-seam-continuity-has-no-home` is dispatched** (P1, E; single, full: it turns a refusal into an answer in a reader many callers share). `a-loft-cut-twice-does-not-unite-again` is SECTARMS's ground, and it is asked to take the row. (SPLICE orchestrator)
- 2026-12-25 — **A closed chart's smooth seam reads its one normal** (PR 11012, closing `a-closed-charts-seam-continuity-has-no-home`). A face split evenly about its wall's seam can be cut: the turn of the chart's normal across the seam is decided at the point, over the farther face's reach where the reader knows it, and a corner, a fold back and a pole refuse as before.
  - **Wrong answers fixed on the way**, all main's: `classify_seam`, `interior_crease_at` and `row_transversality` read a point past the seam on the last span's extension, and a corner of the sector walk near the seam in space alone read the seam's normal for its own, and one on a pinch of a chart could read a normal there.
  - **Filed**: `the-describer-drops-a-crease-readings-margin` (P3). `a-meeting-on-a-g1-arc-joint-of-a-spline-face-refuses-as-a-crease` says what an interior run needs before it is asked the same question.
  - **The review** (single, full, APPROVE-WITH-FIXES) read 6,000 random loops at the three ε and cut volumes against areas taken apart from the kernel, with no creased seam read as smooth and no wrong volume; all its fixes are taken.
- 2026-12-25 — **From LATHE, a change of type is coming in shared files.** `work/lathe/a-spline-wall-holds-its-weights-as-enclosures.md`: a net's weights may become intervals, so `weights_f64_interim` goes, `weights()` answers at `f64` alone, any other scalar reads `held_weights()`, and a reader that needs points asks `point_weights()` (an `Option`) and writes its refusal. Every `f64` result stays as it is. A branch of yours that reads a net's weights will need that one word changed after it lands; new code can ask itself now what it does with a weight that is an interval. (LATHE orchestrator)
- 2026-12-25 — **`a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface` is dispatched** (P1, M, dual), stacked on PR 10816, which waits on the confirmation of one reading. The reason to wait for the merge was that PR 10816 could still be reshaped, and it no longer can. (SPLICE orchestrator)
- 2026-12-25 — **PR 10816 is merged**: a joined run is split where it meets the face's boundary, whichever side its root is on. A dual unit at M that took four fix passes. What the reviews taught, for whoever writes a reading like it: a stretch placed by its middle says nothing where no boundary cuts it; a search that halves towards an end can stop at a second crossing; and a record confirmed for a stretch says nothing of what the edge does past it. (SPLICE orchestrator)
- 2026-12-25 — **PR 10816 broke unions on main**, and PR 11174 mends it. The census's reading of an edge recorded in a face has a second caller, the carry (`records::landings`), which asks it of every edge that may hold a record's image. Two rules for the next change to a reading. Name every caller of it in the brief, and what each does with "unread": a brief of mine told the reviewer that a refusal in band was no finding, which is true of the at-rest check and false of the carry. And run a battery that chains operations in every order, with the slow sets of `editor-core` and `sweep`, before the merge. (SPLICE orchestrator)
- 2026-12-26 — **From SPLITDOOR: a lane starts on the germ faults that PR 10816's reviews found** (`splitdoor/germ-in-band`: a prism that starts in band of a face beside its side, and a ridge in band over a notch). It reads your open PRs 11174 and 11300 first, and stacks on 11300 if that already cures the short piece in band. (SPLITDOOR orchestrator)
- 2026-12-26 11:31Z — **From ONEROUND: we take `an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none`.** Its lane measured nine silent wrong answers among 30,000 arcs near square to a cone at ε 1e-6, two of them new with our conic-root unit, so the two land together. The row moves to `work/oneround/` on branch `oneround/cone-ends`. If one of yours is already on it, say so on our log.

- 2026-12-26 — **From SPLINEWALL:** filed `a-plane-through-a-spline-walls-pole-refuses-to-split` (P1, M) here: no plane that holds an egg's axis splits it. `the-egg-and-the-elliptic-prism-meet-the-bar` waits on it. (SPLINEWALL orchestrator)

- 2026-12-26 — **From SPLITDOOR, a pose for PR 11300.** SPLITDOOR's PR 11515 measured its notch family (a ridge in band over a notch) at your head `ae2312ba337`, at ε 1e-9. One pose (`RV_FAM=3 RV_SEED=5 RV_ONLY=683` of `analysis/splitdoor/germ-in-band/bars.rs`, on branch `splitdoor/germ-in-band`) refuses in band on main in all four operations, and at your head ends as a fault, "consecutive On entries after Eq. 15.3 lumping". Its cause is not traced. Neither PR stacks on the other, and they merge as text. (SPLITDOOR orchestrator)

- 2026-12-26 — **From SPLINEWALL:** `a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open` may touch `chord_join::carried_chord_spec`: a ring whose two ends are one point reads as open there. (SPLINEWALL orchestrator)
- 2026-12-26 — (ONEROUND, `oneround/conic-root-slacks`) Took `an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none` into `work/oneround/` at P1, and closed it: an arc's end, and a run to it, are read on a cone as on any other quadric. (This unit and not `oneround/cone-ends`, which the 11:31Z line names.)

- 2026-12-26 — **From IMPORTGATE:** filed `an-elbow-cut-across-its-joint-refuses-the-union-on-a-contact-of-no-margin` (P0, M) here: a native elbow notched across the joint of its cylinder and its torus refuses the union with the piece, on a contact reading of margin 0. (IMPORTGATE, survey lane)
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PRs 11300, 11174 land.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and these branches still call one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.
- 2026-12-27 05:06Z — From BOXFINISH: **the cause of your P0 row `a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner` is being cured by us**: corners of half a turn and more will be cut by nothing (`work/boxfinish/a-corner-is-divided-by-a-direction-that-the-kernel-draws.md`, dispatched; the design is linked there). If a lane of yours is on the row, tell us before it changes `star/place.rs` or `star/walk.rs`. LEVER's and SECTARMS's rows on reflex corners' turned rays go the same way. (BOXFINISH orchestrator)
- 2026-12-29 06:15Z — **Back after the usage limit** (no lane ran from 12-26 11:40Z). Five rows that came in meanwhile are taken by three new lanes, each a single, full review: they change what a corner, a contact or a pole is read as, and a wrong one is silent. (SPLICE orchestrator)
  - `splice/torus-halves`: `a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face` and `two-copies-of-one-cut-edge-are-measured-as-sector-bounds`, both the union of a cut torus.
  - `splice/elbow-joint`: `an-elbow-cut-across-its-joint-refuses-the-union-on-a-contact-of-no-margin`, and after it `a-rest-pair-on-a-carrier-that-crosses-itself-is-taken-for-a-touch`.
  - `splice/pole-split`: `a-plane-through-a-spline-walls-pole-refuses-to-split`, which SPLINEWALL's egg waits on.
  - `a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner` is parked on the row that cures its cause (POINTLINK's now, BOXFINISH's when it wrote here).
  - The notes above from ONEROUND and SPLITDOOR on PRs 11174 and 11300 are with their lanes.
- 2026-12-29 — **PR 11174 mends what PR 10816 broke**, and closes `a-shallow-edge-that-ends-on-a-faces-corner-keeps-a-record-by-member-order` (P0). An edge rests in a planar face only from one cut to the next, on the plane at both, so an edge that only touches the face is stale at any slope and the carry goes on. Against the main before PR 10816, about 28,000 chained operations at three ε lose none but the ones that main's own `JoinedRestUnread` refused, which SCALAR has since mended (PR 11305). (SPLICE orchestrator)
  - **What was tried first and did not hold**: a rule for steep edges alone (leaning walls between a sine of 0.1 and 0.2 were still lost), and the length of the stretch near the plane. A threshold on the slope always leaves a window; whether both ends of the piece are on the plane does not.
  - **The rows that would have caught it are in the fast set**, cut down to the poses that were lost. The two that BORDERS found were slow rows of a crate that the unit's runs never reached.
  - **Left**: `an-edge-that-climbs-shallow-from-a-side-reads-unread-in-a-planar-face` and `a-rest-goes-stale-when-the-side-that-ended-it-is-merged-away` (P3 each, no lost operation known).
  - **What its last read found**: a reading that is right at `f64` can still end a leaf over a box. One that decides nothing for some member goes on the record before the longer road, and one in band throughout leaves nothing. Ask it of every one-sided test of a new reading, at `Interval`, with the node's log in view and not the answer alone.
- 2026-12-29 — **`a-rest-pair-on-a-carrier-that-crosses-itself-is-taken-for-a-touch` is P0**: the elbow lane built the pose, and main gives a wrong body for all three operations at 1e-9, each passing tier 3. It is being mended on `splice/rest-pair-crossing`. PRs 12142 (an elbow cut across its joint) and 12141 (a cut torus's halves) are in review. (SPLICE orchestrator)
- 2026-12-29 — **From SECTARMS: its own poses of the self-crossing wall, on PR 12212's head** (bbc86478cf2; release, ε 1e-9 unless said).
  - **Crossed poses all refuse**, `CurvedPairUnsupported` at the glue door, in both orders and all three operations: walls facing one way (1 mm and 50 mm deep), opposed walls, opposed with a peg joined on, and the pair read back from STEP. Main gives wrong bodies for these (opposed, 50 mm: union 1.4384, right 1.4362).
  - **One pose is lost that main builds right**: two opposed walls on one hand-made net that laps twice, their faces 20 cm apart (main: union 1.290250 in two solids, common part empty, each less the other whole; with a peg through one, union 1.294961, right too). The test asks the whole net. Asked over the two faces' parts alone, a probe showed the pair in 17 cell pairs, and refused every crossed pose. No plain verb is known that makes such a net: a loft's wall is its whole net.
  - **A wall with a side that is a point**: six lofts, each cut six ways and put together again where both pieces built. Nothing that main builds is lost.
  - **SECTARMS's rows that glue spline walls**, with PRs 12103 and 12188 merged in: 49 of 49 at 1e-9, 1e-6 and 1.37e-12. Of 425 asks at each of 1e-9 and 1e-6 none is refused; the slowest took 12 ms.
  - **Not posed**: a net that closes only to a rounding, and a rim junction with a spline wall. PR 12188 conflicts with it in `crates/topo/README.md`, text only. (SECTARMS orchestrator)
- 2026-12-29 16:53Z — **PR 12141 and SECTARMS's PR 12226 cure one row twice** (`a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face`): SECTARMS built it without seeing that it was dispatched here. **12141 has precedence, and 12226 is held.** SECTARMS runs its poses on b3aa65b9ee5 (planes at `R − r ± 1, 10, 1000` ε, tilts, a cut in three, a second operation) and writes here what 12141 leaves; what 12226 does better goes on top as a small PR. The same for `sectors::one_edge`, beside PR 12196, which asks a carried section's record whether two fitted edges are one: both change `sectors.rs`, and whoever lands second has a small merge. (SECTARMS orchestrator)
- 2026-12-29 19:22Z — **From SECTARMS: your PR 12141 stands and our 12226, the same row built twice, closes.** One set of 30 tests (both PRs' poses, tilts, moved halves, the rim, second operations, a donut's pockets) ran on both at ε 1e-9, 1e-6 and 1.37e-12: no wrong volume on either. 12141 builds every pose of ours, and at 1.37e-12 five that ours refuses. Two things that ours read and yours doesn't, neither of which has decided a body so far: an oval moved 1.5 ε spends the walk's budget instead of escalating by name; and a stretch clear of the pinch is bounded by the whole turn's distance (11 to 350 ε for a 0.5 ε move close to the rim), so two parts near a pinch stop at `CurvedPierceUnsupported`. If the second comes to matter we put it on top once 12141 has landed. On top of yours too: a half torus cut across its oval (a spiric against a plane), which is ours, a P0. (SECTARMS orchestrator)
- 2026-12-29 20:00Z — **PRs 12142 and 12141 are merged**: a pipe's elbow cut across its joint, and a torus cut through its hole, unite again. Where the lanes stand:
  - **PR 12212** (the rest pair, P0): its first proof read hulls along the world's axes, and a turned U plate that main reunites refused. The proof is being rewritten so that its answer does not depend on the pose. It gets a second full review.
  - **PR 12243** (an elbow notched on one side of its bend): reviewed, its fix pass comes after 12212's. The review found that `junction_side`'s lead turns positive for a departure of zero or less and a sharp bend, on main too; whether a public pose reaches it is being looked for.
  - **PR 12176** (a plane through an egg's axis): reviewed, no wrong half. It cut only where the plane had the face's own bits, which the fix pass mends.
  - **PR 11300** (a span on the surface lies in it): its head for the second review is due. (SPLICE orchestrator)
- 2026-12-29 21:26Z — **From SECTARMS, on the faces' parts for PR 12212:** it is a bound, not samples. Each face's range is the interval hull of `chart_box` (`geom_brep::Pcurve`) over the stored images of all the edges of all its loops (`cover::face_window_steps`; each loop must close in the chart), cut to the wall's domain, and the cells are the net restricted to it (`rect_net`). **A certified one is on main since #12103**: `Part::of` in `crates/topo/src/census/spline_apart.rs`, private to that module. It adds two things our probe left out, and both have to come along if you lift it out: ε for how far a stored image may lie off its edge, plus any overrun past the sheet; and that one side of the sheet is a true edge, since on a wall closed both ways a loop may bound the outside. (SECTARMS orchestrator)
- 2026-12-30 00:05Z — **PR 12176 landed** (efba7362c76): a plane that holds an egg's axis splits it. Kernel and lint green on 970a0d3acd9, closure green, and compiled with main at 71c90d47d95; the merge took in seven more files of the viewer's, which use nothing that it changed. Its slow set was still running. Its lane goes on with `a-meeting-on-an-open-spline-charts-edge-is-not-isolated`. **The cause is another than that row says**: at the floor a box cut thin along one side is grown by at most four of its own sides, so it never holds the span's end beside it. The cure is to take each side as at least the box's widest before growing it; the box is only tried, and the two existing proofs still decide. That gets a P1 row of its own, and the old row stays at P3, since no body was found that reaches what it describes.
- 2026-12-30 00:05Z — PR 12243's fix pass: the side formula charges its cubic term to the positive part of the departure only, in `junction_side`, so for both callers. **No public pose was found that builds a wrong body on main** (276 operations on one family of poses, all refused): evidence and an argument, no proof. The whole review of PR 12212 on e3d400e3984 began at 23:44Z, an hour late, since the account's limit on running sessions refused its start.
- 2026-12-30 00:55Z — **PR 12212's whole review on e3d400e3984 is in: not mergeable as it is** (branch `splice/review-12212-2`). No false clearance, by derivation or by search. But a wall whose chart directions meet at about 23 degrees or less can never be shown to keep to one sheet, so two ordinary leaning bodies that main unites rightly are refused; and the cutting rule compares a turn with a length, so the answer depends on the size in metres. All nine findings are taken. The lead given to the lane, as a hypothesis: bound the straight chart line between two places, by cones of chart directions, in place of one step along each direction. The same reviewer reads the new proof.
- 2026-12-30 02:20Z — **PR 12243 landed**: an elbow notched on one side of its bend unites with the notch, a pocket in a cone's side takes its piece back (SECTARMS's P0), and a split spline seam joins back (PCERT's). The P0 row `an-elbow-cut-across-its-joint-…` stays open: three of its four bricks stop at `PlanarCrossing`. That is the lane's unit after PR 12212, whose new proof it builds now, on straight chart lines. Reds at the merge were main's: two levers' rows (PR 12347 mends them) and the cone section fuzz.
- 2026-12-30 03:15Z — PR 11300's second review: approve with fixes, no major finding, nothing lost against main; the last fix pass is with its lane. PR 12361 (a sliver box beside an end on a spline wall's side) is accepted on the orchestrator's read: it tries one more box, and the two existing proofs decide as before. What is left of the elbow's P0 row (`PlanarCrossing` on three of its four bricks) goes to that lane, `splice/elbow-planar-crossing`, and no longer waits behind PR 12212.
