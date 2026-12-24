---
id: two-offers-of-one-mate-are-red-at-the-1e-12-tolerance
kind: issue
title: Two of the viewer's one-mate offer rows are red at a tolerance of 1e-12
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/offers-at-a-fine-tolerance
closed: 2026-12-23
pr: 10031
---


Two rows of `crates/viewer/tests/one_mate.rs` are red under
`CAD_TOLERANCE_EPS=1e-12` and pass at 1e-6 and 1e-9, with PR 9981 and
on the main it was cut from alike (found by 9981's reviewer):

```
CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p viewer --no-fail-fast \
  -E 'test(a_tie_between_corners_is_settled) + test(rv_small_and_far_bodies_are_offered)'
```

## `rv_small_and_far_bodies_are_offered_the_frame`: the offer is withheld

It fails at "scale 1 at 5: offered": two blocks 5 m from the origin get
no frame offer. The reviewer traced it. Both `mate_holds` calls in
`OneMate::find` say `Some(true)`, and the offer is then dropped by
`unturned` (`crates/viewer/src/one_mate.rs:193`), which asks
`seat::same_number` whether each column of the solved copy's turn is the
column wanted. `same_number` levers an angle by `SESSION_BOX_EXTENT`
(1000 m). The turn written into the frame rounds by 1.16e-14, so
1.16e-11 m against a zero band of 1e-12.

The check has no middle: past the tolerance is "turned", with no band
between. To decide: whether it should ask as `mate_holds` does, whose
arithmetic 9981 shortened for this reason, or allow for the rounding of
the angle it wrote itself.

## `a_tie_between_corners_is_settled_by_their_order`: the row's own floor

It turns the copy by 1e-13 either side of a tie and wants the same two
corners taken. The two turns compared then differ by 2e-13, which over
the 1000 m lever is 2e-10 m: a tie at 1e-9, and 200 tolerances apart at
1e-12. The other corner is the nearer one there, and the code takes it.
Read off the numbers and the failure ("one corner of the copy's"), and
not traced in a debugger. The likely fix is a hair scaled by the
tolerance the row runs at.

## Who runs them at 1e-12

The nightly's `full suite (eps 1E-12)` legs run the whole workspace
archive, the viewer included, so they do. The two rows reached main with
PR 9796 at 03:47Z on 2026-12-23, and the nightly begun at 05:23Z that
day (run 51255719130) is the first to hold them. It had not finished
when this was filed, so no nightly had yet shown them red. PR CI does
not run the viewer at 1e-12 unless the diff puts it in `EPS_EXTRA`.

## Closed (2026-12-23)

PR 10031, in the tests alone. The far blocks' own rounding is ten times that
tolerance over the session box, so withholding the frame there is right, and
they are asked for at 1e-9 and coarser. The tie's hair is a tenth of the least
turn the tolerance tells.
