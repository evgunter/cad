---
id: d2-addendum-has-no-row-for-an-admitted-input-answered-wrongly
kind: issue
title: design: the D2 addendum has no row for an input that is ADMITTED and answered wrongly, which is what issue 1598 was for three months
status: closed
closed: 2026-12-09
opened: 2026-09-16
priority: P1
cost: M
design: true
pr: 8808
branch: verdict/wrong-answer
---


Filed by the PROPS sphere-pole-side fix pass (PR 2741). **Design text,
so Ev's call**: the D2 addendum is ratified, and this row states the
gap rather than editing it.

## The gap

The addendum's rows classify inputs by how the kernel DECLINES them —
row 1, refused by cause; row 2, valid input with the lane not built;
rows 4/5, the `unreachable` classes. There is no row for an input that
is **admitted and answered wrongly**, and that is a distinct and worse
state than any of them: a refusal is visible at the door, a wrong
number is not visible anywhere.

Two live instances, both from this unit's ground:

- **Issue 1598**, for three months: a closed sphere split into two
  faces by the same two edges passed every premise and `mass_properties`
  answered `Ok { volume: 0.0 }` with `pad = 0`. Nothing in the
  addendum's vocabulary described that state while it lasted.
- **The rim-only fold's own first landing**, caught by this PR's dual
  review before merge: with the pole folded but the rim's CLOSURE never
  decided, a lone half rim answered half a cap's area through the
  public `curved_face` door. Four shapes that had been typed refusals
  became definite wrong numbers.

The second is the sharper argument for the row: a unit whose PR body
NAMED the missing class re-created an instance of it in the same diff.

## What the post-fix states are

Both are now typed refusals, and the classification of each is **row
2** — valid input, lane not built — which is what
`require_rims_at_extremes`' own doc already files `NotIsoRectangle`
under. PR 2741's body originally said issue 1598 "moves into row 1's
shape"; that is wrong and is corrected there.

## What the row would say

Reachable by input, valid, admitted, and ANSWERED — with an answer the
kernel cannot stand behind. Its recourse column is empty by
construction (there is nothing to fall back to; the wrong answer is
already out), so what the row buys is not a recourse but a NAME for the
state a reviewer is looking for, and the obligation that finding one is
a stop-the-line event rather than an issue to schedule.

## Weighed (VERDICT, 2026-12-09)

Three designers, agreeing after three rounds: no row. A wrong answer to
admitted input has no mechanism, so a row would read as a sixth
deliberate disposition. The `[ev]` PR 8808 states the rule at its
source (`[loud-failure]`: a door answers only on decided premises),
names the state under the table ("A wrong answer takes no row", refuse
first), and adds one implementer-discipline sentence (rows against
independent truth over newly admitted input). Two corrections to this
body: issue 1598 was KNOWN for 14 days (2026-09-02 → 09-16), not three
months, with a green test pinning `volume: 0.0`; and the urgency half
was ratified four days after filing — `work/README.md`'s P0 covers "a
live wrong answer".

## Closed (Ev, PR 8808, 2026-12-09)

No change to the design text. Nothing is released yet, so the kernel
needs no extra vigilance about wrong answers beyond what is already
stated: the D2 addendum's "A torn body is a kernel bug" and
`work/README.md`'s P0 band for a live wrong answer. The narrowed bullet
("A wrong answer takes no row", refuse first) was written and then
withdrawn in the same PR, so it stays in git history.
