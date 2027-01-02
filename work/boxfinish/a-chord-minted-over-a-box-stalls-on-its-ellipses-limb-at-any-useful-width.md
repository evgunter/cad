---
id: a-chord-minted-over-a-box-stalls-on-its-ellipses-limb-at-any-useful-width
kind: issue
title: A cut's chord whose ellipse crosses a wall's seam is refused over any box wider than about eps, on SectionLimbRead::HullSup
status: closed
opened: 2026-12-25
closed: 2027-01-02
pr: 11896
priority: P2
cost: M
---

Measured on main `f485a5d12b8`, eps 1e-9, `topo::splitting::split` at
`Sym<Interval>`, while working
`work/boxfinish/an-edge-join-over-a-box-walks-where-its-witness-carries-so-a-cut-that-touches-a-rim-is-left-open.md`.

**Pose.** The unit cylinder of two half-circle arcs, its height 1 over a box,
cut by the plane that touches its bottom rim at azimuth 0.4, leaning 0.1 off the
wall's tangent plane there. The section's ellipse crosses the seam at azimuth 0.

It splits with the height over +-1e-12. At +-1e-7, 1e-6 and 1e-5 it refuses,
minting a chord: `DescriptionUncertified`, `AnalyticRung3(Stalled)` on
`geom_brep::SectionLimbRead::HullSup`, whose margin is `[0, 0.49 w]` for a height
over +-w, against a zero of 1e-9. So by that margin only a box of about eps
certifies, and bisection does not reach it.

**Where the route parts.** At verdict 990 the witness logs
`WithinBandRead::Within` and the box `WithinBandRead::SecondHarmonic`, a choice.
So even a box that got past the stall would part there. Which of the two is the
cause is not looked at.

**Not the same as the edge join's**: this is before any join. The pose
(0.7, 0.4), which crosses the seam too, refuses a chord only at +-1e-5, on
`CertifyRead::EndpointEnd` at 1.1e-9 against 1e-9. That narrows with the box, and
at +-1e-6 the chords mint.

## Cured by PR 11896

The pose above, a lean of 0.1 at azimuth 0.4, splits at +-1e-6 and +-1e-5 with nothing open, on the verdicts of its witness. What stays is
the other pose, (0.7, 0.4), a lean of 0.7, at +-1e-5:
`work/boxwidth/a-tilted-cuts-chord-leaves-its-end-undecided-over-a-height-of-ten-microns.md`.
