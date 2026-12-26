---
id: a-long-threads-column-is-certified-chord-by-chord
kind: issue
title: Turning down a long thread spends most of its time certifying each cut's chord over the whole wall
status: open
opened: 2026-12-26
priority: P1
cost: M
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

**At a tight tolerance it is far worse.** At ε = 1.37e-12 a shank of radius
2.759 mm run through 20 turns of M6 is joined to the right volume in 1733 s,
beside other work, where ε = 1e-9 takes seconds. Sampled, nearly all of it is
`ChordJoiner::rehome_rings`: for every chord minted, `path_ring_side`
projects points to the whole wall (`SplineWall::paths`) and meets the wall's
rows and columns with the chords by the general curve-pair reader
(`ring_path`'s `spline_crossings`). Both are lines of the one chart there, so
where they cross is known from their chart values.

A column is one curve moved by the screw, so what is proved of one turn is
proved of all of it, as `[sweep.screw]` asks. The chord wants the
certificate of its own stretch, or of one turn.
