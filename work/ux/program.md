---
id: ux
kind: program
title: UX — what a person making a part in the viewer trips over
status: active
opened: 2026-12-10
group: gui/viewer
prefix: ux/
tag: (UX orchestrator)
paths: [crates/viewer/src/*, crates/viewer/README.md]
keep_out: [crates/viewer is shared ground with CHROME DOORS FORMWORDS OFFER VGEOM VNEWS and VSEAM by work/README.md's 2026-09-20 rule - run scripts/work.py territory --base origin/main on every branch and announce the seam in the PR where the changes are coupled, the recipe-graph pane's rows are here since GRAPH closed on 2026-12-23 and the-graph-pane-starts-as-a-sliver is the home of the graph's legibility - a row here that needs the graph names it rather than fixing it, a change to what a ratified clause of crates/viewer/GUI-DESIGN.md decides is an ev PR]
---

**What a person making a part in the viewer trips over.** Ev asked
(in chat, 2026-12-10) for the viewer to be driven the way a person
would use it — make some parts, see what goes wrong — because the
GUI is "confusing and hard to use": it is not clear where to find
things, the information sits in the right pane instead of with the
picture, it is hard to see what is wrong when something does not
render because it is invalid, and things that are representable are
unergonomic to make.

The rows here were found by driving the app with
`crates/viewer/examples/drive.rs` (README *Driving it by label*)
through a plate with a hole, a filleted plate, a revolve, a subtract
and a variable-driven width, plus the notes Ev gave in the same chat.
Each row cites the script steps and what the screen read back, so a
lane can replay it. Where a row's fix is a choice rather than a
defect it carries `design: true`.

**The standing rule Ev gave with the findings** (in chat,
2026-12-10): *things should not have defaults unless users are likely
to actually want to keep them.* Several rows are instances of it;
`creation-defaults-the-author-would-not-keep` is the rule's own row.

Plan: `work/ux/plan.md`. Log: `work/ux/log.md`. Lanes are held to
`docs/prompts/implementer-discipline.md`,
`docs/prompts/reviewer-style-lane.md` and `docs/prompts/designer.md`,
handed over by path.
