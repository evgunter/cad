---
id: the-lanes-files-cut-cylinder-row-holds-any-pr-that-edits-it-forty-one-minutes
kind: issue
title: the_lanes_record_alike_at_the_nominal_interval's cut_cylinder row takes 41 min hosted, so any PR that edits that file holds its gate past the 25-min bar
status: open
opened: 2026-12-20
priority: P4
cost: E
---


The per-PR slow set runs every slow-set row of a test file the PR
edits. In `crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`
the `witnesses!` rows `cut_cylinder` and `die_composed_tour` (one lane
each at the nominal, the box lane at zero width) took **2,446 s** and
**684 s** on the hosted slow set of PR 8459's run 50548322793
(`die` 44 s), so any PR that edits that file holds its `gate ok` about 41
minutes on `cut_cylinder` alone, against the 25-minute bar for a
geom/topo diff. The file's slow-set comment in `.config/nextest.toml`
still reads "53 s ... the_lanes_record_alike_at_the_nominal_interval::*".

Locally a stack sample of `cut_cylinder`'s box lane sat in the identity
ladder (`sym::discharge_in` → `rungs`) under topo's tied-vertex check
(`topo::tied_vertex::tied` → `decide_sign`) every time, not in the read
door (zero width: the door never opens).

The ways out are the read door's (PR 8459): a file of their own for the
two slowest witnesses, so edits to the rest do not run them, or a
smaller witness for what each row holds; and the cost itself is the
symbolic lane's on that body, which a row of its own could chase.
(BOXFINISH read-door lane)
