# Review of PR 11907' $S/r11907.md; head -3 $S/r11907.md; tail -2 $S/r11907.md
cd ~/.local/share/cad-work/briefs-wt; git fetch -q origin boxfinish/briefs; git checkout -q --detach FETCH_HEAD
cat $S/r11907.md > probe/briefs/11907/findings.md
cat >> probe/briefs/11907/findings.md <<'E'

---

# Decisions of the orchestrator (2026-12-27T16:25Z)

**Mergeable once the fixes below are in.** Nothing here changes what the door answers.

- **M1: TAKEN.** The reviewer's scene is the row: a tab that holds the line between two stations (seed 1613's pose, written out), glued and built. It goes red where `Unread` is read as parted.
- **M2: TAKEN.** The P1 row and "What is left" are written again:
  1. what an unread pair leaves on the record (`CandidateRead::Unread`), and that a drive splits there;
  2. that it REFUSES at `f64` in an ordinary pose: a rod in a rod with flush ends, 9 of 200 unions, seed 34 as the scene;
  3. S1's cure: the door has just cut the stretch at both boundaries and placed the runs (`line_runs_through_faces`), and its answer is dropped. The row says so, and what that answer lacks (circles; a meeting at one point).
  It stays P1, and it is this lane's next unit after the shared run's far end. Before code: ten lines on whether the runs that the door already has can answer `stand_along` whole, for lines and circles, with the five stations gone.
- **M3: TAKEN as a row**, P1 M: an operation a hair off a touch ends as `ClassificationInvariant`, which is the error of a kernel bug, with the least pose of the report written out. The body names it.
- **M4: TAKEN**, the reason as the report gives it.
- **Mutants that nothing catches.** `rests_undecided` ignored: a unit row where a station is held with a reading left open, or, if none can be posed, the reason in a sentence at the guard. The order of the attempts: with the mend that is already agreed (the middle, then the directions, then the other four), and S2's sentence: the order is a price and nothing else.
- **The three boxes that certify over a member of another sign** (`TIGHT` 617, 688, 840; on main too): run them once with PR 11908 merged, which changes how `EndRunRead::At` is recorded. What is left is a P1 row with its seeds, and which reading, box against member. Search `work/` for `EntersRead::Enters` first.
- **Style.** S1: in the row (M2). S2, S3, S8: TAKEN. S4: TAKEN, a closed circle is asked at four stations. S5: TAKEN where the shared tail comes out shorter than the two. S6: TAKEN, one sentence in C4 that the two faces meet, as `[topo.one-record.boolean]` has it of every pair. S7: TAKEN: a direction whose reading was refused leaves the question undecided and not `Unread`, as `faces_parted` has it, in both functions; if a count moves by it, say so.

Beside the 1e-6 row that is already asked for: all new rows at 1e-9, 1e-6 and 1.37e-12, with their times alone. The orchestrator reads the delta; no second reading by the reviewer.
E
git add probe/briefs/11907/findings.md; git commit -q -m "Findings of the review of PR 11907, with decisions"; timeout 100 git push -q origin HEAD:refs/heads/boxfinish/briefs; git rev-parse HEAD; tail -2 $S/clipboth.log

---

# Decisions of the orchestrator (2026-12-27T16:25Z)

**Mergeable once the fixes below are in.** Nothing here changes what the door answers.

- **M1: TAKEN.** The reviewer's scene is the row: a tab that holds the line between two stations (seed 1613's pose, written out), glued and built. It goes red where `Unread` is read as parted.
- **M2: TAKEN.** The P1 row and "What is left" are written again:
  1. what an unread pair leaves on the record (`CandidateRead::Unread`), and that a drive splits there;
  2. that it REFUSES at `f64` in an ordinary pose: a rod in a rod with flush ends, 9 of 200 unions, seed 34 as the scene;
  3. S1's cure: the door has just cut the stretch at both boundaries and placed the runs (`line_runs_through_faces`), and its answer is dropped. The row says so, and what that answer lacks (circles; a meeting at one point).
  It stays P1, and it is this lane's next unit after the shared run's far end. Before code: ten lines on whether the runs that the door already has can answer `stand_along` whole, for lines and circles, with the five stations gone.
- **M3: TAKEN as a row**, P1 M: an operation a hair off a touch ends as `ClassificationInvariant`, which is the error of a kernel bug, with the least pose of the report written out. The body names it.
- **M4: TAKEN**, the reason as the report gives it.
- **Mutants that nothing catches.** `rests_undecided` ignored: a unit row where a station is held with a reading left open, or, if none can be posed, the reason in a sentence at the guard. The order of the attempts: with the mend that is already agreed (the middle, then the directions, then the other four), and S2's sentence: the order is a price and nothing else.
- **The three boxes that certify over a member of another sign** (`TIGHT` 617, 688, 840; on main too): run them once with PR 11908 merged, which changes how `EndRunRead::At` is recorded. What is left is a P1 row with its seeds, and which reading, box against member. Search `work/` for `EntersRead::Enters` first.
- **Style.** S1: in the row (M2). S2, S3, S8: TAKEN. S4: TAKEN, a closed circle is asked at four stations. S5: TAKEN where the shared tail comes out shorter than the two. S6: TAKEN, one sentence in C4 that the two faces meet, as `[topo.one-record.boolean]` has it of every pair. S7: TAKEN: a direction whose reading was refused leaves the question undecided and not `Unread`, as `faces_parted` has it, in both functions; if a count moves by it, say so.

Beside the 1e-6 row that is already asked for: all new rows at 1e-9, 1e-6 and 1.37e-12, with their times alone. The orchestrator reads the delta; no second reading by the reviewer.
