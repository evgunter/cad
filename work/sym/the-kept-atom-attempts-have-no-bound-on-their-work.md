---
id: the-kept-atom-attempts-have-no-bound-on-their-work
kind: issue
title: The kept-atom attempts of the retry ladder have no bound on what one ask may cost: a turned cone joined with a block takes 823 s
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the review of PR 11227 (2026-12-27), with the harness on `review/a-wider-ring-in-the-ladder`
(d0e871d13a1, never merge), `crates/editor-core/tests/rv_probe.rs`, the row `rv_draws`.

## What is so

The ladder's ring attempt gives an ask up past a bound on its work (`RING_WORK`, `crates/geom-core/src/sym.rs`),
and runs under fewer terms. The two kept-atom attempts before it have neither: they run at the first attempt's
width under the session's terms, and count nothing.

**Measured by the review**: a block joined with a turned cone (kind 1, seed 1, draw 5) takes 823 s with the kept
atoms alone and 908 s with the ring too, side by side, with the same refusal and the same counts. Stack samples
put much of the time in the kept-atom attempts. It is older than the ring attempt.

To run it: `RV_KIND=1 RV_SEED=1 RV_N=6 RV_ONLY=5 RV_ARM=0`.

## The question

What a bound there would count. The ring's unit is the gcd of a long coefficient, and at 256 bits the time may
go to the terms. The bound has to be one that no proof of today is past.

**Done** when the draw takes no more than some few times what it takes with no ladder, and no draw or document
loses a proof.
