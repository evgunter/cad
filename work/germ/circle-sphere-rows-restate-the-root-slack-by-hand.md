---
id: circle-sphere-rows-restate-the-root-slack-by-hand
kind: issue
title: circle_sphere_rows' SlackTerms restates harmonic_roots_as's root-slack formula by hand
status: closed
opened: 2026-12-12
closed: 2026-12-26
branch: oneround/conic-root-slacks
---


Filed by ONEROUND's U1 (PR 9010's fix pass, 2026-12-12), from the
review of PR 9010 (its Style 3).

`crates/geom-brep/src/curve_face/conic_quadric/circle_sphere_rows.rs`,
`SlackTerms::of` and `full`: the row
`each_term_of_the_root_slack_decides_a_pose` restates
`curve_face::circle_roots::harmonic_roots_as`'s root slack term by term
(the near extreme's error over the slope, the far extreme's share, the
phase's error), so that each pose can set its band between the slack
with and without one term. A change to the door's formula is not seen by
the row's copy of it: the row would keep posing bands for a slack the
door no longer computes.

Owed: the terms read from the door (a test-support split of
`harmonic_roots_as`'s slack into its terms, or the row posed on
`SlackRefused::slack` as the door reports it). The sibling rows of
`circle_roots` (`curve_face/circle_roots.rs`'s tests, and
`curve_face/window_rows.rs`'s first-harmonic rows) show where the door's
own reading is already read back.

## Closed

The slack and the row that restated it are both gone
(`a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol`).
