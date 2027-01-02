---
id: a-long-threads-column-is-certified-chord-by-chord
kind: issue
title: Turning down a long thread spends most of its time certifying each cut's chord over the whole wall
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: finethread/long-thread-cuts
---

At 20 turns of M6, an operation of a thread and a cylinder between its root
and crest takes from a few seconds to half a minute, and its finish up to 14 s: 35 s and
12 s for a crest turned down by 0.01 mm (opt 1, 4 cores, other work running).
A shank joined on the thread's end takes about one, as a square cut does.

The time is in three places, seen by sampling a 20-turn run at opt 1:

- each chord of a column is certified against the whole uncut column
  (`mef`; `iso_envelope` and `decide_turn`'s lower bound of the speed), about
  0.35 s for each of some 40 chords;
- the chord's images on the partner's chart are fitted (`fitted_door`);
- the helical strips left on the cylinder are measured by general quadrature
  (`rotational_face`).

At a tight tolerance another part takes nearly all of the time, and has a row
of its own (`a-long-threads-chords-are-placed-among-its-rows-by-a-general-reader`).

A column is one curve moved by the screw, so what is proved of one turn is
proved of all of it, as `[sweep.screw]` asks. The chord wants the
certificate of its own stretch, or of one turn.
