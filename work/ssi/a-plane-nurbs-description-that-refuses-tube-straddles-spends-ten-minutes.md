---
id: a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes
kind: issue
title: A plane × NURBS description of a boolean's minted edge spends about ten minutes (debug) before it refuses TubeStraddles
status: open
opened: 2026-11-29
priority: P2
cost: M
---


Found by `splice/seam-on-edge` (PR 7876), measured on its head 5f73d605,
whose exit certificate took the witness below past its classification.
That certificate was dropped from the PR pending the ruling on how a
span's end meeting on a face's boundary is read; main's row stops before
this description, at the seam on the rim. Reproduce on that head.

## Witness

`sweep`'s
`a_rim_arc_on_a_cylinder_beside_a_spline_wall::a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder`:
a cylinder `r = 0.5` united with a tube of its section swept from its
top. The union stops at the result's description,

    EdgeUndescribed { edge: EdgeKey(11v3), failure: Intersection,
      cause: Some(DescriptionUncertified { error: PlaneNurbs(TubeStraddles {
        verdict: Zero(Classified { margin: Value(0.0) }), boxes: 60 }) }) }

(9v3 in the reversed vertex-pair order), the refusal
`a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`
names. That one description, of a plane face and the tube's spline wall,
took 636 s (554 s in the other order) in a local debug run, timed around
`topo::boolean::ops::describe_edges`' loop body
(`crates/topo/src/boolean/ops.rs:3535`). A stack sample sat in
`geom_brep::ssi::certify::chart_domain_limb`
(`crates/geom-brep/src/ssi/certify.rs:1222`) → `nurbs_limbs` →
`incidence_limbs` → `certify_branch` (`ssi/certify.rs:2636`), re-expanding
the wall's Bézier spans at `Interval`
(`geom_core::spline::compose::to_bezier_spans_extra`,
`crates/geom-core/src/spline/compose.rs:358`, and
`blossom::span_restrict`, `crates/geom-core/src/spline/blossom.rs:509`).
The test, already in the slow set, cost about 1550 s for its two unions
there in a local debug build and 302–455 s on the hosted gate.

## Owed

Where the time goes (is each box's span expansion redone, and is the
60-box count the budget a refusal exhausts?), and whether a description
that ends in `TubeStraddles` can refuse in seconds.

## Re-measured on main's reading (SPLICE `splice/stretch-reading`, 2026-12-02)

The stretch reading (C5's curve × face clause, PR 7887's ruling) now
reads the tube's seams past the rim, so the witness reaches this
description and is re-pinned at it (`EdgeKey(11v3)` as read, `9v3`
reversed). A local release run of the test's two unions took 362–392 s;
a stack sample sat again in `describe_minted_edges` →
`certify_edge_spec` → `residual_nurbs_limbs` → `certify_branch` →
`chart_domain_limb` → `image_escape`, re-expanding Bézier spans at
`Interval` (`CurveCertData::coordinate_spans`, `blossom::span_restrict`).


## 2026-12-09 — at 1e-12 the row nears the nightly's cap (GREEN `green/cone-rim`)

On main `345203dda5`, alone on a hosted probe (opt-level 0 test crate,
as the gate builds it), the row took 398 s at the default ε (probe
48257580251), 645 s in PR 8805's gate, and 1375 s at 1e-12 (probe
48260411765). Both unions reach this description at 1e-12 too. The
nightly's legs end a test at 30 minutes (`.config/nextest-nightly.toml`,
`slow-timeout` 60 s × 30 = 1800 s). The nightly's junit read this row at
1.19–1.45 × its alone probe time in the suite (474 s and 578 s at the
default ε, nightlies 47599050292 and 47580649805, against 398 s alone).
That projects 1640–2000 s at 1e-12: the row is at the cap, and past it
it reads TIMEOUT. PR 8805 starts it first in the 1e-12 legs (the
longest-at-1e-12 override in `.config/nextest.toml`). That moves where
it runs, not what it costs; the cost is this row's.

## Which lofts meet it turns on how many sections they go through (LATHE, 2026-12-28)

The fitted sweep is gone, and both fixtures that meet this description are lofts of placed copies now, whose sections sit at chord-length parameters. At ε 1e-9 the union refuses for some counts and builds for others, with the same `TransversalityTube` escalation (an enclosure about zero) wherever it refuses at a description:

| union | refuses here | builds |
|---|---|---|
| the cylinder and the bent tube above | 5 copies at v-degree 3 (`11v3`, and `9v3` reversed); 9 at 2; 9 at 4 | 7 and 9 copies at 3, with the volume of the two |
| the bottle's bulb and the loft tangent to its rim (`demos/tour/tests/common/rim_tangent_loft.rs`) | 13 and 14 copies at v-degree 3; 11 at 4 | 12 copies at 3 |

Among the walls that lean off the bulb's rim there is no order in it: 1.06°, 1.30° and 1.35° refuse, and 1.72° builds. Each attempt on the bottle took about five minutes (four at once, opt 1).
