---
id: select-refusal-predicate-names-are-unpinned
kind: issue
title: four of the five SelectRefusal.predicate names reachable from Python are pinned nowhere
status: closed
opened: 2026-09-03
closed: 2026-12-24
priority: P4
cost: E
---


Residue of `python-refusal-tag-values-pinned-nowhere`, closed at
LIB-MECH1 with the tag-VALUE half taken and this half argued out.
Filed so the argument is not lost with the closed file.

## The channel

`predicate: &'static str` rides `SelectRefusal::{InBand, PairInBand}`
(`crates/editor-core/src/names/geompred.rs:202,253`), and
`crates/pncad-py/src/py/select.rs:676,748` projects it as
`SelectRefusal.predicate`. So a K predicate name is a
Python-visible stable string on the same footing as a refusal tag —
and unlike the tags, nothing enumerates it.

## What is reachable, and what is pinned

Five names reachable, one pinned:

* `InBand` — `SEL_DATUM_DISTANCE` = `"sel_datum_distance"`, minted at
  `crates/editor-core/src/names/geompred.rs:486`. **Pinned**, at
  `crates/pncad-py/tests/test_selectors.py:124` — in the Python
  suite, not on the no-interpreter row.
* `PairInBand` — `source.predicate.unwrap_or("carrier_pair_relation")`
  (`crates/editor-core/src/names/flush.rs:270`). The funnel sites it
  can carry are the C4 ladder's own, per carrier kind:
  `"plane_eq_parallel"`, `"plane_eq_orient"`,
  `"plane_eq_offset"` (renamed from `bool_plane_*` in PR 6909, which moved the ladder to `crates/geom-brep/src/plane_eq.rs`),
  and, since SEAT-FW pointed the detector at the whole ladder,
  `"carrier_sphere_*"`, `"carrier_cyl_*"` and `"carrier_torus_*"`
  (`crates/topo/src/boolean/carrier_eq.rs:254,289,324` and their
  neighbours) — plus the `"carrier_pair_relation"` fallback. **None
  pinned.**

## Why the cheap fix is the wrong one

A one-line `assert_eq!(SEL_DATUM_DISTANCE, "sel_datum_distance")` was
considered and rejected at LIB-MECH1: it re-pins the only name already
pinned, closes none of the other four, and would read as coverage of a
contract it does not cover.

## What closing it actually takes

Neither arm is constructible from `pncad-py` —
`crates/pncad-py/src/tests.rs::select_refusal_tags_are_stable` already
records that `InBand`/`PairInBand`/`BadValue` carry funnel internals
with no public constructor. So a pin needs either real geometry driven
through the datum-distance selector and the flush detector inside the
no-interpreter tests, or a sweep of `topo`'s predicate-constant
namespace three crates away. That is the K-name-space job, which is
why it is an issue rather than a rider.

## Re-homed (2026-09-08, LIB orchestrator)

Moved from `work/lib/` to `work/bool/`: the predicate constants live in `crates/geom-brep/src/{plane_eq,carrier_eq}.rs` and `crates/editor-core/src/names/{geompred,flush}.rs` — the K name-space job the file names; the pin site in `crates/pncad-py/src/tests.rs` is LIB's and follows the constants. Id, body and header
are unchanged; the directory is the claim (`work/README.md`). LIB's
half — the Python/façade rows that move when this closes — is named in
the body and stays LIB's to execute once the kernel side lands.

## Re-homed at S-BOOL's exit (2026-09-16)

Moved from `work/bool/` to LIB (the Python façade and its pins are LIB's) when S-BOOL closed (`docs/S-BOOL-EXIT-WALK.md`); the item's content, id and history are unchanged.

## Closed (2026-12-24, tracker clean-up): moot

The five names are gone. `SelectionRead` has one member, `PlaneDistance`, and `crates/pncad-py/tests/test_selectors.py` asserts its key as Python reads it.
