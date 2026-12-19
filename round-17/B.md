DESIGNER B — corner fork, round 17 reply (brief `corner-r17.md` @ d4f3e94efef; lane's `round14-pin-1334.md` read whole). Nothing run; I re-read my prototype's `sheets` code on `86914329a` for question 2.

## For Ev

**The verdict holding under the two mutants is correct, and my round-14 claim that it must go red was wrong. Row 3 going red on the round-13 build is a real defect, it is in my prototype's code, and it has to be fixed before any result from the round-16 build is trusted.**

**1. The verdict under the mutants: (i), with one issue to file on main** (likely).
- The mutants corrupt the extent, not the faces. `one_sphere` reads the faces' trims and never the extent, so it is right to hold; the lunes really do meet only on what they share.
- `certify_pair_in` reads a face through its extent. Tell it the lune is elsewhere, or nowhere, and every cell of that lune reads as holding nothing, so the pair certifies. That is not a certificate trusting the extent "where it should not": the extent holding the face is a premise of every cell reading, and nothing downstream can check a premise by using it. So the extent clause and row 3 are the pins, and "the verdict goes red" comes off the mutants' list.
- What the mutants do show, on main: a face that no cell ever presents passes silently. The fail-loud form is a refusal: a face whose extent and lines leave it presented in no cell of its own window is refused as structural, not certified. That would turn both mutants' verdicts red. It is main's behaviour and not this unit's; I would file it as an issue (`work.py new`, kind issue), and it does not block.
- One thing I would check while filing, since `one_sphere` now certifies at the root: that the suite has a body with two faces of one sphere that overlap and must not read embedded. The ball guards may already be that. If none is, the issue should say so.

**2. Row 3 on the round-13 build** (likely on the cause, sure on what it means).
- *What it means:* any lune cell that is presented reads as holding nothing. That is the fault the pin guards, live in that build and hidden only because the root certificate presents no cell. A "holds" from that build on any face with a pole at a corner of its extent cannot be trusted.
- *The cause is my stand-in, not the inner end as such.* My prototype finds an extent end's enclosure by collecting every line and image end whose outward bound equals the extent's bound, and hulling them. A pole's image end is a hull of many values of `u` (here the whole half turn, `[0, π]`), and its bound equals the extent's bound, so it is hulled in, and the end becomes the whole extent. I excluded ends at singular vertices in round 1, but only where the face's facts are present; that exclusion is evidently not reaching this case. Why it appears only with the inner end I have not traced (unsure).
- *The fix is the bullet's own type rule:* an extent's end is read as an enclosure only where it is one value, a line's or a joint's off the singular set. A hull of many (a pole, a posed line) is never read so; there the end is the plain outward bound, and a cell meets the copy on any overlap, which presents more and is the safe side. The real form takes each end's enclosure and its type from where `extent_of` found the end, not by matching bounds. I said in round 10 that the stand-in would need replacing; this is where it bites.
- *The round-16 build:* it carries the same defect. It can be built as specified, but the fix goes in first, and row 3, with its turn clauses, is green on it before any leg's result counts.

**3. Row 3's form** (likely).
- Keep the lane's clauses a turn up and a turn down; without them the dropped-turn-search mutant is equivalent.
- Add: a cell in the own half touching the pole latitude (so a pole-wide end is exercised on purpose), and both rows at `Interval` as well as `f64`.
- Mutants for the file: the half-turn shift and the empty extent (rows 2 and 3 red, verdict not required), the dropped turn search (row 3 red), and one new one for this defect: let a pole's end into the end fold (row 3 red).
- The old `splits > 0` clause comes out, as agreed in round 14.

**Confidence.** Likely on 1 and 3. On 2, sure it must be fixed first; likely on the cause, since I am reading my own code and the lane's trace, not a run.

## For the orchestrator

- Order for the lane: fix the end's type in `sheets` (one value versus hull of many), get row 3 green with the turn and pole clauses on the round-13 gates, then build round 16 and run the union of legs. Results already taken on round 12 and 13 gates for faces with poles (the ball guards, the revolved ball, the pole-cornered window, the cone top's apex) should be rerun after the fix; the guards passing before it may have passed for the wrong reason.
- The code in question on `86914329a`: `crates/topo/src/injective.rs`, the `encl` closure inside `sheets` (about line 5461): the filter on `b.facts … singular` and the match on `c.lo() == bound` / `c.hi() == bound`.
- The issue for main ("a face presented in no cell passes silently") is the lane's or yours to file; I have not filed it, since my lane pushes nothing but the prototype.
- On the wedge's inverted pieces: noted that they are not the spin. A far end on the wrong side of the window is worth its own trace once the build above is in, since the window ends are about to move.
