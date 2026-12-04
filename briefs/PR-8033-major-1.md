# PR 8033: a MAJOR from review, sent as soon as it was demonstrated

Confirm receipt in one line. It joins the work you are doing now (the merge of main); it does not wait for the fix list.

## The finding (verified by me in the hosted log)

The unit's own new fast-set row is red at ε 1e-12 on hosted CI: `mesh` `chords::tests::a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses`, run 46892060562, job `test (app)`, the `CAD_TOLERANCE_EPS=1e-12` step; it passes at the default ε and at 1e-6.

    panicked at crates/mesh/src/chords.rs:987:14:
    a line off a ruling has a projected image: Incidence(IncidenceRefusal(Decided { chart: Cylinder, carrier: Line, why: "the line's points are not on the chart (its distance from the chart is past the band somewhere in its span)", margin: Some(Past(MarginDiag(Value(1.9998507355928981e-10, ..

By arithmetic: the row's new fixture is a line from (1, 0, 0) along (0, 1e-4, 1) over t in [−0.2, 0.2] on the unit cylinder. At its ends it stands √(1 + (2e-5)²) − 1 = 2.0e-10 off the cylinder: inside the band at ε 1e-9 and 1e-6, past it at 1e-12. So `chart_pcurve_over(..).expect(..)` panics before the row reaches the assertion it exists for (a line's projected row is refused).

## What to do

1. A fixture that is on the chart at every ε row the gate runs, if one exists: a tilt small enough that the ends stand under the band at 1e-12 while the image is still a projected line (say what the image's kind is at each ε; if a smaller tilt reads as a ruling's own image and not a projected one, that is the answer to "does one exist"). Failing that, the row stands down loudly off the ε where its fixture is not a body of the chart (`test_utils::loud_skip_marker!`), and says why at the site. Not a silent early return.
2. **The class**: every row this unit added or edited, read for a fixture or a pin that depends on ε. Your slow rows stand down off 1e-9 by design; the fast ones run at three ε on the gate. Run the unit's fast rows at ε 1e-6 and 1e-12 locally before the next push and say so.
3. In the PR body: the red, its cause and the cure, under its own heading.

For the record, from the same hosted job: every slow row of the unit that it selected passed at the default ε (the seven `spline_section_trims` rows, the two `quadric_pair_sections` rows, the reach row with its new assertion); the job was then cancelled at six hours inside `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`, a row the diff does not change (main's slowness, fixed since).
