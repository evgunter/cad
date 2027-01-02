---
id: a-tapped-hole-refuses-at-a-tolerance-coarser-than-1e-8
kind: issue
title: A tapped hole's cut refuses at a tolerance of 1e-7 or coarser
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`pncad::thread` taps a hole as wide as the size's diameter less its pitch and
plus the clearance. With 0.05 mm of clearance, all 23 sizes of the coarse
table are built at 1e-9 and at 1e-8, and all 23 are refused at 1e-7. A shank
of every size is cut at 1e-9, 1e-8, 1e-7 and 1e-6.

An M6 and an M8 at 1e-6, in a hole without the clearance added, by the
clearance on the diameter:

| clearance, mm | what refuses |
|---|---|
| 0 | `PierceCurvature` on the M6, `BoundaryMeeting` on the M8 |
| 0.01, 0.02, 0.03, 0.04 | `PierceCurvature` |
| 0.05 | `Containment` on the M6, `PierceCurvature` on the M8 |
| 0.1 | `ScrewStand` |
| 0.15 | nothing, but the hole is then narrower than the thread leaves it |

**What a person is told** names the cut and the tolerance, and not the hole,
and its way out falls short. An M6 at 1e-6 is told to tighten the tolerance
below 2.918e-7, and is refused again at 1e-7. An M8 at 1e-6 is told to move
the parts, and nothing of a tolerance. `docs/GUIDE.md` 3.4 names the tolerance
that works.

The distance from the tap's deepest flat to the drilled wall is not the whole
of it. `PierceCurvature` reads a lower margin of 2.94 to 2.97 micrometres on
the M6 however large the clearance is from 0 to 0.04 mm, inside a band that
reaches to 10 micrometres.

`work/finethread/a-thread-is-seldom-cut-at-a-loose-tolerance.md` has the same
refusal of any cylinder that cuts a thread's flanks, and a likely cause.

The first thing to try is this cut after PR 12428, which makes a thread's
crest and root true cylinders, with the tap's crest or root flush with the
drilled wall and not beside it.

`a_hole_is_threaded_from_its_far_face_at_two_sizes` (`crates/pncad/tests/all.rs`)
holds the refusal, so it cannot become a wrong body unseen.
