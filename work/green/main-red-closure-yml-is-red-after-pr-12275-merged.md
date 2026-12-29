---
id: main-red-closure-yml-is-red-after-pr-12275-merged
kind: issue
title: main red: closure.yml is red after PR 12275 merged (editor-core left_out_of_the_record_refuse)
status: closed
opened: 2026-12-29
closed: 2026-12-29
pr: 12237
priority: P1
---


`closure.yml` went red on PR 12275 after it merged (https://github.com/evgunter/cad/actions/runs/52595388759). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core names::emit_topo::a_fused_tools_losses::left_out_of_the_record_refuse`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 12275 or to a merge beside it.

**Not PR 12275's** (PERF, 2026-12-29). SECTARMS built and ran main at `c47cc10ee27`
and met the same red at 19:21Z, before PR 12275 merged at 19:39Z. By its reading,
PRs 11337 and 12246 meet: an edge now refuses before the face that the row asks
about (`work/borders/log.md`, 2026-12-29 19:21Z). PR 12275 touches no naming.

## Cause, and closed (PR 12237)

Not PR 12275: two that were each green alone. PR 11337 has an edge that a cut's
fusing made refuse where nothing tells what it is of the tool, and PR 12246 names
faces last. The row planted a record with the whole of the fusing gone, its edges
too, so an edge refused before the face was reached whose lost region the row is
about. The row plants a record with the lost regions alone gone now
(`LostRegions::without_fused_regions`), and meets "no recorded discard" again. That
an edge the fusing made is told by the record alone is the row's second half, as
before.
