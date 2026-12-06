---
id: main-red-nist-ftc-09-refusal-margin-reads-off-its-pin
kind: issue
title: main red (slow set, masked): tier_gate's nist_ftc_09_asme1_rd.stp refusal margin reads ...99724e-5 against its pin 5.6844521718398856e-5
status: open
opened: 2026-12-02
priority: P1
cost: E
---


## The finding

Reported by the review of PR 7918 (the STRUT reversal lane), which
reproduced it on that PR's base; this lane filed the row and did not
re-measure it. `step-import`
`tier_gate::every_corpus_import_passes_the_shared_gate` (slow set) stops
at its first failing file, `halfcap_eps6.step`
(`work/importgate/main-red-halfcap-eps6-pole-margin-moved-one-ulp.md`),
so this file's red is not shown until that one is fixed.

`tests/fixtures/wild/nist/nist_ftc_09_asme1_rd.stp`: the pin `NIST09_TANGENCY_IN_BAND` at `crates/step-import/tests/tier_gate.rs:441` states the distance `5.6844521718398856e-5 m` at entity `#5130`, and the message now reads `…99724e-5`.

## What a fix is

As for `halfcap_eps6`: find the main change that moved the reading. If
the new value is the right one, re-pin and say what moved; if not, fix
the reading. A pin on a printed margin's last digits is a pin on its
rounding; consider pinning the margin by its band position instead.
