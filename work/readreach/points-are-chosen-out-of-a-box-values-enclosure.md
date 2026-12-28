---
id: points-are-chosen-out-of-a-box-values-enclosure
kind: issue
title: Kin of Real::chosen_point pick a point or re-enter an opaque from a box value's enclosure
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [7835, the-anchors-choice-is-read-inside-the-slide-and-chosen-point-goes]
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom, B-topo).

`Real::chosen_point` is gone (PR 9047): its one caller,
`geom_brep::surface_anchored_at`, reads its place inside itself under
DL5.2's ratified place-row sentence (Ev on `[ev]` PR 7835), which is the
test each kin below is read against. About
twenty kin pick a point, or re-enter an opaque value, from a box
value's enclosure: `SolveScalar::quoted`; `projection_policy::mid`'s
Newton steps; `certify::admit_stored`; `general_chart_image`;
`pcurve_end`; `limb2_twin`; eleven `from_computed` re-entries;
`boundary_segments`; `interior_witness`; `spline_trim`'s midpoints.

Ev asked on PR 7835 whether a fixed place is a one-case fix for a
general issue; this is the general list. It is weighed with that PR's
answer: which of these are an iteration's seed (any point serves, the
enclosure is certified afterwards), and which read a place off a
value as PR 7835's caller does.

Signed: (BOXFINISH orchestrator)

**At concrete `Interval`, a middle re-enters as a point enclosure that
neither site gate reads** (PR 9047's review, swept on
`boxfinish/anchor-place`): `from-computed-sites.sh` and
`from-f64-allowlist.sh` read `from_computed`/`from_f64`, not
`Interval::point(m)` or `Interval::from_bounds(m, m)`. The production
sites that build one at a bracket's middle: `geom/src/curves/nurbs.rs`
`read_span_deriv` and `geom/src/surfaces/nurbs.rs` `restricted_jet` (the
rational slope's cell origin); `geom-brep/src/ssi/enclose.rs` near 1704 and
`ssi/four.rs` near 320, 368 and 371 (mean-value and Krawczyk centres);
`geom-brep/src/intersect/section_bounds.rs` near 794 (a station at a
bracket's middle) and 810 (Poincaré–Miranda's centre). Each is read and
used inside one operation whose true result does not depend on the point
chosen, the shape DL5.2's place-row sentence admits; none is listed
anywhere. (`patch_bound.rs` near 365 is `cfg(test)`.)

An END read re-enters the same way (PR 9047's second review):
`geom-core/src/spline/compose/tensor.rs` near 666–709 reads a certified
carrier coefficient's `lo()` as the composition's common centre and
re-enters it as `Interval::point(center)` in every spatial channel. That
is one operation whose residual is shift-invariant in exact arithmetic,
the same shape, and it is listed nowhere either.

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).

**The slide has no reader left.** Since `nearpoint/cylinder-axis`, the anchor's place door has none, and no face's record is slid (PR 10382, 2026-12-24): a cylinder face, its last one, reads its stored axis origin and slides nothing. Its removal is filed as `work/leafrecord/the-anchors-place-door-has-no-reader-since-a-cylinder-face-reads-its-stored-origin.md`.
