---
id: a-profile-refused-past-validation-keeps-no-loops
kind: issue
title: a profile refused after it validates (its frame's carriage, a lane's second pass) keeps no loops, so it draws nothing
status: open
opened: 2026-12-13
priority: P3
cost: M
---


## Finding

Found sweeping for `a-profile-edit-that-fails-lands-anyway`. A failed
profile keeps the loops it wrote beside its refusal
(`NodeError::written`), filled where the f64 precompute refuses
(`eval_node_in`, the `wire::prepare_profile` arm, through
`wire::written_loops`). A profile can also fail after that precompute
passes: in `wire::wire_profile`, when the frame it is drawn on refuses
to carry its loops (`trace::OnFrame::carrying`), or on a lane that runs
the second pass (`lane_profile`). Those refusals reach `NodeError`
through `run_op`'s `Err(kind)` arm with `written: None`, so the viewer
draws nothing in the profile's place (`sketch::drawing`), against the
README stand-in paragraph ("a failed profile stands in the same way, as
the loops it writes").

A frame that cannot carry the loops has no place to draw them, so the
open question is what such a profile shows: its loops on the frame's
nominal map, or nothing with the refusal said. Not driven: no GUI route
to a carriage refusal was found.
