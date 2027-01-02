---
id: a-subtract-with-several-tools-takes-each-tool-once-for-each-piece-it-cuts
kind: issue
title: A subtract with several tools takes each tool once for each piece of its from, so a tool's gate is counted that many times
status: closed
opened: 2026-12-25
closed: 2027-01-02
priority: P3
---

Found by reading, in the second review of PR 10874; not run.

`combine_members` (`crates/editor-core/src/eval/wire.rs`) distributes over the
first member that holds pieces: it calls itself once for each piece, and each
call folds the whole list, whose `fold_members` takes every member again
(`m.taken(tol)`). So where the body that is cut has *n* pieces and there are
two tools or more, each tool is taken *n* times. An intersect over a member
with pieces takes its other members *n* times in the same way. A subtract
with one tool takes it once, before it distributes (`wire_subtract`: "The tool
taken in its own frame, once").

A tool that is a union has its gate's decisions entered at each take
(`topo::AtRestPolicy::take`, F34 in `docs/predicate-dimension-audit.md`), so
the node's log and its symbolic record hold that gate *n* times. The answer is
right. The count follows how the op is carried out and not what it reads, and
at the box scalars a sweep's leaf is finished *n* times as well.

**Done** when each member is taken once for the node, whatever holds pieces,
with a row that counts the takes.

## Closed (2027-01-02): nothing is taken any more

The box-scalar sweep-leaf switch is deleted (`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`). A value holds
a finished body at every scalar, so an operand is read as it is: no take, no finish at it, and no gate's decisions
entered again on the reader's log (`a_gathers_record_is_its_doors_at_every_lane_and_no_reader_repeats_it`). By reading:
no row moves a count for a cut body of several pieces.
