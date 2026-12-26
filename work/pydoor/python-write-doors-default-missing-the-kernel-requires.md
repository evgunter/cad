---
id: python-write-doors-default-missing-the-kernel-requires
kind: issue
title: The four Python write doors default missing="refuse" where pncad's Missing is required at every write door with no default
status: closed
opened: 2026-12-05
priority: P1
cost: E
branch: pydoor/missing-required
closed: 2026-12-26
pr: 11406
---


Found by BIND's façade audit (`the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade`,
PR 8479). The doors are `Workspace.create`, `resave`, `save_at` and `save_as_new_document` in
`crates/pncad-py/src/py/store.rs`. Each declares `#[pyo3(signature = (..., missing = "refuse"))]`.

`pncad::workspace::Missing` (`crates/pncad/src/workspace.rs`) says the opposite. It is
*"Required at every write door, with no default: saving a document that pins such a version is
an act the caller names."* The binding makes that act for its caller.

PR 8479's guard `signature_defaults::no_door_defaults_a_value_the_kernel_owns` allowlists these
four entries by name and points here. Removing an entry is shrink-only, so the guard goes red on
an entry that is no longer found.

The fix is one of two:
- Make `missing` required in Python. There are about 108 call sites across the tests, the guide
  and the demos.
- Rule that the kernel carries a default after all, and point the binding at it.

That choice is Ev's or the owner's, which is why the audit filed it rather than fixing it.

- 2026-12-23 — P1, from P3: `crates/pncad-py/README.md` has to state these
  four doors as an exception to Ev's rule for the layer.

## Closed

2026-12-26, PR 11406: `missing` is a required keyword at the four write doors, and the guard admits no default that the kernel owns.
