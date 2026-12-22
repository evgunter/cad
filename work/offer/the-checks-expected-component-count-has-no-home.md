---
id: the-checks-expected-component-count-has-no-home
kind: issue
title: the Connectedness check's recourse names ChecksConfig::expected_components, which no document or viewer door holds
status: closed
opened: 2026-11-22
priority: P2
cost: M
design: true
closed: 2026-12-22
branch: ux/connectedness
pr: 9816
---

Owed by the decided offer design (Ev, #7341). The Connectedness finding's recourse is "state the expected count in `ChecksConfig::expected_components`". The Checks window prints that Rust path, and no door reaches it, since the count is not document data. The offers function shows it in plain words with no control until a door exists. Open question: does "this part is meant to be N pieces" belong in the document, as a claim the checks read, or in the checks' configuration? (OFFER orchestrator)

## Closed (2026-12-22)

Answered by Ev on PR 9153 (2026-12-14, decision 1): "this part is meant
to be N pieces" belongs in the document, as a claim the checks read. The
finding carries `assert(solids(x) = n)`, and the Checks window draws its
control ("Assert solids(…) = n") through `SessionOp::AssertQuieting`, as
it does a coincidence's.
