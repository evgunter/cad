---
id: the-injectivity-certificate-has-no-arm-for-a-turned-seams-pieces
kind: issue
title: The self-intersection certificate reads no departure at a crease that closes at both ends, so a loft with a turned seam is Uncertified
status: open
opened: 2026-12-24
priority: P2
cost: M
---

A loft's seam that turns from convex to concave is two edges, with a
vertex where its walls lie flat (DESIGN `[topology.conventions]`). The
upper piece of one that ends on a smooth joint of the section closes at
both of its ends: at the turn, and at the joint. The certificate has no
arm for how the two walls depart from it.

**Measured** (2026-12-24, default ε). `sweep`'s
`test_support::rectangle_to_split_circle(-30.0)`, a sound body: tier 3 and
the census pass it, and it is measured, meshed, cut and exported.
`topo::clearance::embedded` at a cell depth of `DEFAULT_MAX_CELL_DEPTH`
and 65 536 pairs answers `Refused(Uncertified { shared: Edge(..), arm:
Departure })` between two neighbouring walls, at one of the four seams.

**The tilted circle elbows answered before and do not now.** Each one's
wall turns through its cap beside the axis, so its rim there is two edges.
At the default ε the 12 tilted elbows that built with the rim whole read
`Embedded`; all 27 build now, and each reads `Uncertified`, the cap against
the wall, on the departure arm, across the rim or its end
(`pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall_is_embedded`,
which passes on that refusal). At ε `1e-12` those 12 refused so already:
`work/embedwalk/a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12.md`.

**A side along both pieces is held to neither.** One side of a wall's chart
runs along both pieces of a turned rim, and a piece's zero names both. Held
to each in turn, the certificate read `TurnContradicted`, a defect's words,
on three sound elbows (tilt 1, turned 1.2: the rim turns at 300.14 degrees,
in closed form). `held_to_turns` (`crates/topo/src/injective.rs`) now reads
no turn there, so they are `Uncertified`. The turn is a cross-check and not
what the arm proves, so an arm that tells which piece a cell lies beside
could certify it.

**Who asks.** The shell door asks the certificate for the walls it makes
(`crates/topo/src/shell.rs`), so a shell of such a body can refuse where
the body itself is sound.

**No shell is lost to it, as measured** (2026-12-25). Main at `3eb64fd631`
builds those 12 elbows at the default ε, tier 3 passing them, and reads each
`Embedded`. It shells none of the 12, 1 mm thick, sealed or with one cap
open: the pinched wall's offset fit refuses first (`offset_fit_sample_cap`),
before the certificate is asked. So what is lost is the certificate's own
answer.
