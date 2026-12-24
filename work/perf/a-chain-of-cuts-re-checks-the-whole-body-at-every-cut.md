---
id: a-chain-of-cuts-re-checks-the-whole-body-at-every-cut
kind: issue
title: cutting holes one after another costs far more than the holes: every cut re-checks the whole body
status: open
opened: 2026-12-23
priority: P0
cost: X
points: 20
design: true
refs: [a-finish-carries-the-embedding-facts-of-unchanged-face-pairs, a-unions-fold-of-a-family-grows-faster-than-its-members, naming-a-boolean-chain-is-theta-names-per-step]
---

Measured on main `312541cf0e` through the Python door, release build, ε 1e-9. Four
cores; `[profile.release]` keeps debug assertions on, so the absolute
times are high.

## Witness

A 110 × 110 × 3 mm plate and N through-holes of radius 2 mm on a grid.

| | 10 | 25 | 50 | 100 |
|---|---:|---:|---:|---:|
| N cuts, one after another | 0.29 s | 1.70 s | 7.94 s | 47 s |
| the N pins united, then one cut | | | 6.76 s | 34.5 s |
| the N holes as loops of one profile | | | | 0.69 s |

So the time for each cut grows with the holes already there: doubling
from 50 to 100 costs about six times as much. Editing is fine: with a
prior evaluation, one more hole on the 50-hole plate takes 0.39 s.
`a-unions-fold-of-a-family-grows-faster-than-its-members` (DOCTAIL)
measures the same shape on a union of blocks that never touch.

## Where it goes

Six stack samples over the 100-hole chain, so a lead and not a profile.
Most fell in the check each operation runs on its whole result:
`topo::boolean::ops::gate` → `validate::structural_via` →
`tier3_local_checks_marked`, `merge_faces::unmerged_pairs` (every pair of
faces, for ones that should be one), and `finish_output` →
`carrier_pair::face_ball`. The rest were in the join. None were in
assertion-only code.

## Two answers, which compose

1. **Carry what did not change.** A cut leaves most faces as they were,
   and they were already checked. Ev has ruled this for the embedding
   question (PR 7101: "finish can trust other finished bodies' caches";
   `a-finish-carries-the-embedding-facts-of-unchanged-face-pairs`). The
   same reasoning reaches the per-face checks and the face-pair compare.
   This helps every boolean, and an edit in the middle of a long recipe.
2. **Group what cannot conflict.** Suggested in chat: operations known
   not to touch each other can be done as one step with one check at the
   end. N cuts whose tools are apart are one cut by N tools. It may reach
   further than holes: a row of fillets on edges that share no face, a
   pattern's members, the parts of an assembly. The pins-then-one-cut row
   above gains little because the pins' own union is a fold with a check
   a step, so grouping has to reach inside the fold.

Grouping needs a proof that the operations are apart (boxes already give
one), the names a chain would have given, and the same refusal, at the
same operation, when one fails.

## The stages that still walk the whole body

DESIGN `[operations.local]` says that none should. Read from the code at
main `312541cf0e`, and not each measured.

| Stage | What it does over the whole body |
|---|---|
| the gate (`tier3_local_checks_marked`, `structural_via`) | takes every check again |
| the output stage (`finish_output`, `unmerged_pairs`) | bounds every face, and compares every pair of faces |
| the join and its contact reads (`bool_connect`) | scans the body's cells for candidates |
| the search for what meets (`face_tree`) | boxes every face and builds a new tree |
| the records (`Holdings::of_records`) | reads every face's holdings |
| the names | wraps every one (`a-cut-renames-every-face-it-keeps`) |
| storage | copies both operands |
| tier 1 at the door's end (DESIGN `[topology.operators]`) | reads every cell's keys |

The last two read no geometry and take no decision. Measure them before
changing either.

## Do first

Profile N = 100 properly and split it between the checks, the join and
the naming (`naming-a-boolean-chain-is-theta-names-per-step`).

## Done when

100 cuts on the witness cost in proportion to 10, each result is still
checked, and a bench row holds it.

## Cost

20 points: the profile (2), the carry for the per-face checks and the
face-pair compare with its soundness argument (8), and the grouping with
its design, names and refusals (10). Split it once the profile is in.
