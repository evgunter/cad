---
id: every-pair-is-asked-after-a-refusal-is-held-though-nothing-reads-the-answer
kind: issue
title: Every pair is asked its distances after a refusal is held, though nothing reads the answer
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: E
pr: 9978
branch: embed/no-ask-after-a-held-refusal
---

Found by the rest ask's cost trace (`embed/rest-ask-wired`, 2026-12-23).

`Sweep::run` (`crates/topo/src/clearance.rs`) asks each pair of faces that
meet its distances (`part_distance::ask`) before any cell of the pair is
read, and holds the first refusal while the pairs are walked. It kept that
first refusal by `held.get_or_insert`, and still asked every later pair.
Nothing reads those answers: only a crossing outranks a held refusal, and
the walk alone finds one.

**What it cost.** With the rests asked too, the tour's `teapotvessel`
(release) spent 168 s in readings over a quarter of a second each before
its run was killed, 165 s of them after its first refusal. On main, where
no rest is asked, that body's refusal is the walk's and not an ask's, so it
saves nothing there; it saves on a body an ask refuses.

**Mended**: a pair is asked only while no refusal is held. Every pair is
walked as before.

Rows: `clearance::wiring_rows::once_a_refusal_is_held_no_later_pair_is_asked`
(one ask, and the first pair met named), and
`revolved_notch_bodies`'s `a_proved_crossing_outranks_a_refusal_the_asks_hold`
(the crossing is still the verdict, with one ask).
