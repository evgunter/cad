---
id: a-shallow-rise-beside-a-level-stretch-keeps-the-branch-certificate-running
kind: issue
title: A branch across a rise of 0.003 to 0.01 eps over a hundredth of the wall gets no answer in 40 minutes and over 4 GB
status: open
opened: 2026-12-26
priority: P2
---

Found by the lane of PR 10853, whose own rows do not reach it.

The plane is level and the wall is a quadratic in x, 1 wide and straight in y,
level to x = 0.4. From there it rises by `top·ε` over nine tenths of a gap
0.01 wide, then drops `100·ε` past the plane and is back on it at the gap's
end, with knots inside that gap. The probe asked `ssi::ends` which crossing
ends the branch, then certified the arc to it (`Ends::finish`). At ε 1e-9, a
dip of 100 ε:

| rise | answer |
|---|---|
| 0.003 ε, 0.01 ε | none in 40 minutes, over 4 GB of memory each; stopped |
| 0.03 ε | refused, `CertificateEscalated`, in 4 s |

With a dip of 1 or 10 ε, all three rises refuse in 3 to 4 s. Which of the two
calls does not end was not found.

Done when both walls answer or refuse in seconds, by a bound on the work.
