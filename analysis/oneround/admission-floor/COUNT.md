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
| the probe families | arcs of radius 366 km up to about 1,000 km; from there on main refuses too (the cylinder's rung-3 limit) |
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

## The slender cone from a STEP file

The importer re-mints a cone's straight seam as the surface's ruling and
anchored that line at the apex, so the door asked the apex after all,
through the seam's line. At 1e-9 it refused every seamed frustum whose
apex is past 731 km, in a file declaring 1e-7 m or looser: a 100 m tank
narrowing 0.3 mm over 10 m, and a 200 mm tube narrowing 0.1 µm over 1 m.
At the least ε it refused a 200 mm tube narrowing 0.05 mm over 1 m.

`step-import`'s `generators_through` now holds the line at its foot by
the seam where the door would not admit it at the apex, and at the apex
otherwise (so a cone that reaches its apex keeps its bits). With that,
over ten sizes, three declared coincidences and both ε, every seamed
frustum main imports imports, and so do some that main refuses.

## What was not covered

The slow set holds 3,938 rows and is too long to run whole. The 582 whose
source names a length of 300 m or more, or a box or reach constant, ran
at the least ε, and the 259 naming 100 km or more at the default ε, each
capped at 45 s; 78 and 38 of them reached the cap, so are answered only
that far. A slow row that takes its large length from a shared helper is
not in that pick.
