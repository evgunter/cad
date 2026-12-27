PR 11867: the delta reviewer's report, whole and unshortened. What I propose stands after it, under a line of its own.

=== REPORT ===
# PR 11867 at 3e1aeefd986, delta review since 40714eb69b0

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 4 NOTE. The last review's MAJOR is cured for spans with ends. The one hole I found (an endless spline whose seam is a corner) is main's too, with the same counts.

"Main" is 5ad9b6fdee7, the main that is merged in. My binaries were built at opt-level 1, asserts on. Mutants are my own, switched at run time.

## Claims

1. **Leg hold cures the MAJOR: held for spans with ends, broken for endless ones** (MINOR 1).
   - **Zigzags, corners, clusters, folds** (seed 401, 1e-9, 1e-6 and 1.37e-12): of 96,000 readings here, 0 wrong. Main has 10 wrong (4 lost, 6 in-gap corners answered over).
   - **Sensitivity**: with the leg hold off, zigzags alone give 32 wrong in 24,000, so the harness sees the fault.
   - **Spans trimmed beside a crease**: 10,000 readings, 0 wrong here, 4 on main.
   - **Curved cubic legs** with a near touch beside a crossing on one leg, exact truth: 18,000 readings at 1e-9, 0 wrong. The body's third "Not in this PR" item was not reached.
   - **Creases inside a short piece**, by argument: a middle cut is made only in a crease-free piece. So a stopped piece that holds a crease ends at creases or span ends, and its polish is held to that same short run.
   - **Undecided place on a leg**, by argument: `off_leg` takes it as off, so the polish is held.
2. **`at_crease` is covered: held.** All 6,000 readings of arcs and lines that end on a corner answer. By argument: a pair on its own leg has no crease between it and its piece.
3. **One pair's places on the record: held by reading**; each branch of `read_polished` passes the other set once. **"The same record as its members" is not so for `meet` as a whole**: 20 to 34 of about 220 closed boxes of the ellipse row differ from a member's record. The body says so, and that row compares answers only. I did not trace how much of it comes from `read_polished`.
4. **The merge: held.** The one production caller with no window is `one_spline_run`'s witness, on a fresh `Found`, so its ring is empty. The boxes of claim 5 found no contradiction of either `prunes`.
5. **The three rows: held.** I saw each go red under the fault it names:
   - undecided taken as shown: 434 of 986 boxes contradicted;
   - unbounded charged nothing: about 2,300 of 6,000;
   - no charge at all: 7 of 228 and 8 of 246 ellipse boxes, plus the `found_meeting_rows` row that the body names.
   - The first row also catches the first proof losing its zero. The truths of the first two are independent. The third's is `meet` at `f64`, as the module doc implies.
6. **The body: held but for MINOR 2.** I did not re-run its tables. A `geom-brep geom geom-core profile` probe is green on this head.

**Other harness** (#11002's review, ten families, 6,000 readings, stops log stubbed out): no strayed reading here, 32 on main. The "crossing past the zero" lines are the same on both (68).

## Findings

**MINOR 1. An endless spline whose seam is a corner is answered over in the gap, with a meeting that is not on the curve.** `walk.rs:52`, `:265` (`on_leg`), `:241` (`leg`). DEMONSTRATED; main does it alike.
- **Pose**: a closed triangle of degree 1 to 3, `endless()`, its seam corner 3 or 6 zeros off a line. It answers `Ok` in 466 of 792 readings, 68 of those with two meetings. The same spline with ends, or with its seam elsewhere, refuses every time.
- **Why**: nothing holds the polish at the seam, and past it the spline's polynomial runs on. The hit reported is `On { t: -7.6e-8 }` on a span `(0, 3)`. `crease_values` lists interior knots only, so the seam is no leg end.
- **"A turn past it is far enough" is right for a conic, not for a spline.** It needs a tracker row at least. `census/curved.rs:491` makes any edge on a conventional vertex endless, but I did not show that a body reaches this pose.

**MINOR 2. The body gives the wrong reason for part of the cost.** It says what is refused that main answers is "legs of a few zeros". DEMONSTRATED otherwise for zigzags:
- At 1e-9 all 14 answers lost to main come back with the leg hold off, as do 18 of 36 at 1e-6 and 12 of 14 at 1.37e-12.
- The three poses that I opened have legs of 5e-5 to 0.18 m. A corner 4.5 to 7.5 zeros off is in one stretch with a crossing on the next leg, but outside that meeting's ring, so it refuses on `PairGap`.
- So the cure has a price of its own, unnamed. It is small beside the gains (216, 191 and 182).

**MINOR 3. `on_leg` can hold a polish past its span's end.** `walk.rs:265-277`: a crease beyond a trimmed end replaces the end, though the doc says "no further than the leg" of `hold`, and the module doc says polishes are held to the spans. DEMONSTRATED by clamping the leg to the span: 8 of 15,000 aimed readings change, from an answer here to a `OneStretch` refusal. No reading I drew is wrong by it, so either clamp it or say why not.

**NOTES**
- Lost against gained at 1e-9, 8,000 readings a family: clusters 145/611, corners 52/496, folds 127/67, zigzags 14/216. Folds are a net loss of answers.
- The first proof without its zero is not seen by 6,000 zigzag readings, only by rows. The rows are needed.
- `poly_boxes` closes no box about a corner, so claim 1 over boxes rests on the member rows. `box_sweep` closed 44 boxes with no member that differs.
- The member rows draw a new seed each run. Row 1 answered 85 to 110 boxes against a floor of 50, so it is unlikely to flake.

## Style

- **`walk.rs:583-587`, `stops`' doc** (sure, matters most). It says a strayed polish makes a wrong answer "which no reading holds", and cites `work/shell/a-polished-pair-...`. This PR closes that row, and `strayed` is that reading. Q4: look for other citers.
- **`walk.rs:52`** (sure). "An endless span holds nothing" is no longer so: `on_leg` holds one to a leg, or to a turn past.
- **`walk.rs:241-277`** (likely). `leg`, `off_leg` and `on_leg` pass a bare `[Option<T>; 2]`, with closures `past` and `below` of opposite default on doubt, and `halves` has a third. A small `Leg` type would carry the rule once.
- **`on_leg`'s two cases for `hold`** (likely). It takes `hold` and then uses only whether it is `Some`, re-reading the ends from the span. MINOR 3 comes from that.
- **`strayed`'s doc** (unsure) is longer than its body and carries the open issue's story.
- **`read_polished`** (unsure) is better than the version last reviewed, but `pair`, `places` and `more` are still three variables that must change together.

Questions exercised: Q2, Q3, Q4, Q5, Q7; Q1 lightly.

**Rubric**: structure 3, tests 5, honesty 4.

**Not looked at**: `topo`, `sweep`, `editor-core`; clippy and the gates; `Dual` and `Sym`; the slow rows outside `curve_pair`; timing; the body's own tables. `aimed_boxes` with splines gave nothing (no clean middle). Probe and mutants are kept in `/tmp/claude-0/s/409990480728/scratchpad/keep/`. Nothing was pushed or commented.
=== END OF REPORT ===


# Decisions of the orchestrator (2026-12-27 11:45Z)

- **MINOR 1**: not cured here, since main answers the same poses the same way. A row in `work/boxfinish`, P1, with the pose and the counts, and it is this lane's next unit before PR 11002: the seam of an endless spline is a leg's end wherever the net does not run smoothly through it. "Done when" includes whether a body reaches it through `census/curved.rs`'s endless edges. The sentence "a turn past it is far enough" is narrowed here to conics.
- **MINOR 2**: the body names the leg hold's own price, with the counts, and says that folds lose more answers than they gain (127 against 67 at 1e-9).
- **MINOR 3**: clamp the leg to the span, with a row on a trimmed end.
- **Style**: `stops`' doc, and a search for whoever else cites the closed row; "an endless span holds nothing"; the `Leg` type, since the clamp is written there anyway. `strayed`'s doc keeps the rule and drops the story. `read_polished`'s three variables: only if it falls out.
- **Claim 3's correction** (whole records of `meet` differ between a closed box and its members, 20 to 34 of about 220): the body says it already. It needs a tracker row with that count if none has it.
- After the fix pass my own read of the delta is enough.
