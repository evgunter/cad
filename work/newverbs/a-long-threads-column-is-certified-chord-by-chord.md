---
id: a-long-threads-column-is-certified-chord-by-chord
kind: issue
title: Turning down a long thread spends most of its time certifying each cut's chord over the whole wall
status: open
opened: 2026-12-26
priority: P2
cost: M
---

At 20 turns of M6, an operation of a thread and a cylinder between its root
and crest takes seconds: SECONDS. A square cut of the same thread takes about
one.

The time is in four places, seen by sampling a 20-turn run at opt 1:

- each chord of a column is certified against the whole uncut column
  (`mef`; `iso_envelope` and `decide_turn`'s lower bound of the speed), about
  0.35 s for each of some 40 chords;
- the chord's images on the partner's chart are fitted (`fitted_door`);
- the helical strips left on the cylinder are measured by general quadrature
  (`rotational_face`).

A column is one curve moved by the screw, so what is proved of one turn is
proved of all of it, as `[sweep.screw]` asks. The chord wants the
certificate of its own stretch, or of one turn.
