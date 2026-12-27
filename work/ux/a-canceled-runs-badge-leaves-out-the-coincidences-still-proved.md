---
id: a-canceled-runs-badge-leaves-out-the-coincidences-still-proved
kind: issue
title: After Cancel the checks badge does not count the coincidences whose proofs still stand
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [a-cheap-result-waits-for-the-slow-one-beside-it]
---

## What a person sees

After Cancel, or a run that ends at its member budget, the badge reads "checks: not run", or
"checks: 1 requirement broken, others not run". A coincidence that was said before, and that the
edit does not touch, is not counted, though its kept proof still answers it. The requirements that
the edit does not touch are counted.

## Why

A coincidence's rows are read off the gathered product, and the registry refuses an evaluation that
owes a node (`run_checks_at_rest_on`, `crates/editor-core/src/checks.rs`: `ev.partial()`). A stopped
run has no product. So its landing asks for no report (`DocSession::lands_as`,
`crates/viewer/src/session.rs`), and nothing puts the rows to the kept proofs
(`DoorJob::settle_kept`).

## What would cure it

A door of the registry that reads the rows of the nodes that a run did finish, settles them from the
kept proofs alone, and says of every other check that it was not run: a report beside "not run", where
today there is one or the other.
