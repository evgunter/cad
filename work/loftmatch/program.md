---
id: loftmatch
kind: program
title: LOFTMATCH — a loft says which point of one section joins which point of the next
status: ready
opened: 2026-12-22
group: kernel/sweep/loft
prefix: loftmatch/
tag: (LOFTMATCH orchestrator)
paths: [crates/sweep/src/skin.rs, crates/sweep/src/loft.rs, crates/sweep/src/loft/*, crates/sweep/README.md]
keep_out: [split off from UX on 2026-12-22 because its build is kernel work (Ev on PR 9154), LATHE and CARVEREST hold the loft's caps and its input checks and its arc walls on the same files and INLANE the scalar its values are held in - run scripts/work.py territory on your branch and announce the seam in the PR where the changes are coupled, a new role for a wall or a seam is read by crates/editor-core/src/names so announce it on the log of whoever holds that ground]
---

**A loft states its correspondence.** Which point of one section joins
which point of the next is written on the loft as its match. The kernel
supplies none and guesses none. The rule is the sweep README's paragraph
on a loft's correspondence, decided on PR 9154.

Charter and order: `work/loftmatch/plan.md`; narrative in
`work/loftmatch/log.md`.
