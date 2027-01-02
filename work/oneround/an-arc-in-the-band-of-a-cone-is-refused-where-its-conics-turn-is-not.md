---
id: an-arc-in-the-band-of-a-cone-is-refused-where-its-conics-turn-is-not
kind: issue
title: An arc within the band of a cone is refused where its conic's full turn leaves it
status: closed
opened: 2027-01-02
closed: 2027-01-02
priority: P1
cost: E
---

**An arc of a conic that stays within ε of a cone its whole way is refused where the rest of the conic's turn leaves the band.** `curve_face::pose`'s `first_harmonic` reads the full turn's extremes, or its constant, in the band's gap, and refuses (`EdgeFacePose::Extreme`, `EdgeFacePose::Constant`). It does not ask the within-band reader about the arc itself (`unless_lies`), as it does where the coaxial rung's meter refuses.

**PR 12446 made this meet more cones.** On main's longer length the form's floor is weak, so the meter refused first and the reader was asked: main answers `Lies`, rightly. On the lesser length the floor is good and the extreme is read. In two rounds of 13,500 draws, 12 poses are lost this way, and at ε 1e-9 and slopes 2 to 6 it is about half of what near-level cuts lose.

**A wall refuses the same arcs, on main too**: all 3,853 drawn at ε 1e-6 (checked at `f64`). `oneround/conic-distance-pose` answers every one of them `Lies`, and reads a cone as before, so what is left here is the cone's arm.

One pose, at ε 1e-6, as `(apex, axis, half-angle, centre, normal, u, semi-axes, arc, ε)`. Its arc is at most 0.66 ε from the cone, and its turn 3.26 ε:

```
([8.072736595592132e-1, 7.8175794220565e-1, 7.826058006838947e-1], [6.757699406738132e-1, -6.15529653431725e-1, 4.0553450288222237e-1], 8.618943618078869e-4, [8.081016125590104e-1, 7.810007438506238e-1, 7.831023609494275e-1], [-9.705857959654042e-1, -3.362956407122496e-2, 2.383951868024652e-1], [-9.395328946909459e-2, 9.645923789826776e-1, -2.464433440092771e-1], 2.6997856855930955e-6, 9.911876166041716e-7, (-1.0954000024365413e0, 5.724832636927499e-1), 1e-6),
```

All twelve are in `zz_replay` on `oneround/cone-lost-poses-never-merge` (`5e6cd21e335`), and the near-level table is `zz_level` there.

**The cure to try**: in the cone's arm, ask the within-band reader before an extreme or the constant refuses in the gap. It can only turn a refusal into a `Lies` that is certified.

**Done when** the twelve poses read `Lies`, in a row, and the table loses none to `Extreme` or `Constant`.

## Closed 2027-01-02 (`oneround/cone-in-band-arc`)

On a cone or a spheroid, a turn refused in the gap on its constant or its extreme hands the span to the within-band reader (`curve_face::pose::lies_past_the_gap`). What the reader holds is `Lies`, and anything else of its leaves the refusal as it was. The reader is not asked where the turn is definite, so no answer changes.

The twelve poses read `Lies`. Three of them are `cone_band_rows::three_drawn_arcs_in_the_band_of_a_cone_lie_on_it`, and the places where an arc's answer turns are the other rows of that module. A spheroid refused the same arcs and is asked the same way. A long one is still refused: `the-within-band-reader-reads-a-spheroids-offset-too-long-by-its-radii`. Run again, the near-level table loses none to `Extreme` or `Constant` at any slope: at ε 1e-9 and slopes 2, 6, 20 and 60 the losses go from 13, 21, 74 and 62 to 6, 13, 72 and 60. Those left are the ladder's slack (`a-conic-nearly-on-a-cone-is-refused-on-the-quartic-ladders-slack`).
