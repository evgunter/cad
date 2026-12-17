---
id: the-store-keeps-versions-in-two-areas-and-resolves-any-held-pin
kind: unit
title: The folder's store keeps versions and history in two areas, resolves any held pin, and every head-moving door writes its closure and names the head it replaces
status: closed
closed: 2026-12-04
opened: 2026-12-03
priority: P0
cost: H
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
branch: versions/the-store-keeps-versions
pr: 8184
---


Unit 2 of the build cut from the X row; the design is ASSEMBLY AQ1 as ratified on PR 8166. Owner: `pncad::workspace` (shared ground with PYDOOR and BIND for the Python side), with the viewer's Save door and pncad-py's save doors.

**Letter H; review tier DUAL** (one Opus and one Fable reviewer, concurrently, on one frozen head): it fixes the store's on-disk format and every write door's contract, which would be hard to change once documents are written in it.

## What to build

- **The store**, an interface with a directory backend and an in-memory backend (the in-memory one must compile on the wasm32 row). Two areas, each holding versions as files named by pin (canonical bytes, id left out; verify the hash on read): the **versions area** (every head and everything a head pins, transitively; the only area `resolve` reads) and the **history area** (empty until unit 4 writes it). Files never change once written: write-if-absent, then an atomic rename. No clock in any store file. The store writes no ignore entry for either area.
- **Resolve by pin.** `resolve(id, pin)` serves any version the versions area holds, whatever the head; a head counts as held, so a plain folder with no store works as today and is adopted at its first write. `ResolveFault::PinMismatch` becomes `NotHeld`; re-word `resolve_recourse` and `PIN_MISMATCH_RECOURSE`'s arms (and see `a-pin-mismatchs-recourse-is-inside-the-resolvers-diagnosis-string`, which may ride here).
- **Write doors.** Every door that moves a head (save, create, resave, fork, split) writes the version and its closure into the target folder's versions area, copying each pinned version from the source store (or, once unit 3 lands, from the evaluation), and refuses `NotHeld` only when no source has it. Each takes `replaces: Head(pin) | Overwrite`, required, in Rust and in Python's `resave` (no default). The session's Save passes the head it last read and refuses typed when it moved, offering overwrite, save as a new document, or reopen.
- `current_pin` becomes `head`.

## Order

Merges only after `the-accept-offer-and-the-part-chooser-read-one-read-of-the-heads`: once versions are kept `PinMismatch` stops firing, and the offer must already be read off the heads. After it lands, a re-saved part never fails its instance.

## Done when

Tests show: a re-saved part leaves older pins resolving; mixed pins of one id serve; Save As into an empty folder carries the closure; a second handle's save makes the session's Save refuse with the three recourses; `replaces` is required at every caller; the in-memory backend passes the same store tests and builds for wasm32. Python's author suite and the tour's assembly demo re-pinned for `NotHeld`. Hosted CI green.

## Closed

2026-12-04, PR 8184. The folder's store (`.pncad-store/`: `format`, `versions/<pin>`, `ids/<id>/<pin>`, `lock`, `tmp/`) keeps every version a head or a pin names, held for the documents marked as holding it. `resolve` serves any held pin, and every write door carries its closure, states the head it replaces, and saves anyway only when told to (Ev, on this PR: per-id marks, and option (b)). Dual review (concurrent pair) plus a fix pass off their union; the orchestrator confirmed the fix pass with two mutants on hosted CI.
