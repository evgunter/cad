---
id: the-windmill-story-reads-a-space-row-as-a-fault
kind: issue
title: story_assembly's windmill wants every tree row Ok and five rows, but since PR 8567 a new_space() is a row that wears NoResult, so the story is pinned red
status: open
opened: 2026-12-10
priority: P2
cost: E
refs: [8567, 8884]
---

Found by GREEN greening nightly 48479865826 (12-10, viewer app job):
`story_assembly::the_windmill_story` (`crates/viewer/tests/story_assembly.rs`)
panics at its stage-4 sweep `for row in session.tree_rows() { assert_eq!(row.status, RowStatus::Ok) }`
on row 17, `kind: Some("Space")`, `status: NoResult`.

**The merge.** PR 8567 (`graph/space-boxes`, merged 2026-12-06 09:13 as
`b67b21ee83`) made a `new_space()` a row: `c4fa758b5c` ("a space is a box")
narrowed `tree::has_row` to everything but the world, and `c05c3a5621` ("a
space ... wears no status") makes `tree::status_of` answer
`RowStatus::NoResult` for one (`graph::is_new_space`). Every
`SessionOp::AddInstance` inserts a space for its copy (`DocSession::add_instance`,
`crates/viewer/src/session.rs`), so the windmill's four instances bring four
`NoResult` rows. The nightly of 12-06 05:23 (`bc14d9ff0d`) had the story green
and the one of 12-07 05:26 (`059359cd12`) red. The story is in the slow set, so
PR 8567's gate did not run it.

**The move reads as deliberate**: `RowStatus::NoResult`'s doc says it is not a
fault. So the repair is in the test rather than the tree: every sweep in the story
that asserts each of `tree_rows()` reads `RowStatus::Ok` (four of them, and the
gallery copy's) accepts a space's `NoResult`, and the two `rows.len() == 5` counts (the product step and
the reopen) count the spaces or filter to the rows they mean. Those counts were
not reached on the nightly (the story stops at the first sweep), so read them
off a run.

**Pinned** by PR 8884 with `test_utils::pinned_red::row` at every ε on the
panic's text; un-pin it in the PR that repairs the story.

Reproduce (with the pin removed, so the row runs as written):
`cargo nextest run -p viewer --features app --ignore-default-filter -E 'test(=story_assembly::the_windmill_story)'`.
