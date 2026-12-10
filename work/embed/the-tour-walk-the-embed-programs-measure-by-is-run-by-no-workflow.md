---
id: the-tour-walk-the-embed-programs-measure-by-is-run-by-no-workflow
kind: issue
title: The tour walk the EMBED programs name as their measure (demos/tour/examples/embed_walk.rs) is run by no workflow
status: open
opened: 2026-12-09
priority: P2
cost: E
---


## Finding

`work/embedcone/program.md:46` and `work/embedwalk/program.md:31` name the
tour walk (`cargo run --example embed_walk`, `demos/tour/examples/embed_walk.rs`,
PR 7127) as part of their programs' measure. No workflow runs it:

- `.github/workflows/ci.yml:837` lints the tour (`cargo clippy --all-targets`),
  which compiles the example and does not run it;
- `.github/workflows/nightly.yml:351` lints it the same way, `:374` runs the
  tour's nextest suite, and `:379` runs `demo-tour certified` at the other
  ε rows. None of them is the walk.

So a program row that cites the walk as measured is measured only where an
agent ran it by hand, and a PR body that says "the nightly takes it" is
wrong (PR 8806 said so, and was corrected).

## What a fix needs

Either a workflow step that runs the walk and states what it counts (in
the nightly beside the tour suite, or as a `probe.yml` package), or the
programs' measure lines changed to name what is run.
