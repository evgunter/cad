---
id: a-carried-line-contact-an-op-cuts-is-dropped
kind: issue
title: No witness shows that a union fold keeps the record of two members touching along a tangent curve when a third folds in after them
status: closed
opened: 2026-10-15
closed: 2026-12-24
priority: P2
cost: M
refs: [3955]
---

## What

Found by PR 5187's per-op tier 3′, in `crates/sweep/tests/a_pierce_held_in_a_curved_face.rs`, `a_plane_face_holding_the_pierce_over_a_cylinder_builds_in_every_op_and_order`. The row pins the finding, so a fix shows.

**The setup.**

- Two prisms touch along the line through (1.5, 1): the sector prism's edge lies in the triangle prism's side face.
- Their union carries its contact records (`contacts.carried()`) into an op against the lying cylinder, whose top that edge pierces.

**What happens.** The op builds sound: tier 3, closed-form volume, material. But tier 3′ finds `UnrecordedContact { contact: EdgeFaceOverlap, .. }` at (1.5, 1.0, 0.735), on the line between the two prisms, below the cylinder's top. It happens in:

- the intersection, either operand first;
- the pair less the cylinder;
- over both cylinder spans.

The union, and the cylinder less the pair, record it.

**Unmeasured:** whether the carried edge-face row is dropped by `ops::remap_carried` once the op cuts the edge at the cylinder's top (the family of `a-carried-row-whose-ends-split-into-null-edge-copies-is-dropped`), or never mapped at all.

## Merged in: `a-boolean-drops-its-operands-curve-and-patch-records` (2026-11-25)

Folded in at the CONTACTHOLD cleanup (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): the same mechanism, fixed by the same change. Its title was: A boolean drops its operands' curve and patch records: only vertex and edge granularity carries. Its body follows, headings demoted.

### What

Stage 4 F carries an operand's own records into every pair boolean and
every union fold step (`a-boolean-drops-its-operands-own-contact-records`,
closed). It carries the vertex and edge granularities alone:
`ContactRecords::carried()` (crates/topo/src/boolean/mod.rs:851) builds
`OperandRecords` from `vv`, the vertex-on-face rows, `ve` and `ee`, and
its doc says a face-granularity record "has no carried kind and stays
here". The op remaps only the curves its own reduction discovered
(crates/topo/src/boolean/ops.rs:3715).

So a curve or patch record an operand holds — a tangent
`CurveContact` a union's fold step k decided, or one a pair boolean's
operand carries — does not reach the result once that body re-enters an
op: after step k + 1 the union's records lack it.

Found by stage 4 F's review (M3). No witness is built yet: the corpus
scenes that passed 3′ on F's carry hold vertex and edge contacts only.

### Owed

- A witness: a union of three members where two touch along a tangent
  curve and the third folds in after them, and its 3′ verdict.
- The carried kinds for curve and patch records, under `remap_carried`'s
  drop rules (a curve record survives where its curve's entities do).

### 2026-10-11 — an edge-face span the op now mints, dropped on carry (FLUSH, PR 4737)

PR 4737 makes the boolean record a line edge's span in a plane face
(now the reduction sweep's `boolean::reduce::settle_in_plane`).
`ContactRecords::carried` drops that
record like any edge–face one, so the next op never sees it. The
review probe battery `sweep` `review_4737_span_probes::review_4737_span_battery`
(ignored, release) unites a triangle prism with a brick whose face
`y = 0.5` holds the prism's apex edge, then cuts the union with a plate
across the contact, carrying its records:

```
CARRY ang=0 whole_in_face plate I x => records=[0, 0, 0, 0, 0, 0]
  t3p=ERR [UnrecordedContact VertexOnEdge (0.0, 0.5, 1.123),
           UnrecordedContact VertexOnEdge (0.0, 0.5, 0.8),
           UnrecordedContact EdgeFaceOverlap (0.0, 0.5, 0.9615), ...]
```

18 of the battery's `plate I x` lines refuse 3′ this way, at all three
turns. The lines are identical on PR 4737's pre-fix head (`dfe5ea10`):
the carry drops the face span, and the cut's new ends on the apex edge
have nothing to inherit. Carrying an edge–face record through the cut's
lineage (onto the pieces whose interiors still meet the face, as D1
rules for an edge–edge one) is this row's owed step for that kind.

### 2026-10-12 — the carried kinds exist; two witnesses still owed (CONTACTHOLD)

`contacthold/face-face-touch-row` builds the carried kinds:
`OperandRecords::ef` and `::ff` (`EfContact`, `FfContact`), filed by
`ContactRecords::carried`, validated at the op door
(`validate_declarations`), carried through the one carry
(`ops::carried_rows`, `records::landings`) and filed back by
`ops::Rows::push`, which no longer refuses an edge–face or face–face
landing. A record whose census confirm has no lane now refuses the op
(`CarryRefused { Unread }`) instead of vanishing.

Measured on that branch:

- A face–face record lands through a later op: `sweep`
  `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`
  (rod on a plate, then a bridging union carrying the record).
- `review_4737_span_battery`'s `plate I x` lines: the apex edge's span
  record now lands (`records=[0, 0, 0, 0, 1, 0]` where it was all
  zeros), but the same 18 lines still refuse 3′, on the cut's new ends
  on the apex edge (`UnrecordedContact VertexOnEdge`) and on one piece's
  span (`UnrecordedContact EdgeFaceOverlap` at `(0.0, 0.5, 0.9615)`).
  That is the carry implying the records at a cut's new ends from a
  landed span, which this row still owes.

Still owed: that, and the three-member fold witness, which waits on a
fold step minting the face–face row at all
(`work/contacthold/a-union-fold-step-mints-no-face-face-row-for-a-given-tangency.md`).

### 2026-10-13: a carried edge-face or face-face record lands through the one carry (FUSE)

FUSE closed `an-edge-or-face-record-follows-its-faces-key-through-a-division`
as no path for the reduction's own records. Their divided faces already
go through `boolean::ops::place_found` (PR 4820). An operand's carried
edge-face and face-face records still have no carried kind, so that
half stays here. Once this row gives them one, they must land as
`boolean::ops::carried` lands the carried kinds today: through
`operand_fate`, then `records::landings`, which puts a record on every
pair of a divided face's pieces and chords that the census's record
confirm reads as meeting. Do not chase their face by key through
`Descendants::live`: a division keeps the key on one piece, whichever
it is.

### Re-homed to CONTACTHOLD and parked (2026-10-17, WIRE triage)

The title is overtaken: `ContactRecords::carried` now files all six `ContactKind`s, `OperandRecords::ef`/`ff` included. What remains is (a) the records implied at a cut's new ends from a landed span, and the `review_4737` lines refusing tier-3′ `UnrecordedContact`, and (b) the three-member witness, which waits on CONTACTHOLD's `a-union-fold-step-mints-no-face-face-row-for-a-given-tangency`. Every file it touches is topo's (`boolean/records.rs`, `ops.rs`), so it moves to the program holding the carry rows. Stage 5 makes the at-rest census a check, so (a)'s refusals become findings; parked on `the-at-rest-census-is-a-check`. Nothing else here was decided for the receiver.

Signed (WIRE orchestrator).

### 2026-10-26 — opened: its trigger fired, and (a) stands

Stage 5 C (`the-at-rest-census-is-a-check`) made the editor's at-rest
census a check. The refusals in (a) are not the editor's at-rest gate:
`review_4737_span_battery` calls the kernel's tier-3′ door
(`topo::validate_pseudomanifold`) on a boolean's result, which C leaves as
it was. So (a) and (b) both stand, and the row is open.

Moved from `work/contacthold/` to `work/heldrecords/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Re-banded P3 → P2: it absorbed the P2 `a-boolean-drops-its-operands-curve-and-patch-records`.

### 2026-12-23: (a) is fixed; what is left is the three-member witness (REACHHOLD, PR 10042)

The first section's finding was not a dropped record. The intersection
and the held pair less the cylinder carry the edge–face record onto the
cut piece (z from 0.47 to 1, or from 1 to 1.7, on the holding prism's
side face, citing the operand's own record). They also record the piece's
new end inside the section edge the cut mints in that face. Tier 3′ asks
for a record at each end of the overlap (`census::ef_bound_backed`), and
it looked for that vertex–edge record among the face's straight boundary
edges alone. The section edge is an arc, so the end read unbacked and the
overlap unrecorded. It now looks among every boundary edge of the face.

- `a_plane_face_holding_the_pierce_over_a_cylinder_builds_in_every_op_and_order`
  pins no unrecorded touch, in every op, operand order and join order,
  over both cylinder spans.
- `a_tool_face_grazing_the_holding_face_…` pins none at its first pose
  (β 60, φ 70), measured at 1e-6, 1e-9 and 1e-12. Its nearer-tangent poses
  keep their older counts, one and two dropped lines: every op there
  refuses today at the section's coincidence
  (`work/measuredoor/a-wall-grazing-a-plane-face-leaves-its-volume-uncomputable-at-1e-12.md`),
  so nothing reads them.
- `review_4737_span_battery`: none of its `plate I x` lines refuses
  tier 3′.

Still owed: (b), the union of three members where two touch along a
tangent curve and the third folds in after them, with its tier 3′
verdict. The title now names that.

## Closed (2026-12-24, tracker clean-up): fixed

PR 10042 carries the cut line. The fold's witnesses are in `crates/editor-core/tests/union_fold_face_face_touch.rs`: `a_fold_step_records_a_given_tangency_through_both_interiors_in_every_order`, `a_piece_of_the_plates_face_still_holds_the_line` and `a_tangency_recorded_over_a_merged_face_confirms_at_tier_3_prime`. The union's own unrecorded line is `a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded`.
