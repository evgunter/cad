# Review of PR 11855 at 026f4af058f

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR, and a small change cures it in my probe. Otherwise the PR does what it says. It removes nearly every record that parted silently in my drawn hunts, moves no f64 answer that I tried, and certifies the turned document that main refuses.

**Side effect on the machine:** at about 10:51 UTC the kernel killed a `rustc` holding 9 GB (pid 19340) for lack of memory. It was not mine, since I was not compiling then. I was running five drive processes at once, so I probably contributed. Whichever lane was building then should check for a build that died with no error.

## MAJOR 1: a box certifies "off the edge" over a member that stands on the edge
DEMONSTRATED, sure. `nearest_on_edge`, at `ends.look().contains(&Some(false))`.

The doc says "An end decided so is off at every member of a box". This is false where the foot's enclosure is about a whole turn wide.

- **How it arises.** `Azimuth::near` reads the box by one of two `atan2` formulas. A box that spans both formulas' cuts (angle −1 and angle 0) reads a whole turn although its members span about 1.5 rad.
- **Why it is dropped.** `Period::at_or_above` then ties and leaves the copy alone, so the enclosure runs past `from + τ`. Members beyond that are read a turn off, as past the Stop end. The distance is open and is superseded, and nothing is left on the record.

**The case drawn**
- A circle of radius 0.6376, with the arc over (−8.514, −6.487).
- The box moves the point and the circle, each by ±0.3 in x.
- The foot reads [−2π, 0], while the true feet are in [−7.56, −6.10]. 3,701 of 4,000 sampled members have their foot inside the arc.
- The box says "off" with no escalation and no name.

**Why it is new here.** With the middle member 0.02 or 0.05 off the circle:

| | box | f64 middle member | another member of the box |
|---|---|---|---|
| main | off, nothing open | off, **different record**, so refused | inside the edge |
| this head | off, nothing open | off, **same record**, so certifies | inside the edge |

Main has the same wrong "off", but its `InSpan` verdicts differ from the witness's and stop the certificate. This PR drops those verdicts.

**How often.** Counts are boxes that would certify while holding a point of the arc: nothing open, and the middle member's record equal to the box's. I drew 40,000 boxes about a unit arc.

| half width | main | here |
|---|---|---|
| 0.01 to 0.1 | 0 | 0 |
| 0.2 | 0 | 1 of 492 |
| 0.3 | 0 | 4 of 79 |
| 0.5 | 0 | 1 of 1 |

- It needs a box about as wide as a fifth of the arc's radius or more. That includes a small box against a small fillet.
- Both readers have it, and so does the merge with today's main.
- I did not reach it through a driven document. Other questions left those wide leaves open.

**A cure tried.** I took "past Stop" only where the foot is shown below `t0 + τ`, and left it open otherwise. All 6 cases go, at a cost of 13 closed boxes of about 14,400.

**The class.** `Span::end_gap`'s doc states the same premise ("its other copy lies a full turn on, past any span's stop"). `Span::on_turn`, `extent.rs` (`b.nearest` then `at_or_above`) and `pair_section.rs` (`turn.at_or_above(t, self.span.0)`) read the same shape. I did not test them (unsure).

## MINOR
1. **No row holds the reading that keeps the change sound.** DEMONSTRATED, sure. If an end left open drops its escalation and answers off, all 17 `chart_singularity` rows stay green. My hunt finds 57 parted boxes in 4,000 loops through `walk_loop` at half width 1e-12.
2. **Three more mutants survive.** DEMONSTRATED, sure:
   - `On` read as `Clear`, so an edge that stands leaves nothing.
   - In `walk_loop`, the vertex read taken outside the candidate.
   - In `walk_loop`, the vertex read removed.
3. **`walk_loop` leaves a point at a vertex open at every width, unless it is the first edge's start.** DEMONSTRATED, sure; main has it too. It asks only the vertex that each edge leaves, so the edge that arrives reads its Stop gap astride zero. 676 of 676 thin boxes are open where f64 is not. `place_on_boundary` has 0. `sheet_apex_side` passes both apexes of a sheet, so a sheet with one apex a vertex may meet it (likely, not driven). It deserves a tracker row.
4. **"Leaves nothing on the record, whichever reading said so" is false for sampled edges.** DEMONSTRATED, sure. A point 2e-8 to 1e-6 off a spline or ellipse can answer off at f64 over an in-band `SampledClear`. At 2e-8 that is 1,085 of 1,095 such answers, and the name is `Undecided`. Main holds the escalation too, so nothing regresses, but the body and `asked`'s first sentence overclaim.

## NOTE
- 3 of 24,000 loops, all at 1e6 from the origin, part silently at half widths 0 and 1e-12, where a point stands on a spline or ellipse. The sampled walk takes another step order. `place_on_boundary`'s answer there is a refusal anyway. Sure.
- The PR says the other five turned frames were driven before the cure only. That is still so.

## Claims
1. **Dropped only where every member is off: FALSE**, by MAJOR 1. The straddled turn, nearly whole arcs, closed edges and lines are otherwise sound, by argument and hunt. An ellipse goes to the sampled walk and has no foot.
2. **Whole records.** 24,000 drawn loops at 7 half widths, through both readers. Closed boxes that part:

| half width | main, `place` / `walk` | here, `place` / `walk` |
|---|---|---|
| 0 | 119 / 119 | 3 / 3 |
| 1e-12 | 372 / 364 | 3 / 3 |
| 1e-9 | 802 / 799 | 0 / 0 |
| 1e-8 | 1,320 / 1,353 | 0 / 0 |
| 1e-5 | 2,014 / 2,010 | 0 / 0 |
| 1e-2 | 4,320 / 4,310 | 0 / 0 |
| 0.3 | 2,768 / 2,794 | 0 / 1 (MAJOR 1) |

   No half width has more open boxes than main.

3. **First edge not off: holds** (hunt and inspection), given claim 1. A box undecided there is open by its name.
4. **Nothing newly refused: holds on what I drove.**
   - Cone, countersink, drill tip and lemon, whole and partial turns, upright and turned, give the same leaves as main at 1e-7 and 1e-4. A first set at 1e-5, 0.02 and 0.4 also agrees.
   - Cone on a rod, upright and turned, at 1e-5: the same as main.
   - Half ball on a rod, turned by 1.1 about (1, 2, 3): main refuses it as parted, and it certifies in one leaf here (82 s optimised). Upright certifies on both.
   - "Main" here is main's reading order behind a switch in one binary.
   - Every partial-turn cone, countersink and drill tip stays undecided at all widths, on main too. I did not look for why.
   - Not driven: drafted parts, and a rod and ball drawn as one profile (my profile was refused).
5. **No answer moves at f64: holds** on 12,000 drawn loops. The debug text of every answer, refusal kinds included, hashes alike.
6. **The body's three mutants are each red on this head**, each in two rows. A fourth, `walk_loop` not using the search, is red in one. MINOR 1 and 2 have the survivors.
7. **Merges cleanly with main b6f9bca5af7.** `geom-brep` and its tests compile, and the 17 rows pass. I did not compile the other crates on the merge.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Q1 (matters most), likely.** `place_on_boundary` and `walk_loop` ask one question ("is this point on this loop") with two search sites, two vertex rules (all corners first, or the leaving vertex inside the candidate) and two sources for the vertex (its stored point, or the carrier's end). MINOR 3 follows from the difference.
- **Q2 (matters most), sure.** The doc of `nearest_on_edge` argues soundness for longer than the code runs, and the sentence that carries it is the false one.
- **Q2, sure.** The same doc says that the ends are read first by `place_on_boundary`, which its other caller does not do. `strictly_inside`'s doc repeats it.
- **Q2, likely.** The lint exception says that one reading "drops the other's escalation" and gives no reason why that is sound.
- **Q3, sure.** The rows' boxes are about 3e-8 wide, so none has a foot that wraps or an end left open.
- **Q4, sure.** The dropped `InSpan` verdicts were what refused MAJOR 1's boxes on main. The PR treats them as noise only.
- **Q5, likely.** `Near::Off` says "no interior point is within the band's escalation", but it is also returned where an end is undecided. Only the record then says that it is open.
- **Q7, likely.** The tail of `nearest_on_edge` (look, supersede two, splice one, splice the other, return `Off` over an open end) is hard to follow. I would want an undecided end to be a value of `Near`.
- **Q7, unsure.** In `walk_loop`, `decide_near(leaves, …)` passes a parameter only to build an `On { t }` that nobody reads.

## Ran and read
- **Ran:** `geom-brep` unit binaries for the head, the merge base, the merge and a mutant switch; the hunts; a small `editor-core` document binary, all at opt level 1.
- **Read only:** `read_candidate`, `sealed`, the driver's treatment of unread names, tier 3's caller and the three tracker rows. I only searched `docs/ERROR-DESIGN.md` and did not read E6 or E12 in full.
- **Not run:** `sweep`'s new row, clippy, the gates, and any other ε.
- **Probes**, not pushed, on a detached head in `/home/user/rv-11855`: commits `e4a85182988` and `161f0538c49`.
  - The hunts are the `rv_hunt` module at the end of `/home/user/rv-11855/crates/geom-brep/src/chart_singularity.rs`. MAJOR 1 is `rv_a_box_certifies_a_point_off_an_arc_that_a_member_stands_on`, which prints and does not assert.
  - The documents are `/home/user/rv-11855/crates/editor-core/tests/rv_docs.rs`.
  - The mutants, the tried cure (11) and main's order (99) are `/home/user/rv-11855/probe/review-11855/mutants.diff`.

# Decisions of the orchestrator (2026-12-27)

The verdict stands: not mergeable as it is. MAJOR 1 is accepted.

**MAJOR 1. Cured at the door, `Span::end_gap`, if that costs nothing.** The
false premise is the door's own ("its other copy lies a full turn on, past any
span's stop"), and every caller that names `t` by `Period::at_or_above` over a
box rests on it. So the first form to try is there: on a closed carrier, where
`t` is not shown below `t0 + P`, the gap to the stop holds both copies' gaps
(`t1 − t` and `t1 − (t − P)`), chosen by the side of `t0 + P`. At a point the
name is always below, so nothing moves at f64: shown by a run, bit for bit. No
"past the stop" can then be decided for a member that is a turn off. The callers
are few: this reader, `pair_section.rs` at three places,
`curve_face/end_root.rs:430`. One that names `t` in another way (`end_root`) is
looked at first, and keeps its reading if it does.

- If the door's form moves an f64 answer, opens a leaf that main certifies in
  the documents already driven, or takes more than this fix pass, the cure
  stands in `nearest_on_edge` alone (the reviewer's form), and the door goes to a
  P1 row that names each caller, with the boxes that show it or a draw that does
  not.
- `Span::on_turn`, `extent.rs:1971` (`span_gap_from_below`) and
  `pair_section.rs` read the same shape without that door, or beside it. Each
  gets a draw of the reviewer's kind (the box holds a member inside, the reading
  says past): one that is wrong is a P1 row, or is cured here if it is one line.
- The rows: the reviewer's case as it stands (three members, one of them on the
  arc), its twin at `walk_loop`, one with the arc a hair short of the whole
  circle, each red without the cure. The boxed hunt at 0.2, 0.3 and 0.5 again:
  no box that would certify holds a point of the arc.
- An end left open by the turn has to be a reading that a split settles, and at
  zero width it answers. Say so by a row.

**MINOR 1 and 2.** Accepted: a row for each surviving mutant (an open end that
drops its escalation; `On` read as `Clear`; `walk_loop`'s vertex read outside
the candidate; that read removed).

**MINOR 3 and Q1.** Accepted, in this PR: whether a point is on a loop is one
question, and both readers ask it by one function, corners first, then the edges
as candidates of one search. The condition: no answer moves at f64 over the
reviewer's 12,000 loops, and the 676 thin boxes at a vertex close. If an answer
moves, stop: main's order stays in `walk_loop`, and a P1 row says why.

**MINOR 4.** The words say what holds: a closed-form edge that is off leaves
nothing; a sampled one that answers off over an in-band `SampledClear` stands as
undecided by its name, as on main.

**Style.** Q2: the doc of `nearest_on_edge` argues once and is no longer than the
code; the true sentence replaces the false one; "the ends are read first" is
said where it holds. The lint exception gives the reason that makes the drop
sound. Q3: by the rows above. Q5 and Q7: an end left open is a value of `Near`
with its cause, read as `Unread`, and never final; the tail becomes one match.
The `t` that nobody reads goes. Q4: answered by MAJOR 1's cure; the body says
that the dropped `InSpan` verdicts had stopped those boxes on main.

**The NOTE on far origins** (3 of 24,000 at 1e6 from the origin, a sampled walk
in another step order): a P2 row, with the pose.

**Not asked for:** the partial-turn cones that stay undecided on main too; one
line in the row that already holds them if there is one, else a P2 row.

**Then:** `pr: 11855`; main merged (11227 and 11821 are in it); the lane's owed
runs into the body; the claims in the body that are false come out. The same
reviewer agent reads the delta since 026f4af058f: MAJOR 1's class with a hunt of
its own over the changed door's callers, and the one question of MINOR 3.
