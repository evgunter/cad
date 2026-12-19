# PR 9591, delta read 2 (the last)

Frozen head `431f54d571dc768e6514ba258b2a2897ff8529e1`; unit base
`02e8b146d2f5cf0fe46d6f989d86173371433053` (`git merge-base origin/main
431f54d571`). Brief: `oneround/briefs @ b0796aea00`,
`briefs/conic-distance-walk-delta-2.md`, read in full. The pass is the
diff `f226cc42c4..431f54d571` less the main merge.

Isolation: I have fetched, checked out and read no other review of this
PR, no review branch but my own, no scratch file, no PR comment. I did
not read the fix lists. To attribute a red job I read the check runs
(names, conclusions, one job log line) of other PRs' heads; nothing
there concerned this PR.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The stop-end MAJOR of delta 1 is fixed and both MAJORs of the
first read stay fixed. What is left is three MINORs and notes; none of
the MINORs is a wrong answer on in-box geometry. The fixes I would ask
for before or right after landing are MINOR 1 (the judge) and the PR
body stating MINOR 2 as it stands.

## 1. My findings, each against the code

| Finding | State | Evidence |
|---|---|---|
| Read 1 MAJOR 1: near-axis torus jet division, `ImpossibleCount` | fixed (as at delta 1) | `review_axis_aimed` 400 of 400 right on this head |
| Read 1 MAJOR 2: uncertified end run read as "no meeting" | fixed at both ends | below |
| Delta 1 MAJOR: stop end drops the refusal (27 refused on main answered with no meeting) | **fixed** | below |
| Delta 1 MINOR: only the two extreme readings compared | fixed | `place_by_runs` reads none, each end alone, and all; mutant E3 (no single-end readings) reddens 2 rows |
| Delta 1 MINOR: no row for an end in the gap | fixed | `slack_end_rows::an_arc_ending_in_the_bands_gap_answers_as_main_does`, `end_gap_edge_rows`; mutants E2 and E4 each redden rows |
| Delta 1 MINOR: 42 of main's meetings per end refused (D3) | not fixed, ruled, pinned | section 4 |
| Delta 1 MINOR: wrong answers out of the box where main refused | not fixed, ranges restated | section 3 |
| Delta 1 style: `(u8, bool, bool)` | fixed | `PlaceShape` |
| Delta 1 addendum: end-held meeting's parameter off the arc | documented, judged | `Meeting.place` doc; `settled_meetings` judges by `on_span` |

Stop end, demonstrated. `review_end_past_crossing`, 3,456 arcs per end,
base against head, the arc's end within ε of the surface by the exact
oracle and the root just off the arc (base → head):

| | start | stop |
|---|---|---|
| no meeting → refused | 307 | 307 |
| meeting → meeting | 296 | 297 |
| meeting → refused | 42 | 42 |
| refused → meeting | 73 | 72 |
| refused → refused | 590 | 590 |
| refused → no meeting | 0 | **0** (27 at delta 1) |
| no meeting → no meeting | 3 | 3 |

The code: `place_past` and the refusal's hull both pass the run through
`super::ascending`. Mutant E1 (both removed) reddens three rows of this
unit.

## 2. Uncertified runs and the end in the gap

- **The gap fall-through is exactly main's reading, not wider**
  (`sure`). Main's `run_within` (base, `carrier_distance.rs:404`) never
  read the ends: a run was on only if every piece certified. The head
  reads the ends first; an end decided off gives `Off` (main: a piece
  could not certify, so false); an end in the gap reads the pieces and
  maps `Uncertified` to `Off`, so the run is on exactly when every
  piece certifies, which is main's. On the probe the gap-end outcomes
  are identical base to head: 143 answered with no meeting and 13
  refused per end, and 261 per end with the end past Kε.
- **No conic path reads an uncertified run between two ends within the
  zero as a decision** (`likely`): `review_two_uncertified_runs`, 45
  arcs with the bulge in the gap refused, 45 with it past Kε refused,
  45 with it within ε answered. Mutants E1 to E4 on the pass's code all
  red.
- **Still two-valued, as on main** (NOTE, `sure`): the non-conic doors
  (`cross.rs:1484`, `three_ways` only for `ConicTorus | ConicQuadric`),
  the located arm (`cross.rs:2079`, `on(run) == RunReading::On`) and
  topo's `face_reading.rs:188`. These read an uncertified run as not
  joined, which is main's decision, so the unit does not worsen them;
  the conic doors' new refusal does not reach them.

## 3. The zero-meeting answers and the out-of-box answers

- **The three per end** (six arcs: ε 1e-12, the end 1e-3 m past the
  root; circle R 100 / r 0.01 at roots 3.141688 and 6.283090, both
  ends; ellipse 3.141698 at stop, 6.283080 at start). The end stands
  9.99999947e-13 m off by the exact oracle, 5e-20 under ε, and
  1.0000004e-12 at f64, so the kernel reads it in the gap. Main gives
  the same answer on all six. They are in the box. I read them as the
  open "end in the gap" question at the band's edge, not as a defect of
  this unit (`likely`): by the exact standard the end is owed a
  meeting, by 5e-20.
- **No head answer on in-box geometry fails the standard where main's
  did not** (`sure` on what I ran): batteries of 6,000 rows × 3 ε per
  kind are byte-identical to the delta-1 head's; 25,262 in-box sphere
  and wall answers all right (worst 0.24 ε), torus 13,793 right, 4,207
  refused, 0 wrong.
- **Out of the box, 2 answers are wrong where main refused, and 32 more
  miss the standard** (MINOR 2, below): all 34 at ε 1e-12 on circles of
  radius 1,486 m to 1.5e6 m.

## 4. D3

- **The refusals are sound** (`likely`). The second root's run to the
  held end has a middle in the gap; under the ruling that such a run is
  not decided, whether the root joins the end is not decided, and
  `place_by_runs` refuses where its readings differ. My probe: 42 of
  main's meetings per end become refusals, none becomes a different
  answer.
- **I found no wrong answer among D3's answered arcs**, but I did not
  judge them independently: the row judges them with
  `settled_meetings`, whose blind spot (MINOR 1) is the class "no
  meeting at an end that is owed one". On my own probe that class is
  empty apart from the six band-edge arcs above.
- **"Not natural" is fair for authored models, less so for imports**
  (`likely`). To meet D3 a user must model a conic that stays within
  about ε to Kε of a torus over a long stretch with two crossings on
  it: a circle or ellipse about 1e-7 m off a Villarceau circle of an
  R 10 / r 1 torus at ε 1e-9, trimmed to start or stop within
  millimetres of one crossing. Nobody draws that; a near-coincident
  section from another kernel's export can be that.
- The cost is a refusal (typed, escalated, the end's meeting among what
  it found) where main answered. The PR body should say so in those
  words (MINOR 3).

## 5. Defects the pass introduced

- **None found in production code** (`likely`). Read: `run_within_reading`,
  `place_by_runs`, `PlaceShape`, `place_past`, the `Meeting.place` doc.
- **No f64 rounding bound added** (`sure`): the pass's added production
  lines hold no `EPSILON`, ulp, `next_up` or literal slack.
- **Restated rows are at least as strong where I tested them**
  (`likely`): each of the four mutants on the pass's code reddens rows;
  the D3 row pins 37 answered and 23 refused.
- **Hosted run on the head, read when finished.** Red: `test (kernel)`
  (15,303 of 15,304 at each ε; the one red is main's
  `enclosure_mints::every_variant_of_held_is_a_named_mint`), `demos
  (tour walk at eps 1e-12)`, and `gate ok` after them. Every other job
  is green, the slow set included.
- **The tour red is main's, not this unit's** (`sure`, demonstrated).
  `eps_regression::tour_runs_green_at_eps_1e_12` fails at
  `demos/tour/src/walls.rs:85`, "wall 3 ... the wall MOVED". I ran the
  same row at the unit base `02e8b146d2` with the `ci-tour` profile: it
  fails with the same message (238 s). Two other PRs' heads fail the
  job with the same line. `demos/` is identical between base and head.
  It was green on `f226cc42c4` because main moved since. It is not
  among the standing reds the brief names, so it wants a line in the PR
  body.

### MINOR 1: `settled_meetings` cannot see an end owed a meeting (`sure`, BY-INSPECTION)

`conic_oracle.rs:299`. The judge checks every meeting it is handed and
every true root on the arc. An arc whose end stands within ε with the
root just off the arc, answered with no meeting, passes: nothing is
handed for the end, and the root is not on the arc. That is the very
class this unit's MAJORs were about, and the rows that pin them
(`slack_end_rows`, `end_gap_edge_rows`) use this judge for "every arc
answered holds the settled standard". The rows also count meetings and
refusals, which is what bit under my mutants, so the pins hold today;
the sentence overstates what the judge checks. Fix: have the judge take
"each end within ε by the oracle whose stretch to the nearest true root
is within ε" and require a meeting there, or narrow the doc sentence.

### MINOR 2: out-of-box answers wrong where main refused (`sure`, DEMONSTRATED at delta 1, unchanged)

2 wrong and 32 short of the standard, all outside the session box. The
pass restates the ranges and says the box is checked in topo. Stays as
ruled; the PR body should carry the count.

### MINOR 3: D3's lost meetings (`sure`, DEMONSTRATED)

42 per end on my probe, 23 of 60 on the lane's row. Ruled and pinned;
state it in the PR body as an answer main gave that the head refuses.

### NOTES

- Six band-edge arcs answered with no meeting, the same on main
  (section 3).
- Non-conic doors, the located arm and topo's reader stay two-valued
  (section 2).
- Mutant E1 also reddened `curve_pair::pose::window::oracle::
  each_window_reading_holds_on_a_dense_distance` once; it was green
  under E2 to E4 and on the hosted run. Consistent with the lane filing
  it as a flaky fuzz row of main's; I did not chase it.

## 6. Style lane, on what the pass added

Questions exercised (`docs/prompts/reviewer-style-lane.md`): does a
name say what the thing is; does a comment state the present and not
the history; is a type doing a tuple's job; is a doc claim true of the
code; is a number in a doc sourced.

- `PlaceShape` replaces the tuple and reads well (`sure`).
- `Err(_) => an_end_in_the_gap = true` in `run_within_reading` names
  every `decide` refusal "in the gap". Today `decide` refuses only
  there; the name would mislead if a second refusal kind appeared
  (`unsure`, NOTE).
- Comments in `run_within_reading` and its doc say "as main read it"
  three times. That is history, true only until this lands; say "not
  joined" and leave main to the PR body (`likely`, MINOR-style).
- `Meeting.place`'s doc carries "measured up to 6.2e6 ε of arc" with no
  source; name the row or drop the figure (`likely`, NOTE).
- `.unwrap_or_else(|| super::ascending((t, t)))` in `place_by_runs` is
  unreachable (the function returned when `uncertain` was empty); a
  silent default on a path that cannot happen sits oddly with
  fail-loud (`likely`, NOTE).
- Row names `an_arc_ending_in_the_bands_gap_answers_as_main_does` and
  `..._keeps_mains_meeting` will name a branch that no longer differs
  once merged (`likely`, NOTE).

## What I ran

Own target dirs outside the worktree, one build at a time. Probes
`review_end_past_crossing`, `review_axis_aimed`, `review_slack_end_c7`,
`review_start_before_crossing`, `review_two_uncertified_runs`, the two
batteries, on base and head; four mutants over 671 rows; the ε 1e-12
tour row at the base. Probe edits live only in scratch worktrees; this
branch holds reports only.
