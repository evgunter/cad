# Review of PR 11811 at a3e66664e0fa1313b0d0e9d645400850c1cb6ac7

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no silent miss that this PR introduces. The fixes are one missing row (MINOR 1) and one doc sentence (MINOR 2).

- Merge base from the API: e848f004b1031ef478a1f5feb06f5ec253600a3e.
- Probes are committed locally and not pushed: `cbc9a44c40a4664481889bf0158ede1f0fffad37`, a detached head in worktree `/home/user/r11811`, under `probe/11811/`.
- That commit also edits `crates/topo/src/{lib,touch_arc}.rs`: items made `pub`, a trace, and mutants chosen at run time.
- Target directory: `/home/user/r11811-target`. Nothing was pushed or posted.

**How "main" was measured.** It is mutant m1, this head with the run ignored in `reads`. It is not a build of main.

| Mutant | Change to `reads` |
|---|---|
| m1 | the run ignored |
| m2 | the run asked first, before the list |
| m3 | `one_curve` used in place of `shares_a_run` |
| m4 | an undecided list with a run goes to the corners |
| m5 | a run answers "no area", corners never asked |
| m6 | `one_curve` dropped from `settled` |

## Claims

**1. The point is on the run: holds in all I drew.**
- `boxes way`, about 119,000 pairs of edges in the longer run: lines, circles, and ellipses against half-turned copies. It has full circles, arcs near a full turn that overlap at both ends, and runs of 0.5 to 60 ε.
- Of about 50,000 pairs with a run, none parts by more than the zero over what both spans hold (sampled at 401 points).
- One corner of the argument is loose. Two arcs can share a run at one end and an overlap shorter than the band at the other, and the point can be the middle of the short one. The faces hunt drew these, and the corners answered them rightly.

**2. Decided, and the same either way round: holds.**
- `shares_a_run` is `BoundaryReading::shared`'s flag. It is set from `Meetings::shares_a_run`: one curve, plus a meeting inside both spans, placed by a decided length or a decided place.
- In the same run the two orders never gave different answers. In 2 pairs one order answered and the other refused.
- Over a box (Sym<Interval>, laminas with length, offset, radius or position boxed): 265 pairs in the longest run, 72 of them reading a run over the box. No box answer contradicts any of its 9 members, and the two orders never disagree.

**3. The corners are the right question: no difference from the carriers.**
- In every run-sharing circle or ellipse pair traced (about 206,000 calls), the carriers say `Along`, so they reach the corners too. They never said "touch".
- By inspection the only answer that can change is a line pair's `TouchUndecided`. The hunts agree: no decided answer differs between m0 and m1.
- My draws had these, and the body says ellipses are in no drawn family: ellipses to 5:1, shared edges split by a vertex, arcs over half a turn, two overlaps at once, offset centres. I did not see the author's generator, so I can't say what else its 24,813 pairs lack.

**4. Slivers: nothing past the band becomes "no area".**

| Family | Pairs, 1e-9 | Pairs, 1e-6 |
|---|---|---|
| Lines: wedges with the apex inside a piece, extra vertices, uneven ends | 199,656 | 46,031 |
| Circles: strips between nearly equal radii | 80,199 | 19,306 |
| Ellipses | 17,492 | 4,300 |

- The only wrong answers against worked-out area are NOTE 1's, and they are the same under m1.
- Circle pairs whose centres are 30 ε apart and whose ends nearly coincide are left out of the check. My oracle is only first order there, and it had raised false alarms.

**5. `holding` failing: the pass's reason is dropped, but not by this PR.** See MINOR 2.

**6. A document.**
- Turned chains of 1 to 3 cuts, unions and intersections: half cylinders, quadrants, full drums and slabs on shared lines. Each holding of the last step is checked by sampling.
- 1e-9: 2,487 operations, 17,491 faces. m1 refuses 29 faces; this PR refuses 0. None is wrong.
- 1e-6: 220 operations, 1,579 faces. m1 refuses 1; this PR refuses 0. None is wrong.
- Over a box, through `boolean_op_with`: 65 operations, and the evidence is thin. 12 build and agree with their members (counts of faces and holdings, not keys), and only 2 of those read a run. 45 refuse where members build and 8 build nowhere. The box refusals I sampled were rim, containment and description escalations, not this reading.

**7. The rows can fail.** I ran a port of `a_listed_touch_is_asked_before_a_run`, with the fixture redrawn and the assertion and `unreachable!` corners kept. It is **red with the run asked first (m2), and red under m4**, at 1e-9 and 1e-6. I did not run the original in topo's unit binary. The four `shared_run_rows` ran nearly verbatim: green as shipped and red under m1, at both ε. The body's "has not been run" can be replaced.

## Findings

**MAJOR**: none.

**MINOR 1. No new row holds the "same side" half of a run. DEMONSTRATED, sure.**
- `crates/topo/src/boolean/shared_run_rows.rs`. With m5 all five of the PR's rows stay green, at both ε.
- In every shared-run row the faces lie on opposite sides of the run, or the area is found by a piece that is not on it.
- My line hunt catches m5 at once (600 wrong "no area" in 17,195 pairs). On the solids it showed as 23 refused holdings, not wrong ones.
- This is the exact risk the PR names. Two faces on one side of one turned line, with the same ends, would close it.
- I did not check whether an older topo row catches m5.

**MINOR 2. "No meeting on the list may hold the point" is not what the code ensures. DEMONSTRATED for one spline; the rest BY-INSPECTION, likely.**
- `touch_arc.rs`, `reads`: the doc from line 338 and the `discard: not-a-search` arm at 369.
- On a run, `Err` from `holding` can come only from a spline, since lines and conics list nothing beside a run. The carriers of a spline are met over the same spans, `about` returns `Along` without looking at `beside` or `undecided`, and the corners answer.
- I called `reads` on two spans of one spline with an undecided meeting listed beside the run: the corners were asked, as under m1.
- So the pass's refusal never survives there. I know of no sound body where the answer is wrong, since it needs a face boundary that nearly touches itself at the point.
- The sentence, and the body's "the list is asked first", promise more than this.

**NOTE 1. Phantom area on an eccentric ellipse, the same under m1. DEMONSTRATED; cause unsure.**
- Two 5:1 ellipse edges scaled 0.9 ε apart, faces on opposite sides, at 1e-9: `region_meeting` says they share area in 3 pairs of 17,492, both orders. The trace shows a run, then the corners.
- The error is towards area, not a miss, but it is a wrong answer on a path that this PR's doc calls right. It looks worth a tracker row.
- Reproduce with `faces E 41 150 0`; the first is r 1, ratio 0.2, both arcs 4.127257181443901 to 8.054952619831276.

**NOTE 2. The sliver table is of its own shapes. DEMONSTRATED, sure.** For line pairs all within the zero, with extra vertices and nearly coincident ends, about 17% still refuse (13,028 of 75,038 readings), by placement, meeting and corner escalations. The count is the same under m1. So "0.5 and 0.9 ε: no area in all" should not be read as general.

**NOTE 3. m3 and m6 survive every row and every hunt. DEMONSTRATED, sure.** m6 can only cost a refusal. m3 says that `shares_a_run` and `one_curve` were never told apart by an answer.

**NOTE 4. Hosted runs. Read only.** The frozen head's own run skipped every test job. The body's 2be3cf2de86 shows three green topo probes, and only `work/` differs after it, as the body says. I did not check the test counts.

## Style

Exercised: Q1, Q2, Q3, Q4, Q7, and Q6 lightly. Not exercised as such: Q5, Q8. The first two matter most.

- **Q1/Q7, `WithEdge` (`curve_face.rs`, `with_edge`) and `reads`: likely.** `shares_a_run` implies `one_curve`, so the two flags have a state that cannot occur. `settled` is documented as "beside a run no end is left undecided", and its reader at once overrides it with `one_curve`. That is three overlapping flags with the rule for combining them in one reader. `overlap.rs` reads `one_curve` for "along an edge" and `shares_a_run` for a line cell, close to one question asked two ways.
- **Q3, `a_listed_touch_is_asked_before_a_run`: sure.** It can go red, but its input is one no pass gives: two different circles, `one_curve: true`, with a touch listed. The only pairs that list a meeting beside a run are splines. The `Undecided` arm passes only because a kiss's carriers then say "touch"; on a real spline run they do not (MINOR 2).
- **Q2, the paragraph "The point is on the run": likely.** It argues kind by kind for something no type or check holds, and it is longer than the code it defends. The PR body argues the same again. A new curve kind would make it false silently.
- **Q1, three sources in turn in `reads`: unsure.** The pass's list, the pass's run, the carriers, then the corners from two places. For conics and splines the carriers repeat the pass's own reading, so the run arm is a cure for lines and a shortcut for the rest. The doc does not say that split plainly.
- **Q3, the box half of `a_run_of_a_boxed_length_answers_as_its_members`: sure.** The row's own doc says the box answered before too, so only its members can go red for this change.
- **Q4: likely.** I searched for other text saying that the overlap asks the carriers. `overlap.rs`'s module doc ("within the arc of a touch, by the touch") does not mention the run. `curve_pair/kind.rs` (`AtEnd`) and C5 in `crates/geom-brep/README.md` say that a reader at an end asks the carriers, and are still true off a run. I found nothing made false.
- **Q2, format: sure.** The re-worded module-doc line in `touch_arc.rs` (line 18) runs past 100 columns in a wrapped paragraph.
- **Q6: likely.** "Ellipses and splines rest on the argument above" is disclosed and has no tracker row. Ellipses are now drawn here; splines are not.

## Ran, read, not done

- **Ran:** the four probe binaries (`faces`, `boxes`, `solids`, `rows`) at opt level 1; `work.py lint` (0 problems, one warning about an ovoid row this PR does not touch).
- **Read:** the brief, style lane, implementer discipline, PR body (there are no comments), all of `touch_arc.rs`, the relevant parts of `overlap.rs`, `curve_face.rs`, `curve_pair.rs`, `pose.rs`, `runs_along.rs` and `whole.rs`, the closed and the newly opened tracker rows, and C5.
- **In DESIGN.md** I only located `[verdicts.apart]`, `[verdicts.bound]` and `[one-way.region]`. I did not read those clauses in full.
- **Not done:** topo's unit-test binary; the least ε; faces with spline edges through `region_meeting`; the body's `wlong`, `chain`, stepped-bar and `inset` counts, which I did not repeat; the two `wlong` documents in the new row.


# Decisions of the orchestrator

The verdict stands: no MAJOR, no second review. I read the delta.

- **MINOR 1: TAKEN.** A row with two faces on the SAME side of one turned line, with the same ends: they share area, at both ε, in either order, and the row is red where a run answers "no area" (m5).
- **MINOR 2: TAKEN as text.** Say what the code does: on a run, a list that could not place a meeting (a spline's alone) does not stop the corners from being asked. One tracker row in `work/boxfinish` (P3, E) for the spline: the pass's refusal is dropped there, on main as well, and no drawn row has a spline run; it holds the reviewer's fixture by name (`review/a-cut-in-doubt` e2bf6aba29, `probe/11811/`). The body says the same.
- **NOTE 1: TAKEN as a tracker row**, P2, with the reproduction. Not cured here.
- **NOTE 2: TAKEN.** The body's table says which shapes it is of, and that of drawn line pairs within the zero with extra vertices about 17 % still refuse, as on main.
- **NOTE 3: no action** beyond the next point.
- **Q1/Q7, the flags: TAKEN.** `shares_a_run` implies `one_curve`, so the two are one enum with three values (names yours), and the state that cannot occur goes. `settled` keeps its meaning only if its doc and its reader agree; if the reader always overrides it on one curve, the rule moves into the constructor.
- **Q2, the paragraph "The point is on the run": TAKEN.** Two or three sentences at most; the argument by kind is in the PR's body. Say there that a new kind of curve owes it.
- **Q3, `a_listed_touch_is_asked_before_a_run`: keep the row**, and say in its doc that only a spline lists a meeting beside a run, so that the fixture stands for one. The body: seen red with the run asked first (the reviewer's m2) and under m4.
- **Q3, the box half; Q4: no action.** Q2, the long line: TAKEN. Q6: ellipses are drawn now (17,492 pairs at 1e-9, by the reviewer): say so; splines are the new row's.
