---
id: an-n-ary-operation-holds-every-fold-steps-whole-body-until-it-ends
kind: issue
title: An n-ary operation holds every fold step's whole body until it ends, so its memory grows as the square of its members: 12.8 GB for a plate of 600 round holes
status: open
opened: 2026-12-27
priority: P2
---


Found by the measurement lane of what a step of each cap costs, 2026-12-27, and measured on main at `63f2a17db78`, with nothing of the lane's in the build.

## What

`topo::nary_boolean` keeps each fold step's result whole (`NaryStep::body`, `crates/topo/src/boolean/nary.rs:295`; pushed at `:926`) in `NaryRun::steps` (`:338`) until the run is dropped. Step `k`'s body is the accumulation after `k` tools, so a subtract of `n` tools holds `n` bodies that grow by its tools' faces: memory as `n²`.

A block less `n` round holes, each tool a cylinder of two arcs through it, at `f64` and ε 1e-9, in release with debug-assertions on, on one 16 GB machine with nothing else running:

| holes | as one `nary_boolean`: peak RSS | time | as `n` calls of `subtract`: peak RSS | time |
|---|---|---|---|---|
| 100 | 440 MB | 12 s | 65 MB | 9 s |
| 400 | 5,797 MB | 154 s | 136 MB | 137 s |
| 600 | 12,832 MB | 334 s | 193 MB | 326 s |

**What holds it**, by dropping one part of the finished run after another and reading the RSS, at 600 holes: 12,807 MB with all held; 12,735 without the steps' `holdings`, `parts` and `restated`; **237 without the steps before the last**; 157 without the judgements too. So 12.5 GB is the bodies of the steps before the last, with what a `BooleanBody` holds beside its body. Which part of a `BooleanBody` weighs most was not looked at.

At 400 holes the same: 5,755 MB to 171.

## Who reads them

- The fold itself reads only the step before (`acc`, `crates/topo/src/boolean/nary.rs:876`).
- The evaluator takes the finished `NaryRun` (`crates/editor-core/src/eval/wire.rs:6257`) and names every judgement and step in the order run, after all have run, so that the first defect in that order is the one announced. So a document's drill of many holes should hold as much. That was read in the code and not measured.

Beside it: `a-unions-fold-gates-the-whole-accumulation-at-every-step`, the time of the same fold.
