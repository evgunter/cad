---
id: blend-size-gate-unmetered-under-epsilon
kind: issue
title: blend size gate: a positive size under the band's zero still reaches a false-fact refusal at both doors
status: closed
opened: 2026-09-04
priority: P1
cost: M
closed: 2026-12-09
pr: 8815
branch: verdict/blend-size-gate
---

Both blend doors share `request_size`
(`crates/sweep/src/blend/build.rs`), which mints the size through the
one mint (`geom_core::Size::given`) and decides nothing on a band: a
size is positive, bounded and a number. The band's zero is `1e-9`, so
every size in `(0, 1e-9]` — positive, but
indistinguishable from zero to the tolerance the rest of the request is
judged by — passes the gate and reaches the battery.

What the caller then reads is the refusal the gate exists to prevent.
At `r = 1e-12` on a cube:

- **fillet** — predicate 1's margin is `radius - radius²/arm`, written
  so a plane's unbounded lever arm saturates it at `radius`
  (`crates/sweep/src/blend/battery.rs:355-357`). At `1e-12` that margin
  classifies `Zero`, and the consumer reads "radius 1e-12 m exceeds the
  curvature headroom of [a plane] — reduce the fillet radius": false in
  both halves, and a recourse with nowhere useful to go.
- **chamfer** — `fillet3_corner_independence`'s `|det(n1,n2,n3)|·d` is
  levered by `d` itself, so the consumer reads
  `UnsupportedCorner { corner: DependentNormals }` about a cube corner
  whose normals are exactly orthonormal.

That is the same levering `BlendError::Size`'s own doc
(`crates/sweep/src/blend/mod.rs`) says the door check prevents — "a
false fact about the BODY is worse than no diagnosis". The gate keeps
that promise at zero and below, and does not keep it just above zero.

**The blend's is the one unmetered spelling of three.** The other size
doors in the kernel decide their positivity against the band:

- `shell` — `decide("shell_thickness", Margin::of(thickness), band)`
  (`crates/topo/src/shell.rs`, after the thickness's own mint),
  refusing `ShellError::Thickness` on anything not `Sign::Positive`;
- `revolve::tube` — `decide("tube_wall", Margin::of(wall), band)`
  (`crates/sweep/src/revolve/tube.rs:373-379`), refusing
  `TubeError::NonpositiveWall { eps }` and naming the eps it judged by.

**The decision is this unit's, not the gate's.** Two shapes, and they
differ in what they promise rather than only in code:

1. **Meter the size against the band**, as shell and tube do — the size
   becomes a two-tolerance question (a `Zero` classification refuses as
   invalid input, an escalation escalates), and the door's refusal
   (`BlendError::Size` or a sibling) carries the eps it judged by, the
   way `TubeError::NonpositiveWall` has one, so the refusal says what it
   judged by.
2. **Keep `> 0` and narrow the promise** — the gate's doc and the
   variant's doc stop claiming to prevent the levered false fact in
   general, and say plainly that they screen a size that is not
   positive at all; the sub-band case is then a known, stated gap in
   predicate 1's and corner-independence's own sentences, and the fix
   belongs to those sentences instead.

**The witness is committed and green.**
`crates/sweep/tests/review_fillet_e1_probes.rs::a_positive_size_under_epsilon_reads_a_false_fact_at_both_doors_today`
pins today's behaviour at `1e-12` as a characterization — fillet
`RadiusHeadroom` with the headroom sentence, chamfer
`DependentNormals` — and is the row that goes red whichever way this
unit decides.

Filed out of FILLET-E1's review round (PR 1743), which landed the
shared gate; the review's own probe row for this class was `#[ignore]`d
and has been converted to the characterization above rather than left
skipped.

## Pointer (FILLET sweep, 2026-09-06)

Former `refs` `fillet-nonpositive-radius-false-fact-refusal` named FILLET items now deleted with that program's directory: `fillet-nonpositive-radius-false-fact-refusal` — FILLET E1, closed (PR 1743). Recoverable at the sweep SHA in `docs/DOC-LEDGER.md` (sweep 7).

## Note (GERM `[sizes]` build spec, 2026-11-26)

the `[sizes]` build spec (`docs/GERM-SIZES-BUILD-SPEC.md`, deleted when its last stage merged; read it at `358240c112`) (ruled Q8) mints the blend corner torus
(`sweep/src/blend/open/planar.rs:430`) through `RingTorus::of` on the
run's band, and the corner spheres (`planar.rs:249`, `reach.rs:1780`)
through the radius witness's band mint. A positive blend size below the
band then refuses at the corner, after the battery has passed. That is
this row's question met at a new site; the spec adds no second decision
for it.

## Evidence (GERM `[sizes]` S7, PR 8230, 2026-12-04)

S7 replaced the gate with the door's mint (ruled Q1), which keeps the
gate's posture: no band. At `Interval` the mint admits an enclosure that
straddles zero, which the gate's `lo() > 0` refused. The fillet then
escalates at predicate 1, but a chamfer has no predicate 1, so its
straddling setback is named by whatever geometry reads it first, and
that reading blames the geometry for an undecided size (pinned in
`review_fillet_e1_probes::certified::a_straddling_setbacks_standings_today`):

- a cube's corner at `[−1e-3, 1e-3]`: `Escalated { CornerIndependence }`;
- the same corner at `[−1e-12, 1e-12]`: `UnbuiltEnd::DependentNormals`;
- a rod's closed rim, of one arc or three: `UnsupportedGeometry`
  ("a rim and its trim are not separated on their support");
- one arc of a three-arc rim: `UnbuiltEnd::Seam`;
- a smooth seam edge: the input returned, no band carved, as at any size.

A chamfer analogue of predicate 1 (the setback's sign decided on the
band, an escalation before the arms) would answer this row for the
chamfer, which is why S7 did not build it. The review of PR 8230
(both reviewers) asked for it as the preferred fix; whichever shape this
row takes, the chamfer's half is that decision.

## Decided (VERDICT orchestrator, 2026-12-09): meter the size at the door

Still true on main after GERM `[sizes]` S7 (PR 8230): `request_size`
is `Size::given` and decides nothing on a band, so a size in
`(0, ε]` — and at `Interval` a straddling setback — reaches the
battery and reads a false fact. GERM's spec left this row its
question. No ratified text governs a GIVEN size's band decision
(`[sizes]` governs the mint; the `BlendError::Size` "not a metered
predicate, deliberately" sentence is a FILLET-E1 code doc), so this is
the orchestrator's call, taken on the dominant argument: the blend door
is the one of three size doors that does not meter. `topo/src/shell.rs`
mints through `Size::given` and then decides `shell_thickness` on the
band (`ThicknessRefusal::{Size, Band}`), GERM's Q1 ruled that decision
"a band question", and `revolve/tube.rs` refuses
`NonpositiveWall { eps }`. Shape 1 above, on the shell pattern; the
chamfer straddle is the same decision and is not split out. Shape 2
(keep `> 0`, narrow the promise) leaves every predicate that quotes the
size owing its own sub-band analogue, which the S7 reviewers had
already started asking for.

## Closed

PR 8815 (VERDICT, 2026-12-09) took shape 1 on the shell pattern.
`request_size` mints through `Size::given`, then decides
`fillet3_size` (`BlendDecision::Size`) on the run's band. A size the
band decides zero refuses
`BlendError::Size { refusal: BlendSizeRefusal::Band(ClassifiedMargin) }`,
which carries the reading, the band and the predicate. A size in band,
or at `Interval` one straddling zero, escalates as
`BlendDecision::Size` over the chain. The chamfer's straddle is
therefore decided at the door with the fillet's.
`review_fillet_e1_probes` pins the new refusal at f64 and `Interval`,
across the five geometries the GERM note listed. The sweep's one
unmetered hit, the tube door's radii, is evidence on LATHE's
`a-tube-with-a-negative-major-radius-refuses-as-a-profile-across-its-axis`.

**The trade of deciding at the door.** Requests whose answer never
read the size's sign read `Size` now. At a straddle or a sub-band
size, main answered a smooth seam edge with the input returned, and
one arc of a three-arc rim with `UnbuiltEnd::Seam`, which it also
refuses at `0.1`, so that answer was true. At a sub-band size it
answered an empty edge list with the input returned. The door now
refuses or escalates `Size` in all three. That is the mint's own
precedent: a zero already refuses before the repeated-edge gate and
any geometry. `review_fillet_e1_probes::certified::answers_that_never_read_the_sizes_sign_read_size`
pins the three as rows.

**Fix pass (review of PR 8815).** The pncad-py prose row now iterates
`BlendDecision::ALL`, so it cannot miss a decision again (it had
missed `Size`). The straddle row's doc no longer says the seam edge
and the one arc blamed the geometry; those two moved to the new row
above. `blend_recourse_followability`'s sub-band row asserts each
size's own arm (decided zero refuses `BlendSizeRefusal::Band`, in
band escalates `BlendDecision::Size`). A mutant swapping the two arms
in `request_size` reds it. The `Band` refusal's text calls the blend
"the requested radius or setback" rather than "the band's", since
the same sentence quotes the ambiguity band.
PR 8814 merged first, so this branch carries what it owed. pncad's
`tests/all.rs` matches `BlendSizeRefusal::Band`, and `request_size`
builds its payload through `ClassifiedMargin::of`.
