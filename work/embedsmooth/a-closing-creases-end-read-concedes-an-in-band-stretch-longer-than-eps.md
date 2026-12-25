---
id: a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps
kind: issue
title: A closing crease's end read concedes an in-band stretch longer than ε to the crease
status: closed
opened: 2026-12-20
priority: P1
cost: M
branch: embedsmooth/crease-ends
closed: 2026-12-24
pr: 10403
---


**What happens.** C7 reads an edge's end one order down (Ev, PR 9374
Q4). When a crease closes at an end, the end read concedes the stretch
next to that end to the crease. If the dihedral's margin grows slowly
from the end, that stretch can be far longer than ε while the two faces
there are within ε of each other. Over that stretch, the reader certifies
a crease that D1's stations read as Smooth.

**Probes** (cone fork, designers A and B, reports at
`/root/.local/share/cad-work/cone-fork/report-A.md` and `report-B.md`).
The cone has α = 0.5 with its apex at the origin, and a plane is turned
by θ about a ruling:
- θ = 3.3e-7, span (1e-3, 1): `must_carry_over_edge` returns a definite
  `Transverse`. The margin `sin θ · r(t)` stays in the zero band for
  t < 6.3e-3, a stretch of about 5 mm. Designer B's prototype of the
  cone-arm fix still gives this result, because the concession comes from
  the end rule and not from the arm.
- θ = 1e-3, span (0, 1): D1 reads Smooth at t = 1e-6 on an edge whose
  crease must-carry certifies (designer A's P4′, on main today).

**The question.** How far may an end read's concession reach? One option
bounds it by the band, so that a stretch past ε is refuted as `Mixed`.
The other accepts it as the cost of reading an end one order down. The
end rule is Ev's answer to 9374 Q4, so a change to what it decides goes
to Ev. Weigh this after the cone-arm row lands: its per-piece margin is
the quantity this rule would bound.

**Decided (Ev, PR 9884, 2026-12-23: "yes this sounds good!").** A
crease's sign is a claim about distance. What is left is to build it,
after PR 9707, which rewrites the same reader:
- **Every end is read alike.** Only the lean against the crease's sign
  is conceded, up to ε. The first order not zero there decides. The
  apex special case (`Closes`, the end reading's use of `Ruling::apex`,
  `edge_touching`) goes.
- **A station in an end's approach refutes nothing**, unless it is
  decided against the crease. Check 4's fold and must-carry refuse
  before they ask the reader, so the fold must learn which ends closed.
  Neither designer prototyped this.
- **The lever of the lean** is today's arm until RESTFRONT's
  `check4-meter` lands; then sin θ·min(R, 1/|κ_rel|), as PR 9727
  question 2 reads parallelism.
- **Audit the readers of the crease's sign**; the designers read the
  main ones and ran none.
- **Rows:** two unit cylinders 1e-6 rad apart, from 0.9 mm before, at,
  and 0.9 mm after their tangent point (all creases), and from past
  1 mm before (not a crease); 1e-3 rad on a cone over (1e-6, 1). The
  θ = 3.3e-7 row over (1e-3, 1) becomes a crease on today's meter and a
  tangency on 9727's.

Reports: `analysis/end-concession/` on the branch
`embedsmooth/end-concession-analysis`.

## Closed

PR 10403 builds it, and goes one step on: an edge's ends are not told apart
from the rest of it. The reader takes two lengths of the whole edge, the most
its faces part to each side (`contact::decide_cover`). One past the band and
the other within ε is a crease. Check 4's fold, must-carry and the
`Intersection` certificate's samples ask that reader first. Where the faces
fold, check 4 asks besides whether each stretch short of the band opens from
an end (`contact::opens_from_ends`). The audit of the sign's readers is in the
PR's body. The rows are in `edge_wedge::a_crease_beside_its_ends`,
`contact::tests::an_edge_is_classed_by_two_lengths_of_the_whole_of_it` and
`certify::tests::a_sample_beside_a_closing_end_refuses_no_crease`.
