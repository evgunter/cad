---
id: a-parts-findings-fall-silent-where-a-cap-refused-what-they-are-read-off
kind: issue
title: Where a cap refuses a node beside a part's product, the instance reports no finding and does not say that it could not look
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 10899, 2026-12-25.

## The finding

An instance of a part holds findings read off the part's whole run, and not
off its product alone: the overlaps (`PartValue::interference`), what the
at-rest check could not look at (`at_rest`) and the door rows (`door_rows`).
Where a cap refused the node that a finding would be read off, the finding is
gone and nothing says so.

The probe: a part delivers a shell that needs a work factor of 1. Beside it
stands a `⊔` of a shell that needs 2 and a block that overlaps it. The host
has one instance.

| Host run | Overlaps that the instance carries | Findings of the host's at-rest check |
|---|---|---|
| fresh at 2 | 1 | 1 |
| fresh at 1 | 0 | 0 |
| at 1 over the run at 2 | 1 | not asked |
| at 2 over the run at 1 | 1 | not asked |

"Nothing overlaps" is then an answer that a cap changed, which
`docs/DESIGN.md` `[failure]` forbids: a cap decides whether there is an
answer, never which.

## Where

- `crates/editor-core/src/product.rs` `assemble_gathers` passes over a node
  with no value (`evaluation.stand(id).ok()?`).
- `door_rows` and `gap_assertions` (`crates/editor-core/src/checks/at_rest.rs`)
  read the same run, and `carried_findings` (`checks/at_rest/carried.rs`) reads
  each node that has a value.

## A larger factor finds it: the prior does not hide it

A run at 2 over a prior at 1 asks the part again, since the part refused a
node at another allowance, and carries the overlap (the last row of the
table: no node reused, one part evaluated). So the silence lasts for as long
as the run is at 1, and does not outlive it. The two fresh runs have one
content key, though, and different findings under it.

## What is owed

- What a cap refused beside a part's product crosses the seam as a
  could-not-look finding (`AtRestEvidence`), which names the node and the
  stop (`NodeErrorKind::capped`).
- **Whether `gap_assertions` can lose a quieting the same way.** By reading,
  an assertion that did not evaluate is no candidate, so an overlap that it
  quiets at 2 would be reported at 1. Not run.
- **Not part of this row:** a refusal of the *model's* beside the product is
  silent in the same way, measured in
  `work/atrest/a-host-says-nothing-of-what-a-part-refuses-outside-its-product.md`,
  which asks what a host should say of it. That one is a function of the
  document and moves with no factor. Whoever builds either reads both, since
  one finding could carry them.

`an_evaluation_reports_the_factor_it_needed::an_instance_at_its_need_carries_the_findings_that_it_carried`
has the document.
