---
id: main-red-a-circles-crossing-of-a-cone-is-missed-at-a-seed
kind: issue
title: main red (fuzz): a circle nearly along a cone's parallel crosses it and the crossing is not met, seed 0x60f75ce347ed6018
status: closed
opened: 2026-12-27
priority: P3
cost: M
branch: oneround/circle-cone-missed-crossing
closed: 2027-01-02
---


`geom-brep curve_face::cone_end_rows::an_arc_aimed_at_a_crossing_of_a_cone_is_answered_truly_or_refused`
draws its poses from a fresh seed on each run. At one seed it is red on main
at `aaf184d809f`, alone:

```
CAD_FUZZ_SEED=0x60f75ce347ed6018 CAD_TOLERANCE_EPS=1.37e-12 \
  cargo nextest run -p geom-brep --lib --profile ci \
  -E 'test(an_arc_aimed_at_a_crossing_of_a_cone_is_answered)'
```

    ε 1e-6: Circle { origin (-0.48287, 0.85023, 0.21489), axis (0.52890, 0.65351,
    -0.54148), radius 0.56567 } against Cone { apex (-0.22099, 0.77661, 0.58995),
    slope 1.03164 } on (3.1347264822997976, 3.532574195640327): the true root
    3.1424266609481033 on the arc is not met

**It is an answer that is wrong, and no refusal**: the reader says that the arc
meets the cone nowhere there, and it does. The circle's axis leans about 2e-4
from the cone's, and the root is 0.0077 rad inside the arc's start. Not looked
into further. Met on PR 10460's hosted run, which has no part in it.

**Closes when** the crossing is met or the pose is refused, and the seed is a
row of its own.

## Moved to ONEROUND (2026-12-27, GREEN, lane A, round 12)

Red at this seed on main `8d9204a1f14` at each of the row's ε (the test runs
all three itself; the stop is the 1e-6 pose above), and red alike on the
merge that added the test, ONEROUND's PR 11711 (`bd5841b8f6a`, branch
`oneround/conic-root-slacks`). So no merge moved it: the reading has missed this crossing since
the row was written, and the seed only found it. Main's suite is not red at
its own seeds, so there is no stop for GREEN to pin, and a fuzz seed cannot
be pinned in place. The fix and the seed's own row are the cone reader's, so
the row moves to ONEROUND, whose PR 11711 owns both, at the band its filer
gave it. Not from nearpoint: no nearpoint PR touches `cone_end_rows` or the
conic roots it reads.

**2026-12-28, one more seed**: `CAD_FUZZ_SEED=0xd414a0c1c403312b`, effort 1, at ε 1e-6, on main at 19e6194f885 too. The
root at 3.141629644610026 is not met on the arc (-1.756475245639571, 3.1451261115587963). Met in a hosted fast set,
run 52195124578.
**Traced (ONEROUND, 2027-01-02): the answer is right, and the test misreads it.** The reader answers one `Touch` at 3.1416346. Two true roots stand beside it, 3.1408426 and 3.1424267, and between them the circle dips 0.48 ε past the cone, which at the zero band is a touch. The test's judge, `conic_oracle::settled_outside`, lets an inside meeting account for one true root only, so the second reads as not met. The judge is mended, the seed becomes a row that asserts the touch, and a search of near-coaxial conics looks for a real miss. P3.

## Closed (2027-01-02)

The judge reads an inside `Touch` as the double root that it is: it accounts
for every true root on the arc that the carrier reaches from it within ε all
the way, by the oracle's own distance, and it needs none, inside the arc or at
its end. Two meetings on one run within ε, one of them a touch, are refused as
one counted twice. A crossing still accounts for one. The seed is
`cone_end_rows::two_crossings_under_eps_apart_in_depth_are_one_touch`, and the
fuzz passes at it and at 60 more.

**The search found no missed crossing.** Circles and near-round ellipses,
coaxial up to leaning 0.3 rad, against a cone, a wall and a sphere, at 1e-6,
1e-9 and the least ε: 72,000 poses, half of them 0.9 to 11 ε past the surface,
each asked on arcs with an end on a crossing and on both sides of it. Of
557,194 arcs the reader answered 363,530. The old judge calls 8,209 of those
wrong, every one a touch; the new one calls none. Near-round ellipses drew no
touch at the least ε.
