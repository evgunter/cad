---
id: start-is-said-legal-wherever-a-position-goes-but-centres-cannot-hold-it
kind: issue
title: PATHS-DESIGN §2 says Start is legal wherever a position argument goes, but Center.c, Via.q and Circle.centre are [S; 2] and cannot hold it
status: closed
opened: 2026-11-02
priority: P4
cost: C
branch: embedsmooth/quick-smallrefusals
closed: 2026-12-26
pr: 11475
---

Found by a designer weighing `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts`
(2026-11-02); filed by the VSEAM orchestrator.

`docs/PATHS-DESIGN.md` §2 says `Start` "is legal wherever a … position
argument goes". In editor-core, `ProgramArcData::Center.c`, `Via.q` and
`LoopProgram::Circle.centre` are `[S; 2]`, so they cannot hold it, and
the code accepts `Start` only as a target. Either the sentence narrows
to targets, or the in-profile reference design (which proposes `Start`
as a centre) makes it true. Wait on that row's ruling before editing.

## Closed

The sentence is no longer on the page. PR 9932 replaced the passage that said where `Start` is legal, and by then it read "wherever a target goes". The ruling that this row waited for has come: a centre reads an earlier piece as a `Point2` (PATHS-DESIGN §1b, PR 6289), and the entry is read as a `Vertex` (PR 11422). What the code still lacks is in the page's *Not yet* table and in `work/selfref/a-profile-program-refers-to-its-entry-and-its-own-copy.md`. The doc comment on the kernel's `Start` (`crates/profile/src/path.rs`) made the same claim, and now says targets only. The design page is not edited.
