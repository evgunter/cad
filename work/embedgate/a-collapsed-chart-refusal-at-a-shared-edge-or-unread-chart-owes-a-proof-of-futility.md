---
id: a-collapsed-chart-refusal-at-a-shared-edge-or-unread-chart-owes-a-proof-of-futility
kind: issue
title: CollapsedChart also refuses a pair holding a shared edge and a chart the blow-up does not read, with no proof that nothing beneath resolves them
status: open
opened: 2026-12-21
priority: P2
refs: [early-band-refusals-the-design-does-not-record]
---


`EngineRefusal::CollapsedChart` is returned from three places of a different kind:
- **First order holds zero.** `unled_at_collapse` (`crates/topo/src/injective.rs` ~1748-1753, in `certify_self`). The chart's rate off the collapsed side is enclosed holding zero at a point every smaller cell holds, so no smaller cell resolves it. This is DESIGN's order rule ("Where no smaller cell can resolve it the question refuses, naming the contact"), and it carries its proof.
- **A pair holding a shared edge at a collapsed side** (`injective.rs:1731-1736`). Its own comment says "Scope, not proof": the plane reading reads no edge, so the pair is refused rather than split at every depth. Nothing shows that no other arm (the departure, a tie) would certify such a pair beneath it.
- **A chart the blow-up does not read**: `collapse_end` returns `None` (`injective.rs:1737-1739`), and the departure's `Unpresented::Collapsed` (`injective.rs:21221`). These refuse for a reading that does not exist, not on a proof that nothing beneath resolves the pair.

Under the rule in `early-band-refusals-the-design-does-not-record` (`[ev]` PR 9735), a refusal before the budgets is admitted only where no smaller pair of cells could change what failed, by any reading the question has. The first use meets that. The other two refuse for an arm that is not listed. They pass only if "by any reading the question has" counts "no arm exists for this kind", and a caller cannot tell them apart from the first, because all three carry one variant.

## What would settle it

For each of the last two sites, one of:
- a stated proof at the site that no arm the question has certifies such a pair beneath it;
- or a variant of its own naming the arm it lacks, as the tied vertex does with `Uncertified { arm: SecondOrder }`, so that its recourse is that arm's;

with a row for each site that pins which it is.

Raised by two designers on the early-refusal fork (2026-12-21), not yet checked against the departure arm.
