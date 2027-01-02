---
id: partorder
kind: program
title: PARTORDER — a body of several parts is named alike whatever the order of its parts, and where two parts meet
status: active
opened: 2026-12-29
group: api/names
prefix: partorder/
tag: (PARTORDER orchestrator)
paths: [crates/editor-core/src/names/emit_union.rs, crates/editor-core/src/names/emit_topo.rs, crates/editor-core/src/names/borders.rs, crates/editor-core/src/eval/site.rs]
keep_out: [opened 2026-12-29 by splitting BORDERS per work/README.md Track size - it stood at 91 points against 30 - every row moved by git mv with its id and body unchanged - BORDERS keeps the rows that its lanes hold and those on curved walls and lands them - its open pull requests may still edit a moved row and a merge of main carries the edit over the move - ground is shared with BORDERS]
---

**The order in which somebody lists the parts of a body means nothing, so no
name may hang on it** (`crates/editor-core/src/names/README.md`, NS1 and N2).
Each row here is a shape where it still does: a union or a cut that is named in
some orders of its parts and refuses in others, a name that says another thing
when the parts are listed the other way round, or a point where parts meet that
no rule names in any order.

BORDERS keeps what its lanes have begun: the cuts by a tool of several parts
(PRs 11316 and 11337 and the points after them), merged walls (PR 11252) and
the points where a part touches itself. What is left of the class is here.

Slate: `work/partorder/plan.md`; narrative in `work/partorder/log.md`.
