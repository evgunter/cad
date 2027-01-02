---
id: the-line-and-cone-doors-review-left-five-small-things
kind: issue
title: The review of the line and cone door left five small things: a topo row that tests nothing it names, and four of style
status: open
opened: 2027-01-02
priority: P3
cost: E
refs: [11982, 12440]
---

The review of PR 11982 left these, and PR 12440 took that PR in at 6ba8b882678, before its fix pass. Each was still so
at 0cc38ed46ac. They wait for PR 12440 to be in.

1. **A `topo` row that tests nothing it names.** `solid_contain::partial_rows`,
   `a_trimmable_cones_generator_rung_is_levered_over_its_balls_run`, says that it is red with the face's ball read at
   half its radius. The one-way test now answers its ray ahead of the lead, over either run.
2. `line_method`'s match on how a line crosses a cone ends in a wildcard, so a form added later reads two roots.
3. `cone_root` asks `one_way` with a factor of one to get its least slope alone, and what it says of the margin means
   nothing.
4. `Answers::Moot` says two things: that no member can be shown the bound, and that the reader answers alike either way.
   The second rests on a comment that names two functions of `topo`, which a third caller would not know of.
5. `bool2_r2_probes.rs`, `r2_generator_parallel_schedule_member`, still says that the arm abandons a ray parallel to a
   generator.

**A start**, on `boxfinish/parallel-root-probe-fix` at 0df5303e342a, written for the code before PR 12440: a row in place
of (1) that is red with the ball halved by its own arithmetic, `Denied` and `Alike` for (4) with a parameter that the
caller gives, and (2), (3) and (5). Its last commit was never built, and the row in place of (1) never run.
