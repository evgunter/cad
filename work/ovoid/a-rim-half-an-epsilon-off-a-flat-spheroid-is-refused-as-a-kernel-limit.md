---
id: a-rim-half-an-epsilon-off-a-flat-spheroid-is-refused-as-a-kernel-limit
kind: issue
title: A rim within ε of a flat spheroid is refused as a kernel limit: its distance is read up to the radii's ratio long
status: open
opened: 2027-01-02
---

Found by ONEROUND's re-posing of a parallel's image
(`site-rounding-charges-owed-a-re-posing`, U7), on a row's fixture.

A spheroid of radii 1 and 0.4 m is cut flat where it is 10 cm from its axis,
and the flat's rim, one whole circle, is moved half an ε along the axis. Its
true distance off the spheroid is under half an ε. Minting the rim's edge on
the pair of the spheroid and the flat is refused:

`DescriptionUncertified { edge: Minted, error: AnalyticRung3(KernelLimit { operand: Spheroid, bound: 1.2437e-9, .., stop: Stall, .. }) }`

at ε 1e-9, and alike at 1.37e-12 and 1e-6: the bound is half an ε over 0.4, the
radii's ratio, so a rim off by more than `0.4·ε` along the axis does not
certify. At the ball, and on a spheroid of radii 1 and 2 m, the same pose
builds and is valid at rest.

`crates/topo/src/pcurves/rim_near_a_pole_rows.rs`
(`a_ball_cut_flat_beside_a_pole_is_valid_with_its_rim_within_the_band`) keeps
its flat spheroid's offset under that, and can take the whole half ε once this
is cured. Not read: where the bound takes its factor
(`crates/geom-brep/src/implicit.rs`, the spheroid's stretched form, is the first
place to look).
