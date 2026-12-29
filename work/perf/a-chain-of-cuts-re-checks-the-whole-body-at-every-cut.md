---
id: a-chain-of-cuts-re-checks-the-whole-body-at-every-cut
kind: issue
title: cutting holes one after another costs far more than the holes: every cut re-checks the whole body
status: dispatched
opened: 2026-12-23
priority: P0
cost: X
points: 20
design: true
refs: [a-finish-carries-the-embedding-facts-of-unchanged-face-pairs, a-unions-fold-of-a-family-grows-faster-than-its-members, every-cut-describes-every-recorded-skips-edges-again, naming-a-boolean-chain-is-theta-names-per-step]
branch: perf/cut-quadratics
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
from 50 to 100 costs about six times as much. With a prior evaluation,
one more hole at the end of the 50-hole chain takes 0.39 s. An edit to an
earlier hole runs every later cut again, each on the whole body.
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

## Profile

One more cut on the plate, counted in instructions (callgrind) on main
`51a5f73960`, one thread, assertions off:

| holes already there | before | each face's ball read once a sweep |
|---|---:|---:|
| 24 | 985M | 558M |
| 99 | 8,928M | 2,638M |

Before, 58% of the 99-hole cut was the at-rest gate (`structural_via` →
`tier3_local_checks_marked`) and 30% `finish_output`. 47% in all was
`carrier_pair_decided`, in the merge scan and in check 12: every pair of
faces across an edge read both faces' balls and boundary pieces again,
and the plate's two caps stand in a pair with every hole. The merge
scan, check 12 and the census's carrier sweeps now read each face's ball
once. Every caller of the face-pair door reads boundary pieces only for
two planes that the ladder has read as one, and after it. So the log of
decisions changes, and no verdict does: those sweeps log a ball's
decisions once, a pair that is not two such planes logs none of its
pieces', and a glue pair of one plane logs its pieces' after the
ladder's.

Not converted, though each reads one face against many: the glue door's
`own` and `uncut` (`boolean/glue.rs`, per edge) and its scan of cross
pairs, `parents_distinct_from` (`boolean/reduce.rs`, per edge and face),
and `apart_in_plane` (`census/in_plane.rs`, per face pair).

Then two costs that grew with the square of the holes were taken out
(2026-12-24), and a square at `f64` was inlined before them:

| holes already there | before the two | after | |
|---|---:|---:|---:|
| 24 | 524M | 492M | −6% |
| 99 | 2,414M | 1,932M | −20% |
| 199 (a taller plate) | 5,990M | 4,094M | −32% |

With main of 2026-12-24 (`e8d662c96e`) on both sides, 24 holes read 475M
before and 444M after, and 99 read 2,217M and 1,737M (−22%). The tables
below are the first count's.

- **The merge copied the whole body for each hole**, to learn that gluing
  the hole's two half walls would close the cylinder's period. That is now
  read off the walls' own edges (`Body::closes_its_period`), and the copy
  is made only for a curved run the read cannot settle.
- **Each edge's wedge lever read every station of both its faces**, so a
  cap's were read once an edge. The stations are held in blocks, each in a
  ball, and only a block that can hold the farthest is read
  (`geom-brep`'s `extent/far_points.rs`).

**What one cut costs now**, callees included, so the lines overlap. The
exponent is the growth from 99 to 199 holes: 1 is linear, 2 the square.

| | 24 | 99 | 199 | exponent |
|---|---:|---:|---:|---:|
| the cut | 493M | 1,868M | 3,732M | 0.99 |
| the at-rest gate | 226M | 900M | 1,822M | 1.01 |
| `finish_output` | 73M | 287M | 593M | 1.04 |
| of it, `describe_minted_edges` | 66M | 260M | 537M | 1.04 |
| `bool_connect` | 105M | 356M | 717M | 1.00 |
| `contact_over`, the edge wedges' classes | 143M | 529M | 1,051M | 0.98 |
| the merge scan and check 12's trial merge | 13M | 51M | 103M | 1.02 |

The first, third and fourth lines are counted after the description pass
walks each face once, on a plate rebuilt from the text above; before that
change the whole cut read within 2% there of what it read when the other
lines were counted, and `bool_connect` up to 10% higher.

Nothing large grows with the square now. `describe_minted_edges` describes
the edges of every old hole again
(`every-cut-describes-every-recorded-skips-edges-again`); it walked the
plate's faces for each edge, 418M at 199 holes, and walks each once.
What is left of that square is the fold over a face's points for each
edge's reach, 28M at 199
(`wedge-reach-folds-a-faces-whole-boundary-per-edge`, SHELL). `contact_over`
is not the join's: tier 3 and the edges' certification call it, once for
each edge's wedge. Nothing else past 1% of the 199-hole cut grows with an
exponent over 1.5.

**The join** is point-in-solid questions: of `bool_connect`'s 356M at 99
holes, 326M is eight of them (`resolve_roles_geometric`), and each reads
every face of the body. 226M of that sizes the aim from every face's
cover (`selection_ball`), and 84M asks each face whether it holds the
point. The joining itself is 27M.

**Tier 3 at 99 holes**, 623M, by the call each check makes, so what is
inlined is not counted: check 2 (each edge certified again) 206M, check 4
(each edge's wedge) 180M, check 9 (rings, and loops against themselves)
127M, check 12 (faces that should be one) 43M, check 8 (stored pcurves)
30M, checks 3, 5 and 6 20M in all. Check 7 (the volume's sign) is beside
it in the gate, 248M.

**The copies of the whole body** are 5M of the cut and the tier 1 sweeps
15M, both linear.

A cut that costs in proportion to the holes still makes
a chain that costs their square, which is what the carry and the grouping
below are for.

## Two answers, which compose

The first is the design now (DESIGN `[operations.local]`, Ev, PR 10510).
The second is not built: a door that costs the whole body is its only
reason, and it would be a second way to compute what the chain defines.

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
| the names | wraps every one (how they are named is the question of PR 10510) |
| storage | copies both operands |
| tier 1 at the door's end (DESIGN `[topology.operators]`) | reads every cell's keys |

The last two read no geometry and take no decision. Measure them before
changing either.

## Do first

Price the naming (`naming-a-boolean-chain-is-theta-names-per-step`)
beside the checks and the join, which the profile splits.

## Done when

100 cuts on the witness cost in proportion to 10, each result is still
checked, and a bench row holds it.

## Cost

20 points: the profile (2), the carry for the per-face checks and the
face-pair compare with its soundness argument (8), and the grouping with
its design, names and refusals (10). Split it once the profile is in.

## A curved witness (SECT, 2026-12-24)

A small brick united onto a far planar cap of an earlier result, where it
touches nothing curved. `--release`, default ε, a throwaway timer on main
as of PR 10528:

| the earlier result | its own operation | the second one |
|---|---|---|
| unit ball ∪ rod off its axis (fitted section curves) | 2.45 s | **1.36 s** |
| unit ball ∪ brick (circles) | 0.02 s | 0.01 s |
| unit ball ∪ coaxial rod (circles) | 0.01 s | 0.01 s |
| torus ∖ brick (spiric ovals) | 0.05 s | 0.03 s |

So one pair of fitted section curves that the operation does not reach costs
each later operation over a second. (SECT orchestrator)

**2026-12-25: a point's side reads what is near it (PR 10657, merged).**
One more hole costs 380M instructions at 24 holes, 1,440M at 99 and
2,878M at 199, which is 15% less at each. So it still grows with the
holes.

**2026-12-26: an operation's other searches start at the same boxes (PR
11100).** One more hole is 5% cheaper at 24, 99 and 199 holes, 1,356M
instructions at 99.

**2026-12-26: a finish reads each face's region once.** One more hole is
3.7% cheaper at 24, 99 and 199 holes, 1,340M instructions at 99 (1,392M
without it on the same main). It came before
`a-result-boxes-its-operands-unchanged-faces-again`, which was measured to
save under 1% here, so that row is P2 and waits on the per-edge carry.

**The operation's other searches start at the boxes**
(`an-operations-other-searches-box-every-face-again`). One more hole costs
358M instructions at 24 holes, 1,356M at 99 and 2,717M at 199, 5% less at
each than on main `880b51a8a4e`. None of those searches grows with the
holes any more. The largest reader left in the boolean's own stage is
`a-glued-pair-reads-every-ring-of-its-two-faces`.
