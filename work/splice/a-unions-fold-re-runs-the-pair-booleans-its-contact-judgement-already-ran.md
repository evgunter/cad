---
id: a-unions-fold-re-runs-the-pair-booleans-its-contact-judgement-already-ran
kind: issue
title: A union's fold re-runs every pair boolean its contact judgement already ran, so the joined teapot costs twice its joins
status: open
opened: 2026-12-06
priority: P1
cost: M
---

Filed by the SPLICE unit that ships the joined teapot (branch
`splice/teapot-joined-pot`, PR 8540). Filed here because no one program
holds `crates/topo/src/boolean/nary.rs`: twelve claim it.

## What

`Node::Union { members: [vessel, handle, spout] }` (`demos/tour/src/teapot.rs`
`build_doc`) runs four union booleans for two joins. Its contact judgement
(`topo::boolean::nary` `judged_pairs`, `Node::Union`'s doc "Contact") runs the
pair boolean of every two members whose hulls meet: vessel ∪ handle and
vessel ∪ spout. The fold then runs vessel ∪ handle again, and folds the spout
onto that result. Nothing a judged pair built is reused by the fold.

Measured 2026-12-06 (local release, one run per cell, main at `2202db67a`):
the document holding only the three-member union evaluates in 773 s at ε
1e-9 and 310 s at 1e-6. The same document holding instead
`(handle ∪ vessel)` and `(handle ∪ vessel) ∪ spout` as two nodes evaluates in
185 s at 1e-6. Hosted, the teapot scene's evaluation went from 8.7 min to
22.3 min on the render runner (render.yml runs 47614673529 on main and
47637079448 on the branch). Two more costs come from drawing the joined body
rather than its parts: tier 3 at 9.5 min, and the STEP export at 4.3 min.
The gallery document evaluates the union again: 1051 s locally at 1e-9.
Then `run_checks` spends 595 s on it, finding 40 unproven coincidences. That
step took 33 min hosted, against 23 s on main. The viewer's gallery probe
evaluates the document once more. With all of it, the render's
`scene inputs` job outgrew its 75-minute stop twice (runs 47637079448 and
47645373908, the second at a 130-minute stop). PR 8540 raises the stop to
200 minutes; the job ran about 70 minutes on main.

## Fix

Let the fold take a judged pair's result where the fold step is that pair:
the first step of a fold whose first two members were judged is exactly
that judgement. A second spelling of the gain is a memo of pair booleans
across nodes, since the scene also builds `handle ∪ vessel` as a node of its
own. Then re-time the teapot scene and lower `scene-inputs`'
`timeout-minutes` in `.github/workflows/render.yml` to match. A separate
question with its own owner: should `run_checks`' unproven-coincidence pass
take half as long as the evaluation it reads?
