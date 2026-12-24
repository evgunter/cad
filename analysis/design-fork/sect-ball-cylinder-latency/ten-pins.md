# Ten pins through a pipe, on the fit branch (`a3562ee921e`), for round 5

A cylinder of radius 0.5 united with one comb: a plate far off it, carrying n pins of radius 0.2 side by side, each
through the whole cylinder a little off its axis, so 2n loops in one operation. Release, `f64`. Built and measured, and
not extrapolated. Control: the same comb through a square bar, whose 2n loops are circles.

| pins | loops | cylinder, one thread | cylinder, four threads | square bar | 10⁹ instructions, cylinder |
|---|---|---|---|---|---|
| 1 | 2 | 0.63 s | 0.64 s | 0.011 s | |
| 3 | 6 | 2.0 s | 1.8 s | 0.023 s | 23.6 |
| 10 | 20 | 8.5 s | 8.5 s | 0.095 s | 100.7 |

Where the 100.7 goes at ten pins:

| part | 10⁹ | grows as |
|---|---|---|
| tier 3's check that each hole lies in its wall (`ruled_face_containment`): every hole's vertex walks a path that is crossed with the edges of all the others, with no box to rule any out | 33.4 (2.8 at three pins) | square of the loops |
| march and proofs (`march_over_the_ball`), of which the proof that no second branch is near (`one_arc_r3`) is at most 13.9 | 23.6 | loops |
| volumes and which side is material (`material_sign`) | 11.3 | loops |
| contacts (`contact_over`) | 8.6 | loops |
| the join's winding, the reader already dispatched | 3.8 | loops |
| the rest (images on the faces and their certificates, the join) | about 20 | loops |

The rows can overlap by a few units. The first is a reader's defect, and it is being filed. A box about each loop would
remove nearly all of it, whatever a loop's curve is stored as. That leaves about 67, near 5.5 s, by subtraction. Without
the winding too, about 63: 3.2 a loop.
