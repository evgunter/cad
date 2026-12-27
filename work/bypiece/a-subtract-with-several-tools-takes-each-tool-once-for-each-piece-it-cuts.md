---
id: a-subtract-with-several-tools-takes-each-tool-once-for-each-piece-it-cuts
kind: issue
title: A subtract with several tools takes each tool once for each piece of its from, so a tool's gate is counted that many times
status: open
opened: 2026-12-25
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
