---
id: the-injectivity-certificate-has-no-arm-for-a-turned-seams-pieces
kind: issue
title: The self-intersection certificate reads no departure where a rim's crease turns between a cap and a wall, so a tilted circle elbow is Uncertified
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**The half between two walls is done** (2026-12-29): a seam that turns is two
pieces of one stored spline, and one graph over both parts its walls
(`injective::one_spline`). `rectangle_to_split_circle(-30.0)`, measured below as
refused, is embedded (`a_seam_that_turns_is_two_edges::lofts_whose_seams_turn_are_embedded`).
What stands is a **rim** that turns between a cap and a wall: two arcs of a
circle, along which the wall's side has no parameters
(`embedgate/a-spline-walls-side-over-two-arcs-of-a-circle-has-no-parameters-on-it`).

A loft's seam that turns from convex to concave is two edges, with a
vertex where its walls lie flat (DESIGN `[topology.conventions]`). **The
certificate has no reading for a vertex that stands where its two faces
are tangent**: every cell round it holds both the vertex, which makes the
pair a corner in two edges, and the tangency, where neither face stands
decidedly to one side of the other.

**That is the cause, and not the number of edges or their classes**
(2026-12-25, default ε). The circle elbow of
`a_pinched_elbow_is_embedded_however_its_rims_are_cut`
(`crates/sweep/tests/a_sliver_is_halved_across_before_its_length.rs`),
tilted by 0.3 and built with its rims whole, reads `Embedded` on
`Geometric::fixture`, which holds no class. Its cap and its wall are
tangent on the lower rim at -0.02955 and -2.03e-5 rad from the pinch, and
on the upper at 2.03e-5 and 0.02955. Each rim was cut at nine places:

| cut at (rad) | lower rim | upper rim |
|---|---|---|
| 0, ±1e-5, 1e-4, 1e-3 | `Embedded` | `Embedded` |
| -2.03e-5, the lower rim's turn | `Uncertified { Departure }` | `Embedded` |
| 2.03e-5, the upper rim's turn | `Embedded` | `Uncertified { Departure }` |
| ±0.02955, a turn of one rim each | `Embedded` | `Embedded` |

At 0.02955 the wall is some 9e-4 wide across the rim, and at 2.03e-5 some
6e-7, so the tangency is what no cell passes where the wall is narrow.

**What would bring it back.** The pieces are one curve between the same two
faces, and the vertex between them bounds nothing else. Read as one edge,
as before the cut, the pair is certified. That is a join where a face's
boundary is lifted (`boundary_of` in `crates/topo/src/clearance.rs`: its
rims, their chart images and its loop's walk), with no class on the joined
edge, whose pieces turn apart.

**Done when** the tilted elbow of that test reads `Embedded` again, which
turns the test red until its expectation is changed back.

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
