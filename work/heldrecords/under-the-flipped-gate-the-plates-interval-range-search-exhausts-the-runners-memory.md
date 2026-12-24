---
id: under-the-flipped-gate-the-plates-interval-range-search-exhausts-the-runners-memory
kind: issue
title: Under the flipped gate, the plate's interval range search (docm9_range) runs out of memory where today's gate passes it in about a minute
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P2
cost: M
---

Found by the gate-flip re-measurement (`heldrecords/gate-flip-measure`, 2026-12-07; the flip and its variants are in `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).

## What

`crates/editor-core/tests/docm9_range.rs`
`the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`
(the corpus plate's `hole_r`, a directed range search at the interval
scalars, `PLATE_DEPTH` 12) passes in 60 s on a hosted probe under
today's gate. With the gate running the whole census at every finish,
in each of the three variants measured (every finding refuses; only
findings inside one solid refuse; the latter with the census's
shared-bounds exemption off), it runs 230–310 s and the hosted runner
then loses contact (memory starvation, the runner's own annotation),
taking every other test of the job with it. Probes:
`heldrecords/gate-flip-measure-{base,i,ii,iix}-docm9` (probe.yml,
editor-core, that one test, default ε).

The same test kills 4-crate probe jobs at 1e-6 and 1e-12 under the
flip, so the measurement ran without it.

## Owed

Read where the memory goes (the census at `Interval` over the plate's
cylinder walls at each replayed leaf is the suspect, not shown), and
bound it, before the flip.

## Closed (2026-12-24, tracker clean-up): moot

Its evidence is what the census refuses inside one solid under the flip's variant (ii). Ev's PR 9621 and PR 9881 rule that the flip is not built through the census: `finish` asks the embedding question (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), and the census's in-solid sweeps go. The test it measured no longer exists either.
