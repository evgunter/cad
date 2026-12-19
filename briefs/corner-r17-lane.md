# Corner lane: the round-17 order. Fix `sheets` first, then build round 16

Both designers agree (fork branch `round-17/{A,B}.md`). **This replaces the order in my last two messages.** If the round-16 runs have started, stop them by their pids. Note what they showed so far as provisional and do not report it as a result.

## 1. Fix the end's type in `sheets`

The code is on `86914329a`: `crates/topo/src/injective.rs`, the `encl` closure inside `sheets` (about line 5461). Look at the filter on `b.facts … singular` and the match on `c.lo() == bound` / `c.hi() == bound`.

- **The defect.** An extent end's enclosure is found by hulling every line or image end whose outward bound equals the extent's bound. A pole's image end is a hull of many values of u (here the whole half turn, [0, π]). Its bound matches the extent's, so it gets hulled in, the end becomes the whole extent, and every own-half cell reads Missed. That is the unsound direction: part of a face is presented as absent.
- **The rule.** An extent's end is read as an enclosure only where it is one value: a line's, or a joint's off the singular set. A hull of many, such as a pole, an apex or a posed line, is never read as an end enclosure. There the end is the plain outward bound, and a cell meets the copy on any overlap, which is the safe side.
  - The real form takes each end's enclosure and type from where `extent_of` found the end, not by matching bounds. Build that form if it is in reach; otherwise build the narrowest correct stand-in and say which one you built.
- **First, the print I asked for.** Show which vertex each of 1v3's ends comes from, and why INNER admits the pole end where encl alone does not. Report it with the fix.

## 2. Row 3 is a gate: green before any leg's result counts

Row 3 (`sheets`) at `f64` and at `Interval`, on the round-13 gates:
- the own-half cell reads On, and the other-half cell reads Missed;
- the own-half cell one turn up and one turn down reads On;
- a cell in the own half touching the pole latitude (v near ±π/2, u inside the half) reads On;
- a cell straddling one meridian, partly in the own half, reads On.

Row 2 keeps the verdict plus the extent clause. Drop `splits > 0`.

Mutants: report each on main and on the fixed state.
- (a) a half-turn shift and (b) an empty extent: row 3 and row 2's extent clause go red. The verdict is not required to go red.
- (c) dropping the turn-copy search: row 3 goes red.
- (d) letting the pole's end into the end fold, which is the defect itself: row 3 goes red.
- Record, without gating on it: (a) and (b) on each of the three ball guards. Does any guard then read embedded?

## 3. Then the round-16 build

Build it as specified in `briefs/corner-r16-build.md`, on top of the fix, with rows 2 and 3 among the legs. In both runs, also re-run the legs with poles or apexes whose results were taken under round 12 or 13 before the fix: the ball guards, the revolved ball, the pole-cornered window, and the cone top's apex legs. They may have passed for the wrong reason.

## Also, from the earlier messages

The window-end and apex-line prints still stand. Push your WIP and notes first, since your context is near compaction.
