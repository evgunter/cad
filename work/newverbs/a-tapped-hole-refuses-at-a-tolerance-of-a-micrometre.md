---
id: a-tapped-hole-refuses-at-a-tolerance-of-a-micrometre
kind: issue
title: A tapped hole's cut refuses at a tolerance of 1e-6
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`pncad::thread` taps a hole of the size's diameter less its pitch, which is
the drill a shop takes. At a tolerance of 1e-6 the cut is refused, on an M6
and on an M8, and at 1e-9 and 1.37e-12 it is built.

With 0.05 mm of clearance the M6 thread's root stands 2.4837 mm from the
axis and the drilled wall 2.5 mm, so the two are 16 micrometres apart. The
band at 1e-6 reaches to 10 micrometres, and a decision between them lands in
it: `SplineTrimRead::Side` at 8.5 micrometres on the M6.

The first thing to try is this cut after PR 12428, which makes a thread's
crest and root true cylinders, with the tap's crest or root flush with the
drilled wall and not beside it.

`a_hole_is_threaded_from_its_far_face_at_two_sizes` (`crates/pncad/tests/all.rs`)
holds the refusal, so it cannot become a wrong body unseen.
