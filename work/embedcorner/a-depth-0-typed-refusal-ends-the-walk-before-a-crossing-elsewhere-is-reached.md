---
id: a-depth-0-typed-refusal-ends-the-walk-before-a-crossing-elsewhere-is-reached
kind: issue
title: A typed refusal at depth 0 ends the injectivity walk before a Crosses elsewhere in the body is reached, so the verdict a body reads depends on which finding the breadth-first walk meets first
status: open
priority: P2
cost: M
refs: [a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing, a-cell-holding-a-tied-vertex-refuses-second-order-at-once]
opened: 2026-12-03
---


## Finding

Found by EMBEDCORNER's `embedcorner/tied-interim` (PR 8153), on the
census door (`embedcorner/tied-interim-measure`, `measure/tied-interim/head/`:
PR 8153's head against main's walk in one binary).

The injectivity ask ends at its first finding: `clearance.rs`
`refuse_below` returns `Break` under `AtRefusal::End` (`clearance.rs:2236`
at `d2fc32755`; ruled on PR 7309,
`work/embed/a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing.md`).
The walk goes level by level, the frontier loop in `clearance.rs`'s
`walk`. So which finding a body reads depends on depth, not on rank.
The verdict match in `Sweep::run` (`(Some(w), ..) => BoundVerdict::Violated`,
`clearance.rs:1909`) would rank a crossing above a refusal, but it never
sees both.

On main, a pair at a tied vertex refused only at the depth floor, so a
crossing at a shallower depth ended the walk first. A typed refusal at
depth 0 ends it before that crossing is reached. With the tied-vertex
interim placed after the separators, 231 census walks move from `Crosses` to
`Uncertified { Vertex, SecondOrder }`, as an `EdgeClass::End` edge's
depth-0 refusal already does on main.
- Every crossing is at distance ≤ 6e-10.
- Of 299 traced, 97 lie within 1e-6 of a tied vertex and 189 about 0.5
  from any tie, traced on main's walk (`measure/tied-interim/crosses-from-tie.txt`).

## What is to decide

Whether a typed refusal that is certain to recur at every depth (an
end, a tie) should end the ask, or be kept while the walk reads on for a
verified crossing. The latter is the "Later" arm of the PR 7309 ruling.
