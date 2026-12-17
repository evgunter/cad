# VERSIONS — plan

**STATUS: ACTIVE, VERSIONS orchestrator on the track. Step 1 (design) done: ratified on PR 8166 (2026-12-04), written into ASSEMBLY AQ1. Step 2 (cut) done: six units, below. Step 3 (build) under way.** Live state is the log's
tail and the item files.

## The one row, and how to take it

`the-store-keeps-every-version-and-history-undoes-without-destroying` (P0, X)
is "work out how, then do it" (Ev, PR 7462). Take it in this order:

1. **Design first.** Put the problem to designers per
   `memories/orchestration-model.md`: what the store owes a pin, what
   non-destructive undo means across documents and sessions, and whether
   one history covers both. Start from fork-log row 301 and PR 7462's
   two reports as evidence. Their recommendation (keep every pinned
   version; the memo checks the store still holds a pin; the session
   reads the store once as a value) was made before version control was
   in view. Any change to IDENTITY DI2, ASSEMBLY AQ1, GQ3 or GUI-6 is an
   `[ev]` PR.
2. **Cut the build** into units on their owners (the store in
   `pncad::workspace`, the memo's reuse rule in editor-core, the
   session's read in the viewer, the history in `viewer::history` or
   wherever the design puts it), and file them here or on those owners.
3. **Build,** in an order where no in-between meaning ships.

## The units, in build order

1. `the-accept-offer-and-the-part-chooser-read-one-read-of-the-heads` — the session's read of the heads; the offer and the chooser read it. In flight.
2. `the-store-keeps-versions-in-two-areas-and-resolves-any-held-pin` — the store, both backends, resolve by pin, closure and `replaces` on every head-moving door. Merges after 1.
3. `the-session-reuses-carried-parts-ungated-and-reevaluate-re-reads-the-store` — after 2.
4. `undo-persists-every-action-into-the-folders-history` — after 2, beside 3.
5. `python-reads-heads-and-history-and-holds-an-in-memory-workspace` — after 4.
6. `the-wasm-viewer-takes-the-in-memory-store` — after 4; may merge into it.

## Exit criteria

The X row and every unit cut from it closed;
`document-seam-no-in-session-change-detection` closed by the build.
