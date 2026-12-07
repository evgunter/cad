---
id: a-chart-face-pinched-at-a-vertex-by-four-coordinate-line-edges-is-untraced
kind: issue
title: A chart face whose loop passes a vertex twice, four coordinate-line edges there, is untraced: the plane's two-visit reading has no chart twin
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

PR 8651 (`embedcorner/pinched-plane-vertex`) reads a **plane** face whose loop passes a vertex twice, with four line edges there. `present_plane`'s final arm reads it as the loop's two visits, each through `pieces`, as `Presentation::Sectors`. A walk that is not two visits refuses `Structural`.

Its lane reported a blind spot it did not trace: a **chart** face (`present_chart`, in `crates/topo/src/injective.rs`) pinched the same way, by four coordinate-line edges at one vertex. No fixture or witness of that shape is known.

What a cold lane needs to establish:
- Is the shape reachable from a built body: a swept or ruled face whose loop passes a vertex twice along coordinate lines?
- What does `present_chart` return there today? `Local` at every depth would split the pair to the depth floor, which is the plane row's defect. Something worse is possible.
- If it is reachable, the plane's two-visit reading (PR 8651's `Sectors` arm and its soundness argument) is the template. The typing, `Structural` where no reading reads, carries over either way.

The PR 8651 reviewers (round 1, briefs/review-pinched-plane-vertex.md claim 8) were asked whether it is reachable and what it returns today. Add their answer here.
