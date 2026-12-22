---
id: declared-tangency-needs-the-registered-identity-door
kind: issue
title: a constructor-declared tangency (Fillet's carrier_line_circle) is a live consumer for the registered-identity door M10-8 left unbuilt
status: closed
opened: 2026-09-05
refs: [1828]
priority: P1
cost: H
closed: 2026-12-10
---

**Found by M10-8's R2 review, by execution**, on a document the unit
never built: a rounded-corner pad with a central bore, its four corner
arcs authored as `ProgramStep::Fillet(corner_r)` on one chain
(`crates/editor-core/tests/m10_8_r2_probes_interval.rs`, `pad`), the
corner and bore radii both distributed, the study measuring the web
from the bore wall to a corner wall and asserting a floor on it.

## What was measured (R2, M10-8's frozen head fe649cadf)

- The pad certifies whole only below **2.083e-6 of its study**, with
  the tier on or off (the atom algebra does not reach it).
- The first refusal beyond that ceiling is **`carrier_line_circle`**,
  enclosure `[-8.1e-5, 7.7e-5]` — the tangency between a straight leg's
  carrier and the fillet arc's circle.

## Why this is a consumer for M10-8's §3 door

`carrier_line_circle` is not a coincidence the interval channel has to
discover: it is a tangency the CONSTRUCTOR declares. The `Fillet(r)`
step builds the arc tangent to both legs by construction
(`crates/editor-core/src/program.rs:115`, `Fillet(Expr)`), so the
identity "this circle is tangent to that line" is guaranteed by the door
that made the geometry, and a symbolic tier that could be TOLD it
(`session.assert_equal(a, b)`, ERROR-DESIGN E12's provenance reserve —
the door M10-8's spec §3 describes) would discharge it without any
normal form reaching it.

M10-8 declined to build that door for want of a consumer ("machinery
for zero certificate content", E6): the three documents it measured
were bounded by the arc family's `sqrt` shapes, which rules A0/C reach.
This document is bounded by something those rules cannot reach — a
declared tangency — and is the consumer the door was waiting for.

## What is owed

- The registered-identity door in `geom_core::sym` (a session-level
  `assert_equal` that folds two DAG nodes into one indeterminate, with
  the provenance recorded in the receipt as its own count — neither
  `symbolic_zero` nor `sign_gated`), and the `Fillet` constructor
  registering its two tangencies through it.
- The pad's ceiling re-measured with the door open, and the R2 probe
  row `r2_end_to_end_rounded_pad_study` re-cut as its pin.

## Answered by M10-9 (2026-09-06), and half of it filed on

The door exists (`geom_core::sym::Sym::register_equal`, ERROR-DESIGN
E12's reserve, taken) with its own count and its own K token. The pad
was re-measured with it open:

- `carrier_line_circle` on the pad is **24 decisions at the nominal,
  all numeric, door open or shut** — the `Fillet` step's declared
  tangency is NOT discharged. The reason is a data-flow fact about the
  profile representation, not the tier's algebra: the emitted VERTEX is
  the constructor's own node, but the CENTRE the predicate asks about
  is re-derived by `build_seg` from `(a, b, bulge)` and the constructor
  does not hold the far endpoint that closed form needs. Filed as
  `work/blend/fillet-tangency-is-not-the-constructors-node`.
- The pad's whole-certifying ceiling is unmoved by the door at
  ε = 1e-6, 1e-9 and 1e-12 alike, and what bounds it at ceiling + δ is
  `carrier_matches_mapped_source`, not `carrier_line_circle` and not
  `line_span`. The staged-ceiling dial settles it directly: PASSING
  `carrier_line_circle` — measuring the pad as if the tangency were
  discharged — leaves the ceiling where it was. So the tangency is not
  what bounds this document either.
- What the door DOES discharge on the pad is the arc rim identity:
  `carrier_endpoint_start` 24 of 32 numeric decisions at the nominal,
  and `carrier_matches_mapped_source` 12 more.

This row stays open for the last bullet of its "what is owed" — the R2
probe row re-cut against the measured state above — and the door half
is done.

## Re-homed at M10's exit sweep (2026-09-13)

Here because it is the registered-identity door's live consumer, and the door is
this program's. The constructor change it waits on is BLEND's
`fillet-tangency-is-not-the-constructors-node`: until the joint classifier is handed
the Fillet step's own centre, there is nothing to register. Kept `open` rather than
`parked` — the dependency is stated here and in `work/sym/plan.md`'s door lane.

From `work/m10/` at M10's close (`docs/DOC-LEDGER.md` sweep 13; the walk and the directory are recoverable at the SHA it names). The id is unchanged.

## Parked (2026-10-02)

This row waits on ROUND's `fillet-tangency-is-not-the-constructors-node`:
the `Fillet` constructor cannot register the tangency it declares while
the fillet's centre is not the constructor's own node. When that row
closes, this one opens again. The look at the bracket's 28 starts here
(`the-brackets-fillet-decisions-owe-a-structural-look`, "Where the look
starts").


## Un-parked (2026-11-06, ROUND orchestrator)

Its blocker, `work/round/fillet-tangency-is-not-the-constructors-node`,
closed: PATHS 5a/5b made `Segment::Arc(Arc2)` carry the constructor's
carrier, so the centre `carrier_line_circle` reads is the constructor's
node, and the line×line fillet now registers its incoming tangency
(`path.rs`'s `register_incoming_tangency`). Not measured here: whether
the pad's `carrier_line_circle` decisions now discharge. Still owed on
this row: the arc-carrier fillets (`crates/profile/src/path/*`) register
no tangency at all.

## Closed (2026-12-10, DECIDE orchestrator): the premise is measured gone

Measured on hosted probe at main 47fbdfc848 (runs 48494990910 at
ε = 1e-6, 48494994978 at 1e-12; instrument on the unmerged probe branch
`decide/declared-tangency-probe`, head 1194289c83):

- The pad's `carrier_line_circle` is 16 symbolic / 16 numeric at the
  nominal, and every count in the split is identical door open or shut:
  what discharges, the tier's algebra discharges, and the line×line
  registration buys nothing here (as `m10_9_pins_interval` pins).
- The pad's whole-box ceiling (1.1137e3·ε) is bounded by `arc_span`;
  with it passed (8.33e3·ε), by `within_band_constant` and
  `collinear_overlap`. No tangency predicate appears at any stage, and
  the pad has no arc-carrier fillet, so there is nothing to re-cut as
  this row's pin.
- Three arc-carrier documents built for the purpose (run 48496631342:
  quarter, boss, lens) are bounded by `carrier_matches_mapped_source`
  and `pcurve_envelope`, never by a tangency predicate.

The arc-carrier fillets' unregistered tangency, and the data-flow
question building it would raise, are
`arc-carrier-fillets-register-no-tangency` (deferred under E6).
