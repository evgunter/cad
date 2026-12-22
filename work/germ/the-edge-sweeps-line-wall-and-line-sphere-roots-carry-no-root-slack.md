---
id: the-edge-sweeps-line-wall-and-line-sphere-roots-carry-no-root-slack
kind: issue
title: The edge sweep's line × wall and line × sphere roots carry no rounding slack, where its line × cone roots do
status: closed
opened: 2026-10-31
priority: P2
cost: M
closed: 2026-12-11
---


Found by FLUSH's `flush/aimed-ray-reach`. That branch gives
`line_wall_roots` and `line_sphere_roots` (`solid_contain.rs`)
a first-order bound on each root's rounding, `WallRoots::Two(roots, slack)`.
It also lets them read the quadratic about the line's closest approach
(`About::Nearest`, the rays' form). The edge sweep reads it about the edge
line's own origin (`About::Start`), as before, bit for bit. Moving it
would widen an `Interval` enclosure by the shift's own: the measured
witness is `verbs_germarms2_interval`'s skew pair at 1e-12, whose
re-posed twin then escalated on `pcurve_map_residual` instead of
`carrier_matches_mapped_source`.

The edge sweep's door (`boolean/reduce.rs` `line_quadric_roots`, the
two `WallRoots::Two(ts, _) => two(ts)` arms) drops the slack: a line
edge's wall and sphere roots go on as exact. Its cone arm does meter its
roots (`line_cone_roots`, `line_quadric_cone_root_slack`).

**The start form's discriminant carries its start's rounding too**
(PR 6174's review). Read `About::Start` from far starts, 7 line × sphere
cases decided Two roots where the exact discriminant is `≤ 0`. The disc
rung's margin carries the `u·D²` of a residual read `D` from the sphere,
and the band alone meters it. The edge sweep's lines start at the
body's scale, where `u·D²` is the body's own rounding, so it never meets
such a start; the rays, which do, read `About::Nearest` and charge the
shift's rounding into the margin (`Centred::charged`).

Owed: carry the wall and sphere slack through the edge door, as the cone
arm carries its own. Then state the start form's disc margin's rounding,
or charge it as `Centred::charged` does for the nearest form.

Moved from ROOTS to GERM on 2026-11-02, by `git mv`, when ROOTS merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

## 2026-11-20: the cone arm reads about the nearest (`germ/line-cone-one-rule-set`)

The edge door's cone arm now poses its quadratic `About::Nearest`, as
the ray did, and meters each root with `Centred::roots`' slack. The
witness above does not move: `verbs_germarms2_interval`'s skew pair at
1e-12 answers the same before and after (direct `GermSectionUnbuilt …
NoLane`, re-posed twin `CrossingInsertion … carrier_matches_mapped_source`
at `[0, 1.06e-12]`), since its operands have no cone face. The wall and
sphere arms are unchanged and still owe what this row says.

## Closed (`oneround/line-foot`, PR 9015)

The wall and sphere roots carry no slack on either door now: both read
their quadratic about the line's closest approach (`Moved::nearest`, as
the rays did) and their roots on the discriminant's definitely positive
arm, as exact (`[simple.conditioned]`, Ev on PR 8299). The edge door
reads them about the closest approach too, where it read the line's
start; at `Interval` the root `s + shift` carries the shift's width, the
cost this row measured, and `verbs_germarms2_interval`'s skew pair at
ε 1e-12 is the witness PR 9015 re-ran. The cone keeps its meter, for its
own reason (`line_quadric::ConeCharge`: the apex's distance), not the
asymmetry this row describes.
