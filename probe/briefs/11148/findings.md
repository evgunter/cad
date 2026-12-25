# Review of PR 11148 at 82859108fa (merge base bd8aaf0daa)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no wrong certificate. The one fix I'd ask for is MINOR 1: the argument at `settled` leaves out two kinds of reading that the code supersedes. The code need not change for it.

## Claims
1. **Every meeting not found lies in a window: holds for the meetings, by reading. "What it left undecided is of those" does not** (MINOR 1). Only windows with `Some(square)` and why Escalated / Touch / Tangency / Crease / End are read past. Pose refusals, `Reach`, composite limits and every leg-over-edge window end the path, so nothing of theirs is superseded.
2. **A window is passed over for every point it holds: not broken.** `off_leg`, `on_leg` and the offer all take the window's whole length as reach. A reach not short of a circle's radius, or one across the start, ends the path.
3. **A box's answer is each member's: not broken** (hunt below). The brief is off here: `Path::Joined` crosses no edge. The two-leg path is `Path::Aimed`. If its first leg offers only windows, the second is not read, and the path ends on the window's fault.
4. **The pick: holds, by reading.** The pass needs every other crossing decided farther, so at most one candidate can answer, whichever is named. A tie and an undecided order differ only in `AttemptEnd`, as the body says. See NOTE 4 for a second effect on the record.
5. **Superseded was no one else's: holds, by reading.** `detached` opens its own frame, so `leave_once` marks go with it. A path that does not answer splices everything back.
6. **`f64` as before: held.** Old and new code were run in one process on 14,844 points: 0 answers moved, 0 refusals changed, none left more open, 934 left fewer.
7. **The driven rows can fail**, but two of my mutants on record and pick survive them (NOTES 2 and 3).
8. **A path's reading is always an attempt of `walk`: true in production.** Callers: `region::walk`, the sphere's rays and paths, the ruled apex walk.

## MINOR
**1. `settled`'s doc says what a windowed reading left undecided "is of" the windows. Two kinds are not.** BY-INSPECTION; the first `sure`, the effect of the second `unsure`.
- *A found meeting's section side.* `held` wraps all of `OnSurface::meet`, so `keep(refusal.found)` runs inside it, and a `MeetSide::Unread` there is superseded too. This is sound: `meetings` offers it as an unread meeting, or drops it off the leg. The doc does not say so. The driven document depends on readings with found meetings: holding only those with `found` empty reddens both driven rows (DEMONSTRATED).
- *An open ring at an edge's end.* `owed_ends` (`curve_face/cross.rs`) asks `ringed_by` (`curve_pair.rs`) whether a found meeting holds the end. For `Ring::Open` it answers `true` with no window, and leaves the distance open "on no leaf that certifies". If another window stands on that edge, `held` now supersedes that distance and the leaf can certify. The end is outside every window.
- I have no wrong side from the second. It seems to need an edge whose two ends lie about Kε apart, and the neighbour's own end reading should still set the path aside. My hunt does not reach it, since its edges are fixed. Either argue it at `settled` or file a row, and correct the comment in `ringed_by`.

## NOTES
2. **No row I ran needs more than one window held per path.** DEMONSTRATED, `sure`. Holding only a path's first windowed record and splicing the rest passes both driven rows. The `topo` unit row builds one window, so by reading it would pass too. A second window in that row closes this.
3. **The driven rows say nothing of which crossing is picked.** DEMONSTRATED, `sure`. Naming the farthest passes both; the document takes 33 s, against 12 s, since other rays answer. By reading, `two_crossings_are_ordered_on_their_spans` would catch it; I did not run it under that mutant.
4. **A refused ray may quote another reading.** BY-INSPECTION, `likely`. Window records are now spliced at the path's end, not in place. `read_in_turn_with` ends an `Unread` attempt on the first escalation in its frame, so a graze over a window and a later open reading can take the later margin. The answer and the terminal flag do not turn on it. The body does not mention it.
5. **The cure covers windows only.** BY-INSPECTION, `sure`. An unread touch, an unread side in a reading with no windows, and an open `on_leg` reading of a window stay on the record, though a closer crossing answers past them just the same. In the hunt about 28% of answering paths over boxes still held something open; I did not attribute it. Worth a row.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The two that matter most are marked *.
- ***Q1, `likely`.** `Windowed` + `settled` is another "hold open records, then splice or supersede". `curve_pair.rs` has `OpenDistance` (a `Vec<Detached>` with `stands` / `passed`), `ladder.rs` keeps `runs: Vec<(Detached, bool)>`, and `cross.rs` has `Unrested::past`, whose stated job is a reader that answers past a crossing refusal's windows. That last one is `pub(super)`, so `region.rs` rebuilds the idea outside it and at a coarser grain: the whole reading, not each window.
- ***Q2 / Q7, `likely`.** That a path's windows and its answer go together is held by a closure and a `&mut` passed through three functions. `Along` already holds everything the path met and `side` consumes it. With the records in it, the pairing would be the type's.
- **Q7, `sure`.** `offer` takes `(along, windowed)` as one tuple parameter: two things that always travel together and have no name.
- **Q3, `likely`.** `which_edges_a_path_passed_over_is_on_no_record` asserts that the walk's record is one verdict. `read_in_turn` guarantees that for any reader, so no edit to `region.rs` alone seems able to redden that half. The rest checks its fixture.
- **Q3, `sure`.** `a_path_that_answers_keeps_nothing_its_windows_left_open` hand-builds a refusal with empty `windows` and `found`, so it tests the holder and not a path. Only the driven rows cover a real window.
- **Q4, `likely`.** `walk`'s doc still says an undecided reading that the answering ray read past stands beside the answer. That is now true only of readings that are no window's.
- **Q5, `unsure`.** "The crossing readings a path has met and not settled" reads as all of them; it is those refused over windows.

## What I ran
**The hunt** (`crates/topo/src/region/hunt.rs`, pushed to `review/rays-walk`). Random faces on a sphere, torus, cylinder and cone: windows, holes, whole rims with their own seams, arcs cut at vertices, about a third of the edges on splines. Points stand on and beside edges, corners and seams, and their antipodes. Each is asked at `f64` and over a box of half-width 1e-10 to 0.1 at `Interval`, against 24 members, by the whole door and by the first 28 paths of its schedule alone.
- 14,844 points and boxes, 11 runs, 9 seeds: **0 wrong**.
- 86,551 paths answered over a box. 62,330 left nothing open, and 21,081 of those had superseded something.
- It can fail: ignoring windows gives over 800 wrong reads on each of three runs. Reading a window at its middle alone gives 1 wrong on the sphere, 1 on the ruled faces, 0 on the torus, so it is weak on reach.
- Not covered: `Sym`, edges that vary with the box, tilted, elliptic or spiric edges, spindle sheets.

**`topo`'s region and ray rows**: 217 pass. Ignoring windows reddens 14; the middle alone reddens 2.

**Mutants on the driven rows** (`sweep`'s union, `editor-core`'s document; both green unmutated, the document in 12.3 s):

| mutant | sweep | document |
|---|---|---|
| held only where nothing was found | red | red |
| only the first windowed record of a path held | green | green |
| the farthest crossing named | green | green |
| a window offered at its middle alone | green | green |
| a window ignored | green | green |

The last two are soundness mutants; `topo`'s rows catch ignoring a window, and catch a close variant of the other.

**Read only**: claims 1, 4, 5 and 8, and ERROR-DESIGN only by search. **Not run**: whole suites, other ε, the half-width table, the 1,110 operations. The branch also holds review-only mutant switches in `region.rs` and `ray_walk.rs`, and two extra test targets.
