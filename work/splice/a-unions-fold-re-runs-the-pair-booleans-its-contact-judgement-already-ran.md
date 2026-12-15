---
id: a-unions-fold-re-runs-the-pair-booleans-its-contact-judgement-already-ran
kind: issue
title: A union's fold re-runs every pair boolean its contact judgement already ran, so the joined teapot costs twice its joins
status: closed
closed: 2026-12-15
opened: 2026-12-06
priority: P1
cost: M
pr: 9310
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
185 s at 1e-6.

Hosted, on the render's `scene inputs` job (render.yml):

| run | teapot evaluation | joined body's tier 3 | its STEP export | job |
|---|---|---|---|---|
| 47614673529 (main) | 8.7 min | — | — | about 70 min |
| 47637079448 | 22.3 min | 9.5 min | 4.3 min | cancelled at the 75-minute stop |
| 47645373908 | 25.5 min | 10.4 min | 4.5 min | cancelled at the 130-minute stop |
| 47669448276 | — | — | — | 111 min, green |

On run 47645373908 the gallery step took 33 min, against 23 s on main.
Locally at 1e-9, that step's teapot document evaluates in 1051 s, and
`run_checks` then spends 595 s on it. The viewer's gallery probe evaluates
the document once more. PR 8540 sets the job's stop to 200 minutes.

## Fix

Let the fold take a judged pair's result where the fold step is that pair:
the first step of a fold whose first two members were judged is exactly
that judgement. A second spelling of the gain is a memo of pair booleans
across nodes, since the scene also builds `handle ∪ vessel` as a node of its
own. Then re-time the teapot scene and lower `scene-inputs`'
`timeout-minutes` in `.github/workflows/render.yml` to match. A separate
question with its own owner: should `run_checks`' unproven-coincidence pass
take half as long as the evaluation it reads?

## 2026-12-07: the fold cannot reuse a judgement as the contract stands

The lane dispatched on this row stopped before building and reported:

- **A fold step is not its pair's judgement.** In an n≥3 run, every fold step is `boolean_op_given(.., (Some(given), clones))`, which is `Verdicts::Given`. Every judgement is `(None, None)`, which is `Verdicts::Decided`. `boolean_reduce_declared_strategy` (`crates/topo/src/boolean/mod.rs`) runs different code for the two:
  - `given_verdicts` vs `verify_glued_contacts`;
  - point touches placed from the given list vs decided;
  - `glue::section_door` records section rows only when Decided;
  - `GluedPair`'s origin, which `census`'s kept side and `one_carrier_glue` read;
  - glue.rs's given-only rim guard.

  So the fold's first step taking a judgement's result would change what it builds. It would also change how `editor-core`'s `fold_members` (wire.rs) reads its rows.
- **A memo of pair booleans across nodes** saves nothing on `gallery_document`, which deletes the scene's two-member unions, and nothing within one node.
- **What would gain** is redefining the fold's first step, where pair (0, 1) is judged in operand order, to *be* that judgement. That saves one of the pot's four booleans. But it contradicts the "Contact" docs (the fold "decides none of its own"). It also contradicts `crates/editor-core/REFERENCES.md`'s DM4: the judgement's cost, "if it becomes a measured performance problem, it is raised to Ev, not optimized around the rule".

This is now a design fork for Ev. Two designers are weighing it before an `[ev]` PR.

**2026-12-07: the fork is with Ev on PR 8684.** The two designers converged:
- a handed verdict builds what deciding it builds;
- the fold's first step is its first two members' judgement wherever that ran in list order (about 205 s → 115 s on the teapot union at 1e-6);
- sharing sections across booleans is rejected (about 4 s of a 90 s boolean).

The next cost is the per-step gate, filed as `a-unions-fold-gates-the-whole-accumulation-at-every-step`.

## Ruled (Ev, PR 8684, 2026-12-14)

DM4 (`crates/editor-core/REFERENCES.md`, "A decision has one form, and is
made once") now holds both decisions of PR 8684:

1. **The fold's first step is its list-order judgement.** Ev: "yes but
   only if it doesn't require weird information flow or weird special
   cases". The build must meet that condition. If the reuse needs a
   channel the fold does not already have (a body routed around the
   door, a second spelling of the step), or a special case beyond "the
   first step's judgement ran in list order", stop and raise it on an
   `[ev]` PR rather than land it.
2. **A handed verdict builds what deciding it builds.** Ev: "sounds
   good". This is the code-health change: the verdict carries its
   deciding reading, so the three handed-vs-decided branches (section
   rows, one-carrier glue, the handed-only rim guard) become one.

2 is separable from 1 and can land first; 1 reads simplest on top of it.

## 2026-12-14: decision 1 fails Ev's condition

Lane H stopped before building. `run_members` (`crates/topo/src/boolean/nary.rs`)
runs `one_description_per_class` after every judgement and before step 1
(nary.rs:827-833). It re-finishes ("wears") each member whose faces a
one-carrier class moves onto the kept description, and step 1 runs on those
worn bodies, while judgement (0, 1) ran on the unworn members. So wherever
members 0 and 1 rest on each other, the judgement is not step 1's
computation. Reusing it needs "only where neither member 0 nor 1 is worn",
a special case beyond "ran in list order". The alternative, judging worn
members, reads the classes before the judgements their verdicts come from.
Per Ev's condition, this goes back to Ev; decision 2 proceeds on its own.

**Ruled (Ev, PR 9292, 2026-12-14): "sounds good".** Decision 1 is dropped and DM4
no longer makes the first step the judgement. The first pair stays paid
twice; the next cost lever is the per-step gate
(`a-unions-fold-gates-the-whole-accumulation-at-every-step`). This row now
holds only decision 2, which SPLICE lane H is building on
`splice/handed-verdict-one-form`; it closes with that PR.

## Closed (2026-12-15)

Decision 2 landed in PR 9310: a handed verdict builds the body and rows that
deciding builds, as far as DM4's "A decision has one form" states today.
The gaps that remain are filed: `a-handed-fold-step-records-no-section-rows`,
`a-handed-junction-carries-no-rim-so-its-ends-are-not-settled`,
`a-margin-bearing-handed-decision-has-a-row-by-convention`, and ONEDOOR's
`a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over`.

The cost this row was filed for stands. Ev dropped the reuse (PR 9292), so
the teapot union still pays its first pair twice, and render.yml's
`scene-inputs` timeout stays as it is. The next lever on that cost is
`a-unions-fold-gates-the-whole-accumulation-at-every-step`.
