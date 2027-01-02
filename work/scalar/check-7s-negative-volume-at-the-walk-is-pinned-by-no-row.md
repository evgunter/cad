---
id: check-7s-negative-volume-at-the-walk-is-pinned-by-no-row
kind: issue
title: Check 7's refusal of a negative volume at the walk can be taken out and no row goes red
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

Check 7 refuses a volume that is definitely negative even where the rays read
the body upright (`plus_v_errors`, `crates/topo/src/validate.rs`). It is there
for a face wound against its sense whose side check 6 does not read. No row
found needs it at the walk (`PlusVVerdict::Refuse`): with that refusal taken
out, the rays give the same finding.

- `topo`'s fast set was green at `dc72b7e179a` (6657 rows), and so were the
  rows that expect `NegativeVolume` of a lone torus face with its bit turned
  and of a donut inside out
  (`crates/sweep/tests/a_torus_is_claimed_once.rs`).
- At `b89f01374a`, 382 rows of `topo` and `sweep` about a face's side and
  about volume read the same with it and without it (2026-12-25).
- Twelve bodies with curved faces wound against their senses gave none that the
  rule alone refuses.

**What can still reach it has shrunk.** Check 6 refuses an unread side now, so
what comes to check 7 with a bit unheld is what
`NoSide` (`crates/topo/src/validate.rs`) names: a whole sphere or sheet, a
torus face, and one loop that passes both poles once each. A ball's, a lemon's
or an apple's lune with its bit turned is refused by `NegativeVolume` alone, by
the rays. Wanted is such a body whose rays do not settle, and a row on it; or a
reason that there is none, and the rule out.

**A turned lune can pass every check** (found in the review of PR 11362, on main
alike): of a ball united with a 90 degree wedge, the lune turned gives volume
24.4086, the wedge less the ball, which is a valid solid; but of that ball less
two leaning cuts first (`random 2`, scene 48 of `examples/review_turned.rs` on
`scalar/review-an-edge-on-both-sides-bounds-nothing`) it gives 24.3366, so a
chunk of 0.072 that is no longer there counts as negative, and that is no solid.
