---
id: a-line-patchs-crossing-says-its-side-by-signs-on-no-record
kind: issue
title: A line's crossing of a patch is told from its side by signs that are on no record
status: open
opened: 2026-12-25
priority: P2
cost: S
---


**Read, not reproduced.** A line read against a spline patch
(`crates/geom-brep/src/curve_face/line_patch.rs`) finds each crossing with its
`incidence`, the side the line crosses to. That sign is the one every corner
determinant of the cone test shows (`one_to_one`), asked through
`k_stats::prove_one_sided` and never put on the record. What the record holds of
a crossing is the two verdicts that place it inside the span
(`a_readings_record_holds_its_crossings_and_none_of_its_regions`), and they are
the same for a crossing in and a crossing out.

So two leaves of one box whose lines cross the patch at one place in the span,
one in and one out, would leave the same record here, and a leaf where the
crossing has turned would match its witness unless something later says so. A ray
is not exposed: it is an attempt, and its record is the side it answers.

**Not known:** whether every other reader of `incidence` puts its sign, or an
answer that turns with it, on the record; and whether two such leaves can be
built at all, since between the two the line lies along the patch's tangent
plane, where the reading refuses.

Found by asking which one-sided tests drop a sign that tells two answers apart.
`k_stats::proved` keeps its negative sign for that reason, and
`a_question_of_two_ways_says_which_way_it_went` holds it.

**Done when** each reader of `incidence` is listed with what it records, and the
sign is on the record wherever nothing else says which way the line crossed.
