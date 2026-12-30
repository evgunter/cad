---
id: a-node-pair-turned-refuses-at-the-default-eps-since-pr-11815-and-at-the-least-since-pr-11605
kind: issue
title: A turned node pair refuses at the default ε since PR 11815 and at the least ε since PR 11605
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
cost: M
---


## What

`geom-brep` (lib)
`pair_section::spline_implicit::node_rows::a_node_pair_carries_however_it_is_turned`
(`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs`) is red at two ε,
on main `7b1271a29d6`. At 1e-6 it returns before any pair (the arcs cross within
the band), so it passes there.

- **Default ε, since PR 11815** (`86def8c49dd`, "settle idle rule"): green at
  `df451704e1a` just before it. At the merge the plane turned 0.7 about (1, 2, 3)
  refused `Pinched` on `SectionLimbRead::TubeTransversality`, as
  `work/green/main-red-a-node-pair-turned-pinches-on-its-tube-transversality-at-the-default-eps.md`
  found. On main the same pose refuses otherwise:

  > Unaccounted { cause: "ssi: the uniqueness tube was a graph but at no rung
  > proved one arc; at the narrowest, two consecutive boxes each hold one piece,
  > and no shared solution joins them" }

- **Least ε (1.37e-12), since PR 11605** (`33a3f5633c1`, "A settle's target is its
  place as well as its residual"): green at `4aa4b173b6d` just before it. The sphere
  turned 0.3 about z:

  > Unaccounted { cause: "ssi: Newton refinement settled a realized (third-order
  > Frenet approximant) seed onto the surface pair 1.0014113624915301e-14 m outside
  > the march domain" }

  A seed 1e-14 m outside is far inside ε, so the refusal reads a rounding, not a
  place (`work/green/main-red-two-node-rows-settle-their-seed-outside-the-domain-at-the-least-epsilon.md`).

Both bisected locally by GREEN lane A over main's first-parent merges from the
12-26 nightly `8ac85a28f17`, where the row passes at both ε. The row is pinned at
both, at main's readings.

The sibling `a_nearly_osculating_pair_certifies_however_its_partners_frame_is_stored`,
red at the least ε in the same words on 12-27, passes on main at every ε.

## What would close it

At the least ε, whether the march's domain door should read the band, so that a
seed settled within ε of it is inside. At the default ε, why the settle's idle rule
leaves this pose's tube unproved where it proved one arc before. A fix takes each
pin out.

2026-12-29 (SECTARMS): the least ε's red was a seed on the domain's side that
settles over it, and is cured with
`a-crossing-settled-again-past-its-side-refuses-the-section`. The row is
fourteen rows now: one a turn for the sphere, the cylinder and the torus, one for
the plane, and one for the plane turned 0.7. The 15 other poses
carry at 1.37e-12, in 0.7 to 266 s each.

**What is left is the plane turned 0.7, at both ε.** At 1e-9 it is pinned as
before (`a_saddles_node_carries_turned_by_0_7`). At 1.37e-12 it had not answered
after 110 minutes, so it is not run there: the sphere's red stood in front of
it. That is
`work/sectarms/a-node-arcs-certificate-multiplies-its-ladders-and-gives-no-answer-in-two-hours.md`,
and the pose goes back in when it answers.

2026-12-29 (SECTARMS), closed: the plane turned 0.7 carries at every ε. The march
settled a step predicted onto the node, where the gradient vanishes, and went on
along the other line; it now ends at the node's box before it settles
(`ssi::march::Exit::enters`). The pin is out, and the turn is back in
`a_saddles_node_carries_however_it_is_turned`. The settle's idle rule was not at
fault: it changed where the rounding threw the step.
