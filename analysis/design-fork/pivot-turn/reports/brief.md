# A design question to weigh before it goes to Ev

You are one of several designers who weigh the same question apart. Read `docs/prompts/designer.md` in full first: it binds this lane, and it says what your report holds. Then read CLAUDE.md, `docs/prompts/ev-pr.md`, and DESIGN `[variables.poses]`, `[placement]`, `[placement.mates]`, `[placement.freedoms]` and `[coincidence.structural]`.

The tree to read is `/root/.local/share/cad-work/read-main/cad`, a checkout of main at 2026-12-29. It is shared with others: change nothing in it, and build nothing (the machine is busy; if you need a number, say which). Do not read anything under `analysis/`, nor any branch of that name, and do not look for the other designers' work. Do not name a model in the report.

## The problem

A CAD document places a copy of a part by mates. A mate equates two poses of one kind, one read off the copy and one read off what it is placed against, and it leaves free what that kind of pose does not say. A pivot (an axis with a point on it, as a circular edge gives) leaves the turn about its axis. That turn is then a number that the person writes.

In the placement editor a person builds a placement by picking pairs of things: this rim on that rim, this face on that face. Each further pair is meant to say more. Since PR 11297 the second pair makes the first mate finer, by cutting its pose with the second pair's on both parts, wherever the kernel has such a cut (`Doc::finer_mate`, `cut_of` in `crates/editor-core/src/pose.rs`).

Two things that people do run out of road there:

1. A bolt with a flat on its head sits in a hole by a rim on a rim. The person then picks the bolt's flat and a ledge beside the hole, to set the two level. It is refused. The panel says that the turn is left, and to remove the pair and set the turn by its number. So the person works out an angle that the two faces already say, and it does not follow when the ledge moves or turns. A keyed shaft, a D-shaped shaft in its hub, a lever set level with an edge, a knob with a pointer are the same.
2. An axis on an axis, then a flat on a flat that runs along that axis (a D-shaped shaft that must still slide) and a flag with an axis are refused too, for what looks like the same reason.

**The question: how should a document say that a second relation ends a freedom that the first one left, when the second says it only in part, or says something besides it?** What does the person mean by such a pair, what does the document then hold, what does it do when the parts change, and when is the person refused? Take care over a flat that stands at another distance from the axis on one part than on the other, which is ordinary, and over which of two opposite turns is meant.

The tracker row is `work/msolve/a-pivot-and-a-flat-make-no-finer-pose.md`. Its first two sections, "As a user meets it" and "Why", state the case. The section after them holds proposals of the lane that found it. They are one candidate and nobody has weighed them: find your own answers first and read it last.

This statement is a hypothesis as well. Check it against the tree, and say if the question is wrong.

## Report

At most 150 lines, by section 5 of `designer.md`, and written so that it can go into a decision document: the recommendation first, then each coherent alternative as a final state with why it lost, any ratified text to change with its new wording and its provenance, your confidence on each, and what the person sees in the two cases above. Your final message is the whole report, and nothing else.
