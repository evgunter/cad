---
id: flush-in-band-refusal-advises-widening-the-tolerance
kind: issue
title: topo FlushRefusal::PairInBand advises 'widen the tolerance' beside a geometry lever, which D4 ¶1 (i) rules out
status: closed
opened: 2026-09-28
closed: 2026-12-24
priority: P3
cost: E
---


## What

`crates/topo/src/flush.rs`, `FlushRefusal`'s `Display`, `PairInBand`
arm, ends "separate the geometry or widen the tolerance". D4 ¶1 (i)
(Ev, `[ev]` PR 3352, 2026-09-28): no refusal advises loosening ε unless
it would otherwise name no recourse, and this one names a geometry
lever (separate the geometry). So the tolerance clause should go.

The clause may also point the wrong way. An in-band pair is decided by
a smaller ε, not a larger one. D4 allows "tighten the tolerance" only
conditionally, with a value, and only on a decision that passes on a
nonzero sign. So whoever takes this should derive the arm's recourse from
the flush decision's own shape, rather than just deleting the clause.
Not investigated beyond reading the arm.

The arm also opens with a stage prefix (`flush detection:`) and names
the pair by arena key (`{:?}/{:?}`), against the CHROME refusal
standard (`work/chrome/error-and-check-text-overflows-its-region.md`).

Found by the ENCL kernel-limit last-resort sweep, whose second pass
searched for loosening spelled without the word "loosen". `flush.rs` is
unowned: `work/topo/program.md` says SEAT held it and it has been
unowned since 2026-09-06.

The ENCL row that found it is `work/encl/kernel-limit-refusals-name-loosening-without-the-bug-note.md`.

Moved from `work/issues/` to `work/flushtail/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

Moved from FLUSHTAIL to HONEJOIN on 2026-11-20, by `git mv`, when FLUSHTAIL merged into HONEJOIN: FLUSHTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Closed (2026-12-24, tracker clean-up): moot

`crates/topo/src/flush.rs` no longer exists, and `FlushRefusal`, `PairInBand` and the words "widen the tolerance" match nowhere in `crates`. The refusal this row corrects is not minted any more.
