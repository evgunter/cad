---
id: a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps
kind: issue
title: A closing crease's end read concedes an in-band stretch longer than ε to the crease
status: dispatched
opened: 2026-12-20
priority: P1
cost: M
design: true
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
