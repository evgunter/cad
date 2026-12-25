---
id: a-line-parted-on-a-curved-face-builds-in-no-suite
kind: issue
title: No suite builds a body whose line parting on a curved face survives, so the LineOnCurvedFace row on a ruling is reached but never pinned on a result
status: closed
opened: 2026-12-07
priority: P2
cost: M
refs: [the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record]
closed: 2026-12-25
---

Found by `heldrecords/slit-pinch-records` (PR 8628), at its review's
delta read.

## What

The Boolean's parting (`crates/topo/src/boolean/slit.rs` `part_riders`,
`edge_on_face`) records a line's two coincident edges on a curved floor
(a ruling of a cylinder or a cone) citing a
`DecisionSite::LineOnCurvedFace` row of the parting's own reading. (A
line on a plane cites its deciding records instead, `line_backing`.)
The suites reach the curved arm, but every body that reaches it then
refuses:

- `crates/sweep/tests/a_keel_on_a_bores_ruling.rs`, its refusing rows (they build since),
  and `verbs_ga_r2_probes::r2_a_box_with_on_carrier_rulings…`'s void:
  `EdgeInFaceGap::CurvedFace` (a slit or a ring on the curved face);
- two rulings from rim to rim, which divide the wall: the result is two
  pieces touching along them (`PartsTouch`), since any void touching a
  disc's boundary at two points cuts the disc.

So no built result carries a `LineOnCurvedFace` row on a ruling.

## The pose tried

The pose that should build is one ruling from rim to rim. It divides the
wall together with the wall's own seam, and the solid stays one. Probed
on PR 8628's head and not committed:

- the rod `cyl(0, 0, 1, 0, 2)` (`verbs_ga_r2_probes.rs`'s fixture),
  less a prism over the triangle with its apex on the wall at azimuth
  θ and its two other corners 0.5 inward and ±0.3 across;
- z over `[0, 2]` (flush with the caps) or `[−1, 3]` (through them).

What it does:

- θ = 45° or 90°: `ResultInvalid { NotFinished { MergeableFacesAtRest } }`
  across the extruded wall's two seam edges (its two half-faces);
- θ = 180°, on a seam: `LineWedges { Overlap }` along the ruling.

## Owed

Find a curved-floor parting that builds (a face with no seam the
ruling can lean on, or a cone, or the finish's mergeable-faces reading
of a wall divided by a parting), and pin there the `LineOnCurvedFace` row on a
ruling: the record cites it, and its edge and face are live.

## Citations (at `ef2df52531`)

- `crates/topo/src/boolean/slit.rs:464` `part_riders`, `:3019`
  `edge_on_face`; `crates/topo/src/coincidence.rs:255`
  `LineOnCurvedFace`.
- Reaching rows: `crates/sweep/tests/a_keel_on_a_bores_ruling.rs:206`
  `a_keel_on_the_bores_ruling_refuses_its_one_edge_form_typed`;
  `crates/sweep/tests/verbs_ga_r2_probes.rs:197`
  `r2_a_box_with_on_carrier_rulings_builds_every_op_but_its_void_which_refuses_typed`.
- The rod fixture: `verbs_ga_r2_probes.rs:19` `cyl`.

## Closed

The parting now builds a slit of a curved face's outer loop, so the keel on
the bore's ruling ships. `crates/sweep/tests/a_keel_on_a_bores_ruling.rs`
`a_keel_on_the_bores_ruling_builds_its_slit_form` pins that the record of its
two coincident edges cites a `LineOnCurvedFace` row, whose cells name the input
face.
