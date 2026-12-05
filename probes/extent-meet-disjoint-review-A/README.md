Review A's mutants of PR 8306 at 0cce836. Apply one at a time, then
`cargo nextest run -p topo --lib clearance::extent_rows` (dev, opt-level 1).

- m1: `Meet::Enclosed` meets by `Real::meet_readings` (8266's loud meet): red, 2 rows (panic).
- m2: a disjoint pair takes the holder's enclosure: red, `…_keeps_its_own_end` and `a_corner_on_a_chart_with_a_singular_set_is_recorded_by_its_vertex`.
- m3: `Meet::Enclosed` never meets (as `Meet::Not`): red, `a_monotone_row_entering_from_a_held_line_ends_on_the_line` and `the_closing_joint_of_a_lift_that_winds_is_not_met`.
