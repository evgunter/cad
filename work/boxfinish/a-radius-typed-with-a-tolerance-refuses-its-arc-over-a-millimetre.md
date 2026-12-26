---
id: a-radius-typed-with-a-tolerance-refuses-its-arc-over-a-millimetre
kind: issue
title: A sketch arc typed by its centre refuses over a box of a millimetre on its radius
status: parked
opened: 2026-12-25
priority: P1
cost: M
blocked_on: [profile-validation-reads-its-pairs-through-the-plane-instance]
---

**What a user has.** A 3 m square with one corner an arc of 1 m, typed by its
centre or as the tangent of the side before it, extruded 1 m, the radius
1 m ± 1 mm. It certifies at no box of 1 mm: 64 leaves do not cure it. Each
document builds at `f64` at every member tried, and certifies in one leaf at
± 1e-6 m. The same corner made by the fillet verb certifies at ± 1 mm.

**Measured, 2026-12-25**, main as of PR 11155, ε 1e-9, and again with PR 11227's
wider ring (8dea99871d):

| arc | what moves, ± 1e-3 | 256 bits | with 11227 |
|---|---|---|---|
| `Center`, concave | radius | extrude, `CertifyRead::EndpointStart` `[0, 2.0e-6]` | the same |
| `End`, tangent, convex | radius | extrude, `CertifyRead::MappedSource` `[0, 1.8e-5]` | the same |
| bulge -tan(π/8) | radius | profile, `Gate::ArcSpan` ± 2.0e-5 | the same |
| bulge -tan(π/8) | one side | extrude, `CertifyRead::MappedSource` `[0, 7.0e-6]` | profile, `Gate::LineSpan`, two left open |
| bulge 0.3, convex | one side | extrude, `CertifyRead::MappedSource` `[0, 7.3e-6]` | profile, `Gate::LineSpan`, two left open |

(64 leaves were tried on the `Center` and on the two concave bulge documents.)

**Three places, by the forms left and by reading.** In each a point or a length
that is held is derived again. The symbolic tier reads no sign off a box (Ev, on
PRs 3186 and 3283, `work/decide/the-apothems-sign-is-a-value-read.md`), so none is
to be closed there.

1. **The three bulge documents: validation's pair pass.** `seg::line_arc` finds
   the shared vertex of an arc and its neighbour again, as a root of their
   carriers. That is
   `work/profile/an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root.md`,
   parked on
   `profile-validation-reads-its-pairs-through-the-plane-instance`.
2. **The `Center` document: a radius taken as a distance.** `path::center_arc`
   stores `‖a − c‖`, which is `|1 + s|`. The start's radial is minted at validation
   (`seg::mint_radial`), and where `a − c` lies along an axis `seg::axis_of` decides
   which way it points and gives the axis with its signed length, `1 + s`.
   `mint_unit` keeps the axis and drops the length. So the carrier's end is
   `c + |1 + s|·axis` and the vertex is `c + (1 + s)·axis`, and what is left is
   `√2·√(1 − |1+s| − |1+s|·s + 2s + s²)`.
3. **The tangent document: a chord's length beside its own components.**
   `path::tangent_arc` reads its quarter-tangent by `sugar::split_half_tan`, from
   `across` and `along`, both `1 + s`, and `|d|`, which is `√2·|1 + s|`. The door
   has decided `across`' sign (the side its caller hands down). The form also holds
   `split_half_tan`'s own choice between two spellings of one number, on the sign
   of `along`, which nothing decides.

**What each waits on** (2026-12-26).
- **1** is the profile row's, which holds its three documents.
- **3 is cured**: `sugar::split_half_tan_held` reads the split over `σ·across`, the
  length whose sign `Gate::PathCollinearTarget` decided. The tangent document builds over ± 1e-3 with nothing open. Its
  leaf is then refused as `Parted`, by
  `a-touch-decided-by-its-identity-leaves-another-record-than-one-decided-by-its-bound`.
- **2 is what is left here, parked**, with the `Center` arc's own half of 3: its
  quarter-tangent over the radius. That half takes one evaluation from 27 s to
  0.5 s beside the signed radius. Beside the norm it takes it to 5 s and costs
  width (one leaf at ± 5e-6 becomes two), so it is not in without it. The cure is
  built, on branch
  `boxfinish/a-radius-with-a-tolerance-certifies` at ec269f0db8: `center_arc` takes
  the length that `seg::axis_of` decides with the axis, on either side of either
  axis, and the norm where there is none. `EndpointStart` goes, and the document
  then stops earlier, in the pair pass:

| `Center`, radius | before | with 2 cured |
|---|---|---|
| ± 5e-6 | 1 leaf | 1 leaf |
| ± 1e-5 | 2 leaves | 2 leaves |
| ± 1e-3 | extrude, `EndpointStart` `[0, 2.0e-6]` | profile, `Gate::ArcSpan` ± 1.3e-5 |

  The pass takes norms of its own (`|1 + s|` and a side's `|2 - s|`), so nothing is
  gained before the plane instance reads it.
- **Off both axes** (centre `(3.5, 3.5)`) no axis is decided. With all of it in,
  `MappedSource` stays open at `[0, 1.8e-5]`: the square root of a quotient of 676
  terms over 2128, not reduced by hand. No work on it now.

**The time.** The `Center` and the tangent documents took 27 s and 26 s to
evaluate once at ± 1e-6, where the others take under 1 s: `certify::run_checks`
expanding a sample of the edge against its mapped source, whose forms held the
`|·|` of 3.

**Done when** the `Center` document certifies at ± 1e-3 with a row, on each side
of each axis.
