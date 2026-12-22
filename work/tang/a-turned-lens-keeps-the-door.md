---
id: a-turned-lens-keeps-the-door
kind: issue
title: The turned lens builds only with its discs declared Rest, which D10 retires
status: closed
opened: 2026-10-02
closed: 2026-11-29
priority: P1
cost: M
---

## What

The lens of `crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`
(`a_lens_of_two_domes_builds_with_its_discs_declared_rest`): the dome of
radius `√2` standing on its rim circle, unioned with the bowl that
mirrors it. Turned about the axis by `π/7` or `π/2`, it builds since
PR 4148 (`tang/lying-on-arc-splits-at-a-ruling`). Both member orders give
`2 · V(dome)` to `1e-15`, tiers 3 and 3′ pass, the census is
`(4, 8, 6, 1)`, and there are no contact records. The row pins it.

What remains is the declaration. The build needs the two coincident
discs declared `Rest`. Undeclared, the turned lens refuses
`UndeclaredCoincidence` on the discs at every turn, the unturned lens
included. D10 retires the declared-contact seats, so this row waits on
it: once D10 lands, the discs' coincidence is said its way, and the row
moves to that.

## How the crossing layer passes it

Each dome rim semicircle lies on the bowl's sphere and runs along parts
of two bowl arcs. `reduce::lying_on`'s certificates (a) and (b) decline
on the whole semicircle. The interior question that PR 4148 added splits
it at the bowl's rim vertex. One half is then answered by (b), its ends
paired along a chain of the bowl's arcs. The other half is answered by
the interior question's certified absence (measured by the PR's
reviewer, with instrumentation).

Measured again on 2026-10-08 (TANG, turned-hemisphere sweep). With the
discs declared `Rest`, it builds in both orders at 0.000003°, 0.0001°,
0.01°, 0.03°, 7°, 30°, 45°, 90°, 173° and 359.99°, at `2·V(dome)`.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: it already builds; what remains is the discs' Rest declaration and the UndeclaredCoincidence refusal without it, both retired when booleans glue on Zero. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E deletes `UndeclaredCoincidence`. The glue door declares a pair of discs that are one plane with opposed senses `Rest` itself, the same `FacePairDeclaration` the test passes (`crates/topo/src/boolean/glue.rs:72`–`:83`). The dome-on-tube twin of this disc pair is pinned building undeclared as the declared union, bit for bit (`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`, `a_dome_abutting_on_the_rim_undeclared_is_the_declared_union`). The lens row itself runs only the declared posture (`pi_seam_and_kiss_through_the_boolean.rs:744`, through `unions_with_discs_rest` at `:214`). The turned discs could decide in band, where the declared rung bridges and the undeclared refuses `Escalated`, so the undeclared posture is not measured. What remains: pin the undeclared lens, plain and turned, beside the declared one, and close the row if it is the declared body.

## Parked on INTENT stage 4 (2026-10-12)

This row acts on declared contacts: a declared `Seam` / `Rest` pair, or a declared tangency. D10's stage 4 retires the declared pairs, the undeclared refusals and the stored tangent-joint flags, so widening it now would widen a path D10 is removing. It is parked on `intent-stage4-is-built` and is re-read against the built code when that row closes (TANG orchestrator).

## The D10 hold has lifted (2026-11-03)

`intent-stage4-is-built` closed on 2026-10-24, and INTENT closed on
2026-10-30 with D10's umbrella row (#6103,
`docs/doc-ledger/intent-leaves-the-tracker.md`), so the parking above
no longer stands. Dispatchable: the first step is the re-read against
the built code that the section above names.

## Closed (2026-11-29)

Re-measured on main at `origin/main` of 2026-11-29. The test is now
`a_lens_of_two_domes_builds`, and nothing in it declares anything: the
discs are glued on Zero, as D10 builds booleans. The lens a user writes
today, plain and with its dome turned about the axis by 0°, π/7, π/2,
0.000003°, 0.0001°, 0.01°, 0.03°, 7°, 30°, 45°, 173° and 359.99°, both
member orders, at ε default, 1e-6 and 1e-12: every cell builds at
`2·V(dome)` to within `1e-15` relative, passes tiers 3 and 3′, has
maximal edges and carries no contact records, except the one cell whose
rim vertices are in band. The census is `(2, 3, 3, 1)` where the two
domes' rim vertices fuse (aligned, and at 0.000003° at ε = 1e-6) and
`(2, 4, 4, 1)` where they stay apart. The `(4, 8, 6, 1)` this row's
brief carried is not what main builds: the discs are consumed and
the rim arcs are maximal.

The in-band cell: at ε = 1e-6 a 0.0001° turn puts the rim vertices
`1.745e-6` apart, between `zero = 1e-6` and `escalate = 1e-5`. Both
orders refuse `Escalated` at `bool_contact_vertex` (`contain::one_vertex_at`),
its margin the vertex separation itself. A vertex fusion is a structural
act, so in band it refuses with its own lever (DESIGN.md
[verdicts.consumers]). That is the contract, not a defect.

Pinned in `crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`.
`a_lens_of_two_domes_builds` covers the plain lens and the π/7 and π/2
turns at tiers 3 and 3′. `a_lens_turned_by_any_angle_builds_or_refuses_where_its_rim_vertices_read`
covers the row's sweep as an enumeration, each turn classified by its
rim-vertex gap against `Band::linear`, and is in the slow set. Beside the
literal turns it reads three turns scaled to the run's band (gaps
`0.01·zero`, `2·√(zero·escalate)`, `5·escalate`), so the fused, in-band and
apart arms each run at every ε, and it asserts that each did. The in-band
arm pins the raising decision, `Containment { Loop(Boundary), Margin }`,
and a margin equal to the rim-vertex separation.
