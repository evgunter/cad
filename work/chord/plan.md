# CHORD — the plan

The tessellator's arithmetic and the certificates over it.

Opened 2026-09-20 by TESS's priority-seam cut (`work/README.md`, Track
size). Nothing dispatched yet.

## The slate

The board's load column counts P0, P1 and unbanded rows only (`work/README.md`, Track size),
and every row here is P3 or P4, so nothing adds to it.

| pri | item | cost | title |
|---|---|---|---|
| P3 | `approx-face-mesh-certifies-against-fit` | H | mesh + props - widen an Approx face's tolerance by its certificate's bound, so the mesh certifies against the DESCRIPTION |
| P3 | `chord-count-arithmetic-is-plain-f64-across-every-speed-arm` | H | Every chord-count arm multiplies a certified sup by a span in plain f64 and ceils it, with next_up on the sup as the only outward pad |
| P3 | `S236` | M | Give cert_cylinder an empirical falsifier; the FaceMeasure contract half belongs to Track K |
| P3 | `S237` | M | Add a measured floor beside the worst_ratio ceiling at its three live instances in mesh |
| P4 | `memo-dumps-hide-the-closed-bit-the-counters-depend-on` | C | PatchMemo's and PickMemo's Debug print hit/miss counters without the closed bit that says which picture the counters describe |
| P3 | `mesh-materialized-form-is-writable` | M | mesh::Mesh (with FacePatch and BoundaryPolyline) has all-public fields — any downstream crate can hand-build a mesh whose watertightness contract is false |

## Order

`chord-count-arithmetic-is-plain-f64-across-every-speed-arm` first,
which is the substantive claim of this program: a certified sup
multiplied by a span in plain `f64` and ceiled, with `next_up` as the
only pad, is an uncertified number wearing a certificate's name.

The measured-floor rows (`S236`, `S237`) are TINT's class on
this ground — a ceiling with no floor beside it cannot tell a bound
that holds from one that went vacuous — and batch into one unit rather
than two PRs.

## Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch. This
program's ground is arithmetic whose failure mode is a confident wrong
number, which weighs towards a full or dual review.
