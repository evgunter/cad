---
id: early-band-refusals-the-design-does-not-record
kind: issue
title: A refusal before the walk's budgets is admitted only by a proof of futility, and DESIGN's budget sentence reads as if the budgets were the only refusal
status: open
opened: 2026-12-21
priority: P2
refs: [a-collapsed-chart-refusal-at-a-shared-edge-or-unread-chart-owes-a-proof-of-futility, a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing, a-failed-local-certificate-answers-split-with-no-ground, a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate, a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge]
---

## The question (to Ev, `[ev]` PR 9735)

Should DESIGN's sentence "A pair neither certified nor shown to cross is split. Where neither resolves, the walk's budgets refuse it" be replaced? The replacement splits a pair only where a smaller pair of cells could change what failed. Where none could, by any reading the question has, it refuses the pair at once, typed, naming the contact and the reading it lacks; such a refusal never certifies and loses no certificate a deeper walk would make.

## Finding

The embedding question refuses a cell pair typed, before its budgets, in three places:
- `injective::unled_at_collapse` → `CollapsedChart` (PR 9654, main);
- `injective::opens_within_band` → `OpensWithinBand` (PR 9512, main);
- `injective::one_heading_at_collapse` and `unturned_at_collapse` → `RulingsWithinBand` (PR 9720). **Removed on `embedgate/second-order-collapse`** (2026-12-21), per the fork's finding below.

None was ruled on by Ev individually. The rule they stand on was: on PR 7309, a split carries its ground, and "a failure with no ground refuses that cell at once, typed" (`work/embedwalk/a-failed-local-certificate-answers-split-with-no-ground.md`). DESIGN's tangency sentences apply that rule (PR 8624). The budget sentence above (agent-written, commit 18cfa927944, PR 9184) reads as if the budgets were the only way a pair is refused.

The band is not what these refusals share. `unled_at_collapse` reads no band; it reads a sign. What they share is a proof at the site that splitting further is futile.

A design fork (three designers, two rounds, `analysis/design-fork/early-band-refusals`) found:
- `CollapsedChart` from `unled_at_collapse` passes: the chart's rate off the side is enclosed holding zero at a point every smaller cell holds.
- `OpensWithinBand` passes, on the six-step proof at its site (`injective.rs` ~20905-20958). That proof is unchecked by the designers.
- `RulingsWithinBand` fails: its own doc says it "may refuse here where a deeper walk would have certified it, and lose a build". It is removed now, which today's text allows as well. Its final state is the second-order reading at a collapsed side, with the band reading as that reading's concession (`a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`).

Masking (a refusal that ends the walk before a crossing elsewhere is found) is not this class's. It comes from the walk ending at its first finding, which is PR 7309's interim. That ruling's "later" step (read on until a verified crossing) is tracked separately.

## What would settle it

Ev's answer on PR 9735. Then:
- `RulingsWithinBand` is gone from this branch;
- the other uses of `CollapsedChart` either carry their proof or get their own variant (`a-collapsed-chart-refusal-at-a-shared-edge-or-unread-chart-owes-a-proof-of-futility`).
