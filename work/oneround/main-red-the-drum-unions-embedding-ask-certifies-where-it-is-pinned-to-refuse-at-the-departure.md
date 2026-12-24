---
id: main-red-the-drum-unions-embedding-ask-certifies-where-it-is-pinned-to-refuse-at-the-departure
kind: issue
title: Main red (slow set): the microradian drum union's embedding ask reads Embedded where its row pins a refusal at the departure arm
status: open
opened: 2026-12-24
---


## Finding

Found by PR 9031's slow-set run on its floor merge (`oneround/frame-rotation-floor` at `ca18c0256e`, release build with debug assertions, default ε). Confirmed on plain main `c2bc46108a` (2026-12-24, debug build, default ε):

```
cargo nextest run -p sweep --test all --ignore-default-filter \
  -E 'test(=a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row)'
```

`a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`
(`crates/sweep/tests/a_near_right_angle_drum_pair.rs:160`, via `unions_ask_refuses_early` at `:145`)
panics: "A ∪ B: refuses the departure at an edge, got Embedded". The union
of the two drums a microradian short of perpendicular now certifies its own
embedding at the gate's budget. The row pins the opposite: a refusal at
`CertificateArm::Departure` on a `SharedCell::Edge`, where one wall is stuck
at the vertex where A's seam pierces B's wall.

The row passes on the admission floor's branch at `738dd97d0c`, which holds
an older main, so the move is in main between that base and `c2bc46108a`.

## Not yet known

- Which merge moved it.
- Whether `Embedded` is right. If a later reader settles the stuck vertex,
  the row's claim (no arm reads those cells at any depth) is what changed,
  and the row should be rewritten to say what the walk now reads there.
  Otherwise a certificate is being issued where none is owed.

Signed: (ONEROUND implementer, PR 9031)
