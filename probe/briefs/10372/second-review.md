# Second review of PR 10372, at 431106284c3

**Verdict: APPROVE-WITH-FIXES.** The first MAJOR is cured, and I found no wrong answer and no wrong body. The new rule has one hole in what it tells the census (M1). One answer moved that the body doesn't list (m1).

Row: `review/no-choice-of-end` at d7b4acb4d39 (never merge): your head merged in, plus one row in `witness_review_rows.rs`, red at your head.

"Main" is a build of the merge base 09af6e28bca.

## MAJOR

**M1. A run found beside an undecided end is reported to the census as settled, with no trace of that end.** Demonstrated at `meet`; the census half is by reading. Likely. No body is shown to go wrong.
- Pose: a unit circle, arcs (0, 4) and (3, τ ± 5e-9). They share the run (3, 4). On the far side, whether they also touch is undecided. The head answers `Ok`, `shares_a_run`, and `points` has no far meeting. At 0 in place of ±5e-9 it lists `Start/Stop`.
- `meet_unlogged` (`topo/src/census/curved.rs:639`) keeps escalations only where `meet` refuses. They are now dropped here. Its doc and ledger row F54 say that a meeting that decides has superseded them. That was true until this PR.
- `meetings_of` (`curved.rs:720`) returns `true`, settled, for any `Ok`. Main refused with the run in `found`, so it returned `false`.
- So `edges_meet` gives `Along { alone: true }` (`census.rs:14887`), documented as "`false` … where the reading did not settle that they do not" also meet beside it. `boolean/records.rs:1101` lands on `true` and refuses `Unread` on `false`.
- `Meetings`' own doc doesn't say that an undecided end is left out. The body's "with the undecided end on the record" is untrue for these readers.

## MINOR

**m1. An overlap of one to two zeros was one touch on main and is now refused.** Demonstrated, sure. The first review missed it: its oracle skipped ends in the gap.
- Line spans (0, 1) and (1 − 1.5ζ, 2): main answers one meeting, `Stop/Start`; the head escalates. Same on a circle, and from 1.1 to 1.9 zeros. Gaps (no overlap) refuse on both.
- Cause: each end is in the other's gap, but the point halfway is within the zero of both, and its ring covers them. An undecided foot no longer gives that point.
- In 18,000 random reads, 238 go from "no run" to refused. In 86 of them the second span is 15 zeros long. One that I looked at overlaps by about 14, so there main's "touch" was wrong and refusing is better.
- The body's table has no row for this.
- Measured: letting an undecided foot give its halfway points brings the touch back, but turns `a_run_is_read_beside_an_end_in_the_gap` red.

**m2. The mutant table's second line doesn't reproduce.** Demonstrated, sure. With the foot's escalation dropped (`|_| false`), only `a_witness_is_taken_from_a_foot_inside_its_span` goes red. `a_foot_a_box_leaves_undecided_never_parts_the_lanes_in_silence` stays green, though its doc says "Red where the escalation of a foot's place is superseded". Its feet lie at an end, so neither lane gets a point from them. I looked for a pair that parts in silence under this mutant (feet 3e-8 to 1e-5 rad inside, 36 widths, three motions) and found none: the pair's own readings always left an escalation. So handing it on is a safe precaution, and only the unit row holds it.

**m3. The doc's three lengths are wrong twice** (`span.rs`, `witness_params`; the body repeats them). Demonstrated, sure.
- "Up to one … its ends are one meeting": spans that overlap end to end refuse from 1.1 to 9.9 zeros.
- "Past two … one of these is inside both": a short span laid evenly over a whole turn's seam refuses at 21 to 39 zeros, on main too. The seam cuts the overlap in two.

**m4. `closed`'s doc links a function that is gone** (`curve_pair.rs:501`, `[`Found::join`]`). Sure. The paragraph around it still describes the join.

## Your claims

1. **Holds.** No silent parting in 1,944 symbolic boxes (circles and lines, six motions, eight poses, widths to 1e-2), nor in about 2,900 `Interval` boxes on ellipses and a spline against a line. Main had 86 in about 1,500 of the latter. Ellipses at `Sym` ran out of time, so they are untested there.
2. **First review's findings:**
   - M1: cured.
   - m1 (rows that lost their mutant): cured. Dropping the ends' undecided readings turns four rows red.
   - m2 (stale "held" comments in `walk.rs`): cured.
   - m3 (what lies past the end): cured. The sentence is gone.
   - m4 (slow row): cut to 8 starts. Not re-timed alone.
   - n1: in the body now, marked as not re-run.
   - n2 (`branch`): cured. Its mutant turns a row red.
   - n3 (positive length): replaced, and the replacement is m3 above.
   - n4 (poison): cured. It escalates, and `Interval` is in the row.
   - Style: the ends are read once; the comment is shorter and better; the tracker rows are updated. All accepted.
3. **The run is sound; the report of it isn't complete.** In 5,000 boxes against 16 members each, every run over a box was a run at every member. In 311 boxes with a run, some member listed an end that the box didn't. In 3, some member didn't list an end that the box did; I did not trace those. See M1.
4. **No wrong body found.**
   - *Booleans*: 16 pairs of prisms (stacked, side by side, overlapping, kissing; on lines and on one circle), 14 offsets, four ops. All 896 outcomes are identical on main and head, message included. From 1.1 to 9.9 zeros every one refuses, and the ones I read refuse in the containment reading of the near vertices.
   - *Census*: the same pairs grafted into one body with no records, 192 bodies. None is valid on either. 12 differ, only in what is reported.
   - *Not covered*: a body with contact records, which is where M1's path lies.
   - Four kissing unions build but fail tier 3′, the same on main (box edges at 12 zeros; arcs at 0, 0.5 and 1 mm). Not this PR's.
5. **The first half holds**: no run became a refusal in 18,000 reads. 3,688 refusals became runs. **The second half doesn't**: m1.
6. **Two claims aren't shown**: the mutant line (m2) and "on the record" (M1). The table also omits m1's move.

**Readers I hadn't opened before**: `knot_split` refuses either way, with another sentence. `singularity` re-reads the ends itself. `stacking` gives the same answer.

## Style

- **Three comments say a run's points are its witnesses; the ends are among them now** (sure): `curve_face.rs:310` and `:654`, and `census/curved.rs`, "A shared run's witnesses first". The code is right in each. `Meetings`' doc was updated and these weren't.
- **`Found::finish` says a refusal held outside every ring refuses** (likely). True of what it is handed, but `closed` now withholds some. A reader of `finish` alone won't learn that.
- **"Undecided" is known in `closed` and thrown away** (Q7; sure). It holds `undecided_ends`, finds a run, and drops them. Nothing in `Meetings` can say it. That is the shape behind M1, and **the one that matters most**.
- **`take` then maybe `extend`** (Q7; unsure): held refusals leave and come back in another order, so which fault is quoted can change. Seen on the seam pose (2.7 against 1.8 zeros). Harmless.

Questions exercised: Q1 to Q5, Q7.

## What I ran

- **Measured**, ε = 1e-9, debug: the sweeps above on both builds; all 386 `curve_pair` rows at the head, slow ones left out (pass); six mutants over them.
- **Read**: the whole change apart from main's merge, the body and both comments, and the readers named.
- **Not run**: other ε, the slow sets, other crates' suites, any document drive.
