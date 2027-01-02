# The count: what the stored-extent door refuses that main builds

A scratch meter logged every refusal of the door
(`geom_brep::session_box::stored_past_reach`), and the probe families
ran a second time with the door off, which is main's answer: main has no
such door. "The box" below is the scaled box: 731 km at ε = 1e-9, 1,002 m
at the least ε (1.37e-12).

## At the default ε (1e-9)

| ran | the door refused |
|---|---|
| the workspace suites, 21,390 rows | arcs of radius 1,000 km (two `join` rows) and a line anchored 1,000 km out (two `certify` rows) |
| the tour, 104 rows | nothing |
| the wild corpus | nothing |
| the probe families | arcs of radius 366 km up to about 650 km; main builds 650 km and refuses 700 km and over (the cylinder's rung-3 limit), whatever the chord, 2 m to 1.8 km |
| STEP: seamed cones | **slender tanks, now fixed; see below** |

## At the least ε (1.37e-12)

The tour and the wild corpus: nothing. In the suites and the probes:

| body, in plain words | extent |
|---|---|
| a 20 m part with one side an arc of radius 600 m to 5 km, in the middle of the box (the 5 km mirror is one) | 2 × the radius |
| an arc of radius 1 to 3 km, its centre as far off | 2 × the radius |
| a ring 1.5 km across, 100 m thick, 300 m up its axis | 1,050 m |
| a ring 640 m across, 40 m thick, 700 m up its axis | 1,020 m |
| a hollow pipe ring 2.2 km across, tilted, every point within 901 m | 1,103 m |
| a barrel 100 m across, its middle 945 to 965 m up | 1,005 to 1,015 m |
| a 100 m ball cut level, 960 and 985 m up | 1,010 to 1,035 m |
| a spindle 30 m across and 60 m long, its side an arc of radius 37.5 m, 965 to 980 m out | 1,025 to 1,040 m |
| a barrel cut from it, 40 m long, 975 m out | 1,035 m |
| a wedge of a 60 m ball, of that spindle, or of an apple of the same length, wholly within 990 m | 1,020, 1,050, 1,035 m |
| a lens 60 m across whose inner side is an arc of radius 78 m, a millimetre inside the box | 1,130 m |
| a 40 m frustum under a dome of radius 50 m, a millimetre inside the box | 1,051 m |
| a thin patch of a 100 m wide cylinder, 990 m up its axis | 1,040 m |
| a funnel 1.2 km across at its mouth, the mouth 911 m up; one 2 km across, 1 km up | 1,523 m, 2,000 m |
| a lofted prism with walls of radius 900 m (main refuses it as well, by its net) | 1,536 m |
| slabs anchored 5 km from the origin, their faces at it | 5 km |

Every one of these is either an arc whose radius is over about 500 m, or
a round body whose place along an axis and radius sum past 1 km while the
body itself is inside the box. The second kind is there because the
radius is added along every axis, the circle's own axis included, where a
circle has no width: a ring lying level 300 m up reaches 350 m up, and is
read as reaching 1,050 m.

Every one of the bodies in this table builds at the default ε.

## The slender cone from a STEP file

The importer re-mints a cone's straight seam as the surface's ruling and
anchored that line at the apex, so the door asked the apex after all,
through the seam's line. At 1e-9 it refused every seamed frustum whose
apex is past 731 km, in a file declaring 1e-7 m or looser: a 100 m tank
narrowing 0.3 mm over 10 m, and a 200 mm tube narrowing 0.1 µm over 1 m.
At the least ε it refused a 200 mm tube narrowing 0.05 mm over 1 m.

`step-import`'s `anchored_by_its_surfaces` now stores such a line at the point its
surfaces give where the session box holds that, as main does, and otherwise
at the line's point nearest the world's origin, of those the box holds. It
reads no printed anchor and no vertex. An earlier form held a ruling at the
foot of the vertex it runs through and two planes' line at the foot of the
edge's middle, and neither was a fixed point: `cone_apex`'s ruling and two
of `swept_elbow`'s lines moved by a rounding at every round trip.

Over 588 seamed frusta (ten radii from 1 mm to 400 m, four heights, five
tapers, three declared coincidences), none is refused for a stored point:

| ε | main imports | this branch | main alone |
|---|---|---|---|
| 1e-9 | 389 | 465 | 2, one frustum, its apex 5,000 km off |
| 1.37e-12 | 183 | 261 | 6, two frusta, their apexes 10 km and 6.7 km off |

The last column is rounding at the size of ε. A ruling held at a far apex
rounds as the cone's own chart does from there, and one held in the box does
not. Six families of 200 frusta with apexes 1 to 240 km off, at the least ε:
main imports 504 of the 1,200, this branch 313.

## The slender cone cut in half

The first count's probes built bodies and moved them, but **cut none of
them**, so it missed this one; the delta review found it. A plane through a
cone's axis cuts it in two rulings, and `plane_cone_section` stored each
line at the apex. At 1e-9 a vessel of radius 10 m tapering 0.1 mm over
10 m, or of radius 1 m tapering 10 µm over 10 m (each apex 1,000 km off),
built whole and was refused once halved; at the least ε so was a column of
radius 0.5 m tapering 2 mm over 5 m (apex 1,250 m off). Main halves all
three. Each ruling now stores the foot of the reach's point on it, and all
three halve by `intersect` and by `subtract`
(`crates/sweep/tests/a_slender_cone_halved_through_its_axis.rs`).

## Where else a made carrier could store a far point

Every place that makes a line, plane, circle, ellipse or cylinder from
other carriers, by where its stored point comes from:

| made by | its stored point | can it leave the box with its piece inside? |
|---|---|---|
| plane × cone, the rulings | was the apex, now the reach's foot | fixed |
| plane × cone, the ellipse | the vertex nearer the apex | **yes, on a slender cone cut nearly along its wall**; main finishes none of those pieces either (below) |
| plane × cylinder, cylinder × cylinder: rulings, tangent line | the reach's foot, moved by a radius | no |
| plane × cylinder, the ellipse | a point of it level with the reach's foot | no |
| two equal cylinders crossing, the ellipses | the crossing, a point of both axes | not found: at crossing angles of 1e-6 to 0.5 both trees answer alike |
| plane × plane | the foot of a point of the edge it is asked for | no |
| plane × plane in the importer | the foot from the world's origin, now brought into the box where that is outside it | **fixed; below** |
| plane, sphere, cone or torus circles | the circle's own centre, on the axis or level with the piece | only as far as its own radius |
| edges between two known points: chords, crescents, seams, spline columns | an end of the edge | no |
| extrusions and revolves | the profile's own point, or its foot on the axis | no |
| fillets and chamfers: bands, trims, corner patches | the ball's centre or its foot, within a setback of the edge | no |
| offsets and replaced faces | the old point, moved by the offset | no |
| a cone's own surface | its apex | not asked |

**The importer's plane × plane line** was anchored at its foot from the
world's origin. A block 1.98 km across with a corner cut off askew has two
edges whose lines, run on past their ends, come nearest the origin 1,133 m
out along an axis: main imports it at the least ε and this branch refused
it. Of 16 such blocks 1.8 to 2.0 km across, main imports all, this branch
imported 4, and with the line held at the edge's middle imported all. Of 25
more, 1.8 to 2.0 km across, the line held in the box imports the same ones
(`crates/step-import/tests/a_line_two_planes_meet_in_is_stored_in_the_box.rs`).

**The ellipse on a slender cone** was measured on both trees: 1,680 splits
of ten tanks at each ε, leaning 1.02 to 10 times as much as the wall. The
two trees finish the same pieces, 956 at 1e-9 and 266 at the least ε. The
door names the ellipse's anchor in 259 and 392 of the rest, and main
refuses each of those a step later. Moving the anchor to the piece loosens
the certificate its chart image is read by, so it is filed and not changed
(`work/curve/a-slender-cones-ellipse-is-held-at-its-vertex-by-the-apex.md`).
A further 740 cuts and splits of tanks, rods and blocks agree too: 355 and
210 built by both.

## What was not covered

The slow set holds 3,938 rows and is too long to run whole. The 582 whose
source names a length of 300 m or more, or a box or reach constant, ran
at the least ε, and the 259 naming 100 km or more at the default ε, each
capped at 45 s; 78 and 38 of them reached the cap, so are answered only
that far. A slow row that takes its large length from a shared helper is
not in that pick.
