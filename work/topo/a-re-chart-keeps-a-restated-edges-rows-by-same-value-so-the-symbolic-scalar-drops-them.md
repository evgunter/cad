---
id: a-re-chart-keeps-a-restated-edges-rows-by-same-value-so-the-symbolic-scalar-drops-them
kind: issue
title: A re-chart keeps a listed edge's pcurve rows where its restated carrier passes same_value, which the symbolic scalar always answers false, so the box lane drops rows f64 keeps and axis_projection's vectors part at the nominal
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: E
branch: boxfinish/a-restated-edge-keeps-its-rows
pr: 10617
---


Found by BOXES' axis-key unit (2026-12-23), on main `c0ebea16df` with
that unit's repair in. It is the one difference `axis_projection` has
left at the nominal, and the parity test pins it here
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`):
`pcurve_cylinder_chart_incident` Zero at `f64`, where the box lane logs
`dihedral_arm` Positive.

**The site.** `topo`'s `attach.rs` `set_face_surfaces_certifying`. Every
row of a listed edge is stated over its carrier and interval, so the door
drops the rows where the listed spec moves either, and keeps them where
`Real::same_value` finds both the stored ones. `Sym::same_value` is
always `false` (its doc: no certificate is read by its support at the
symbolic tier), so at the scalar a drive's leaves run at every listed
edge's rows are dropped, a verbatim restatement's included.

**How it shows.** The union's merge moves a face onto the kept record
(`one_record.rs`, through this door) and restates the edges beside it.
At `f64` the door drops the moved face's 5 rows alone, on each of two
faces. At the box lane it drops the restated edges' rows too, 13 half
edges listed on each. `describe_edges` then finds two walls with gaps and
mints nothing on them, where `f64` mints a row on each, and the finish
derives the missing rows instead. The bodies are complete either way: the
cost is the derivations, and two records that differ.

**Shown by running:** with those rows kept at every scalar, the document
records alike. By predicate, `f64` against the box lane before that:
`pcurve_chart_placement` 500:508, `pcurve_chart_cut_side` 338:342,
`pcurve_chart_radial_moving` 250:254, `pcurve_chart_orientation` and
`pcurve_cylinder_chart_axial` 172:176, `pcurve_cylinder_chart_incident`
176:180, `pcurve_envelope` and `pcurve_interval_forward` 152:154.

**A repair to weigh.** Whether a spec restates its edge is known where it
is built, not read off its numbers: the kernel's re-charts build theirs
from the stored edge (`Body::restatement`, `EdgeCurve::restated_spec`,
`restated_at`), with the carrier and interval verbatim. Such a listing can
say so, and only a caller's own spec be compared. `same_value` stays what
its doc says it is, a certificate's knob.

The same knob taken for another question:
`work/inside/a-slit-is-not-paired-at-the-symbolic-scalar.md`,
`work/embedsmooth/the-contact-reader-picks-an-arm-and-a-closest-piece-by-same-value-so-a-symbolic-build-takes-the-other.md`.

**A second document** (BOXFINISH, 2026-12-24): a disc standing on another of its
radius, turned about their axis. Its union builds over ±1e-6 with nothing open
and parts here, 14 half-edges' rows dropped where `f64` drops 10. No box that
holds such a union certifies until this is cured. The records part at entry 18960, of 20383
at `f64` and 20416 over the box: `f64` reads `ChartIncidence::Cylinder` where the box
goes on to `WedgeRead::Arm`. By caller, `site_rows` derives 34 rows at `f64` and 32
over the box, and `fill_face` 0 and 4, since `describe_edges` finds gaps on two walls
and mints nothing there. The box's width has no part in it.

## Closed (2026-12-24)

The listing says which it is: `Redescription::KeepsCurve` holds a description alone,
and the door reads the carrier and interval off the stored edge;
`Redescription::TakesCurve` holds a curve. `set_face_surfaces_certifying` keeps the rows of
the first on a face that keeps its chart, drops the rows of the second, and compares
no curve. `axis_projection` and the two discs over ±1e-6 record as `f64` does.
