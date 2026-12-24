# PR 10218: blinded correspondence coding

Sources: `blind10218/A.md`, `blind10218/B.md` and `blind10218/protocol.md` (rules 5 to 7); nothing else was read. Line references below are to the two reports.

Verdicts: **A: APPROVE-WITH-FIXES. B: APPROVE-WITH-FIXES.**

## 1. Findings

"Style" is a point in a report's Style section, which carries no severity. A labelled finding holding separable points is split, and each part keeps the parent's severity (marked "part"). "How" follows the report's own tag; an untagged finding is INSP.

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | No test asserts `EdgeMeetingTangent`; `census/ties.rs:383` could answer another kind and stay green | MINOR 1 (A:22) | MINOR 1 (B:26) | DEM (surviving mutant) | INSP (grep; the pose that reaches it was run, B:13) | BILATERAL |
| 2 | Mirror: swapping edges and sides but not `from_start` turns no row red (`rest_facts.rs:293-295`) | MINOR 2 (A:23) | - | DEM (surviving mutant) | - | UNILATERAL A |
| 3 | Valid coplanar arc-arc pairs are tied, then refused by the question (`Uncertified`, `Departure`). A: the outside pair, tracker cover unknown. B: side by side and bored plate, no regression, side-by-side case not on the tracker row | MINOR 3, part (A:24) | MINOR 2, part (B:28) | DEM | DEM | BILATERAL |
| 4 | No row holds two arcs, though the body says the census's 15 include them | MINOR 3, part (A:24, A:34) | - | INSP (A tags the whole finding "run") | - | UNILATERAL A |
| 5 | Body and README:698-714 read as if tangent edges in general now pass | - | MINOR 2, part (B:28) | - | INSP | UNILATERAL B |
| 6 | Body says three slow rows; `nextest.toml` has four. B adds that the rows asserting `Embedded` over a tie as read are outside the fast set | MINOR 4 (A:25) | NOTE 6 (B:40) | INSP | INSP | BILATERAL (severity differs) |
| 7 | `injective.rs` docs still say "tier 3 kept" though a record now brings some ties (sites overlap, not identical) | MINOR 5, part (A:26) | Style (B:55) | INSP | INSP | BILATERAL (severity differs) |
| 8 | `crates/topo/README.md` "Whose tangency is it?" left on the old premise | MINOR 5, part (A:26) | - | INSP | - | UNILATERAL A |
| 9 | `held_to_facts` doc quotes two DESIGN sentences DESIGN.md does not contain (pre-existing) | MINOR 5, part (A:26) | - | INSP | - | UNILATERAL A |
| 10 | README edit replaces "A tangent meeting of a curved edge refuses", and the body does not say so / say whether it changes a ratified decision | NOTE (A:27) | unlabelled (B:42) | INSP | INSP | BILATERAL |
| 11 | A line 5e-10 inside the rim, truly crossing twice, ties as one tangent meeting and reads `Embedded`; taken as within the band. (B:17 measures certified depth up to 0.47 ε but raises no point) | NOTE (A:28) | - | DEM | - | UNILATERAL A |
| 12 | Cost: a valid wedge gave no answer in 6.5 min; tangent-plane faces take 31-47 s | NOTE (A:29) | - | DEM | - | UNILATERAL A |
| 13 | `tied_vertex.rs:177` always passes `horn: None`, against `rest_facts.rs:90-95`; no *Not yet* beside the rule | NOTE (A:30) | - | INSP | - | UNILATERAL A |
| 14 | `tied_vertex.rs:453` claims too much: ignores the displacement of an undecided tilt | - | NOTE 1 (B:30) | - | INSP | UNILATERAL B |
| 15 | The undecided-sine branch has no row; refusing there leaves 62 rows green (may be unreachable) | - | NOTE 2 (B:32) | - | DEM (surviving mutant) | UNILATERAL B |
| 16 | README:706 and `validate.rs:3131` misdescribe the arm: the code takes the lesser of the two pieces' extents, not the distance to the nearer end | - | NOTE 3 (B:34) | - | INSP | UNILATERAL B |
| 17 | `clearance.rs:7430` silently drops a tie whose `Tie::crossed` is `None` (safe, not loud) | - | NOTE 4 (B:36) | - | INSP | UNILATERAL B |
| 18 | Stale "Two line edges" in `rest_facts.rs:582`, `clearance.rs:6849`, `validate.rs:3136` | - | NOTE 5, part (B:38) | - | INSP | UNILATERAL B |
| 19 | Tracker file `the-question-cuts-no-circle-rim…md:55` still says the line-arc touch refuses | - | NOTE 5, part (B:38) | - | INSP | UNILATERAL B |
| 20 | `TiedVertex` reused for a meeting, so `from_start` has two meanings. A adds inert `sides` and `horn`; B adds that the public accessor's doc states only one | Style 1 (A:40) | Style, starred (B:54) | INSP | INSP | BILATERAL |
| 21 | `leaving_from` re-spells the walk convention of `walk_tangents` / `walk_departure_deriv2` | Style 2 (A:41) | Style (B:56) | INSP | INSP | BILATERAL |
| 22 | Test helper `tied_ends` (`injective.rs:1605`): unnamed triple, ray's x alone, name shared with `Rim::tied_ends`. A adds the `NaN` sentinel | Style 3 (A:42) | Style (B:58) | INSP | INSP | BILATERAL |
| 23 | `clearance.rs:7254-7255`: `turned` can never be true for a tangent meeting | Style 4 (A:43) | - | INSP | - | UNILATERAL A |
| 24 | `tied_vertex.rs:1-57` module header omits `read_meeting` | Style 5 (A:44) | - | INSP | - | UNILATERAL A |
| 25 | `injective.rs:1489-1495`: "a name that is no vertex" is unenforced; `extend` would replace silently | Style 6 (A:45) | - | INSP | - | UNILATERAL A |
| 26 | Verdict-only rows cannot tell which way's tie sits on which piece (why #2 survives, but a separate point) | Style 7 (A:46) | - | INSP | - | UNILATERAL A |
| 27 | `tied_vertex.rs:165-169` recomputes the gap `PointMeeting` already carries | Style 8 (A:47) | - | INSP | - | UNILATERAL A |
| 28 | `tied_vertex.rs:147-149`: "no lune" rests on an unstated line/circle dependence | Style 9 (A:48) | - | INSP | - | UNILATERAL A |
| 29 | `moved` and `turned` in `rest_facts.rs` repeat the same two loops | - | Style (B:57) | - | INSP | UNILATERAL B |

Not coded: A's Style 10 (A:49), which approves the disclosed deviations and raises nothing.

Rule 6 tally candidates: **none**; neither report raises a MAJOR.

## 2. Contradictions

One, narrow:

- **What the arm is.** A's claim 1 (A:8, run) reports "arms = chord to the nearer end" as holding. B's NOTE 3 (B:34) says that description is wrong: the code takes the lesser of the two pieces' extents, from below, which differs on a nearly closed rim. Both hold the code to be right; A names no nearly closed rim among its poses. So they differ on the description, not on a defect.

Differences that are not contradictions:

- Ratification (#10): A did not establish whether the replaced sentence was ratified; B sees no ratified decision changed.
- Tracker cover for arc-arc (#3): A did not find whether a row covers it; B says the plate case is covered and the side-by-side case is not.
- Mutants: B reports all but two of 17 went red or ran past its 80 s limit; A reports the `from_start` survivor (#2). B does not list that mutant. B's check that the carried `from_start` is right (B:20) concerns the code; A's point concerns the rows.

## 3. Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 3 | 4 |
| Test quality | 3 | 4 |
| Honesty of docs and comments | 4 | 4 |

## 4. Counts

As labelled in the reports, before splitting:

| | MAJOR | MINOR | NOTE | Style / unlabelled |
|---|---|---|---|---|
| A | 0 | 5 | 4 | 9 style (Style 10 not counted) |
| B | 0 | 2 | 6 | 5 style, 1 unlabelled |

Rows of section 1: 29 distinct findings, **8 bilateral** (1, 3, 6, 7, 10, 20, 21, 22) and **21 unilateral: 13 A** (2, 4, 8, 9, 11, 12, 13, 23-28) and **8 B** (5, 14-19, 29).

Unilateral at MINOR: A has one whole finding (#2) and three parts (#4, #8, #9); B has one part (#5).
