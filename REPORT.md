# Review of PR 12242 at b9e278b6f87d473eb5eac7d37fdca3164e6043ea

**Verdict: APPROVE-WITH-FIXES.** I found no wrong body, no wrong map and no change to any body
that main shells. What is wrong is the claim. A stepped, chamfered or tapered shaft with a
keyway still refuses because of where its seam is, in the poses that the PR says are done, and
the row that would hold this is closed. The fixes are text and a tracker row, or for most of the
poses one arm of `may_turn_on`.

How I measured: my own drawing of a shaft (a meridian, slots, each surface moved by its own
distance), its own quadrature for the volume, every edge and mesh vertex of the result held to
that drawing, and every row of the map read against it (surfaces, seam angle, part of the
wall). 665 cases, on the merge base (ac5ec1f412a) and on the head, at 1e-9, 1e-6 and 1.37e-12.
"One seam" below is a shaft revolved whole.

## MAJOR

None.

## MINOR

**m1. A shaft with a keyway does not shell wherever its seam is: `MayTurnOn` answers `NoCut` for
`PassCause::UsedUp`.** `ReplaceFaceError::may_turn_on`, `crates/topo/src/replace_face.rs`.
DEMONSTRATED, sure.
A keyway that runs across a step or out of an end parts the step's ring, or the chamfer, into a
sliver between the seam and the keyway's side. The inset closes that sliver, `pass_cause` calls
the face used up, and no cut is tried. The seam made the sliver, so taking the cut off helps.
- Input: radii 10 and 8.5 mm, step at z = 0, keyway half width 2.5, floor 5.5, 1 mm walls, one
  seam. Keyway z -12 to 12: refuses at 15°, 16°, 17°. Running out of the narrow end: at every
  degree from 15° to 22°.
- Input: radius 10 with 2 mm chamfers, the PR's keyway run out of an end: 24°, 25°, 26° refuse so.
- The words: "a wall this thick leaves the flat face, 0.0002408707 m across, no width ... use a
  thinner wall". The part has no such face that a person drew, and turning the shaft helps.
- Main refuses the same bodies in the same words, so this is no regression. It is an ordinary
  part inside the title, the body's first sentence, and the title of the row that the PR closes.
- With `UsedUp(_) => EndsOf(edge)`, and the three other arms of m2, m3 and claim 5 (`MUT=fix-*`
  on my branch), all 45 seams from 1° to 45° of both stepped shafts shell, to the drawing's
  volume, mesh and map. All six keyed-shaft rows stay green. I did not run other suites with it.

**m2. A seam that stands on the keyway's side refuses `TogetherEdgeDisagreement`, and that is
`NoCut` (claim 5 falls).** Same function. DEMONSTRATED, sure.
The seam starts at the keyway's own corner. The corner moves with the side and the seam's other
end keeps its angle, so the seam is no line on the moved wall.
- Input, round numbers: radius 10, keyway half width 5, seam at 30°, closed or run out of an
  end; or a flat at 5 mm from the axis over part of the shaft, seam at 60°. Also the PR's own
  shaft at `asin(3/10)` = 17.4576°, and within 1e-7° of it at 1e-9.
- The words end "There is no way through yet". That is untrue: turned by 1°, each one shells.
- With `Edges([edge, edge])` for it each shells: volume, tier 3, mesh and `origins_stand` hold.
- So "the half turn has every pose" fails here, and also where the seam lands on the keyway's
  moved side (`asin(4/9)`, 26.387°, within 1e-5° at 1e-9 and at least 1e-3° at 1e-6). That one
  refuses `CutNotLaid(Touches)`, with advice that works.

**m3. Where a cone's seam crosses the keyway's side, the shell refuses, and not in the words of
its cause.** `cuts::refused_on` and `TakenOff::unjoined`, `crates/topo/src/cuts.rs`.
DEMONSTRATED for the refusals; the cause is read off a trace and the code, likely.
- Input: a cone from radius 12 to 9 mm over 60 mm, the PR's keyway: one seam at 16° or 17°, or
  17° to 19° with the keyway out of an end. The chamfered shaft of m1: 18° to 22°. A move
  through `offset_charts_together`, in or out, refuses likewise.
- Trace at 17°: first `MovedCornersPass`, the seam comes off, then `MovedEdgesMeet` on edges
  14v1 and 18v3, neither of them a cut. The corner that the seam left on the side's hyperbola
  looks still there, between two arcs that do not join. `unjoined` reads corners alone, and a
  `MovedEdgesMeet` names none, so `ArcsUnjoined` is not said. The person reads that two edges
  meet, "where one of them is a round wall's seam", and neither is.
- `refused_on` also misses a cut that ends at a corner of the two edges named. Trying those
  (`fix-ends`) did not make these bodies shell.
- The general door shares both functions.

**m4. The residue is on no tracker row and no design page.** `work/shell/a-keyed-shaft-whose-
inset-slides-a-seam-into-the-keyway-refuses.md` (closed here), `crates/geom-brep/README.md`
("Cuts of a round wall"), `crates/topo/src/offset_axial.rs` (module docs). BY-INSPECTION, sure.
The README's rule says that a cut comes off where a corner of it "passes another"; m1 breaks it.
CLAUDE.md asks for a *Not yet* beside such a rule with a link to its row, and there is none. The
module docs say without limit that `move_past_cuts` takes the line off. File m1, m2 and m3, and
narrow the title, the body and the closed row to a shaft of one radius.

**m5. No row slides a cut on a cone through this door, so the nappe's turn in `carried` is not
tested.** `offset_axial::carried`; `crates/sweep/tests/shell_keyed_shaft.rs`. DEMONSTRATED, sure.
Two mutants live through all six new rows: the turn dropped (`m.distance` passed for `d`), and
the nappe always `Opening`. The first also lives through all 44 `shell_pipe_tee` rows; the
second is caught by one of them, through the general door. On my cones and spools each turns 51
shells or moves into refusals (194 build on the head, 143 with either), and none into a wrong
body. The code is right. The cone of m3 with its seam at
21° (12 mm at the bottom, 9 at the top) shells on the head, refuses on main, and kills both.
The same cone upside down kills neither, so the nappe has to be the mirror one.

## NOTE

**n1. What the looser oracle lets pass.** `test_support::origins_stand`. DEMONSTRATED, sure. I
put faults into true records and asked both checks. With the seam at 5° (cut by the keyway
before and after), the two arcs of the rim of a keyway's end, one each side of the seam, can
have their names swapped, at both ends. Main's check caught both swaps, the new one neither: the
two faces are one wall and the arcs lie within `reach`. Every swap of two faces, and every face
said to be another, is still caught, in six poses. The restriction to `of_two_walls` is pinned
by nothing: without it every row is green. Reading the edge's own angle against the seams, or a
smaller `reach` for rim arcs, would close it. PR 12183 (open) rewrites the same closure and the
type of `faces`, so whichever lands second has to merge this by hand.

**n2. Cost.** DEMONSTRATED, sure; optimised at level 1, on a shared machine. A shaft of `m`
steps, a keyway in each, its seam in the way of all, the last keyway touching it, so that it
refuses in the end:

| steps | head | main's path (first refusal returned) |
|---|---|---|
| 4 | 0.07 s | 0.02 s |
| 8 | 0.50 s | 0.06 s |
| 16 | 5.3 to 6.4 s | 0.33 to 0.55 s |

One move for each line, as said, so the ratio is about `m`. The open row `a-shell-that-lays-cuts-
again-marches-every-section-once-for-each` names the general door alone; it now holds of both.

**n3. Two control rows are in the slow set for good.** `a_flat_or_splined_shaft_has_no_seam_and_
shells` (12.9 s) and its STEP twin (4.6 s) never enter the changed code, as the body says. Six
shells to show that a wall has no seam is much; one flat and one spline would do. Likely.

**n4.** The body still says "Running now ... draft until they are green". I did not check those.

## The claims

1. **No wrong body: held.** At 1e-9, of 665 cases 545 build and 120 refuse, none wrong in volume,
   tier 3, mesh, place or map, and `origins_stand` agrees. At 1e-6, 412 and at 1.37e-12, 561
   build. There 16 were flagged by my labels alone, where the seam is within 1e-7 m of the side
   and my check cannot tell them apart; none in volume, tier 3, mesh, place or `origins_stand`.
   That every edge and mesh vertex lies on the drawing's boundary stands in for a self-crossing
   test; I ran no segment-against-segment one.
2. **Same bits: held.** Every case that main builds (343, 264 and 323 at the three ε) has the
   same hash of the whole body and its naming on the head.
3. **`carried`: held.** Cylinder, bore, cone and a spool with both nappes; inward, outward,
   sides alone, wall alone, and six unlike distances in one solid. The worry about a cone is
   unfounded: a generator moves by one translation, since its normal is constant along it. What
   fails on a cone is the joining of a hyperbola's arcs (m3), and not the translation.
4. **The refusal: fell in part.** Where nothing helps it is not always main's: `move_past_cuts`
   returns the last refusal and not the first (m3; a seam that touches). The touch's is better
   than main's. Those of m1 and m2 do not say the one thing that helps, and m3 names the wrong cause.
5. **`NoCut` for the three: fell** for `TogetherEdgeDisagreement` (m2). I found no pose for the
   other two. `UsedUp`, which the claim does not list, is the one that matters (m1).
6. **Other shapes.** Shell at every seam I tried: a bore with a keyway, wedges with a cut on
   their wall, two solids in one body and either of them moved alone, three to five arcs, a
   keyway with round ends (it takes the general door), thickness 0.1 to 2.5 mm. Fail in part:
   tapers (m3), steps (m1), the seam on the side (m2). Twelve arcs with two seams that end up
   inside one keyway refuse: the wall part between them is parted in two, a gap that has a row.
7. **The looser check:** see n1.
8. **Time:** see n2.
9. **Mutants.** Killed, each by four of the six rows: the translation's sign, no translation,
   the map dropped, `taken.standing` replaced by all faces, main's strict oracle. Alive: the
   nappe's turn, the nappe itself (m5), the oracle without `of_two_walls` (n1).
10. **Opened shells: held** for an end, both ends, the keyway's floor, its side and its end, at
    12°, 20° and 60°; the whole wall and the whole slot refuse as on main, by gates of the
    designation. **Names through an edit: held**: 0.1, 1, 0.1, 1.5, 1, 0.1 mm walls, keyway
    closed, run out, and with four arcs. The names come back equal, every face keeps its name
    throughout, and 73 to 100 names are in both. **STEP: not settled**, I ran nothing.
11. **Structure.** Sharing `line_carried` is right, and the two `carried` are short enough to
    leave. `as_minted` is one more home of the turn, not one (Style 1).

## Deviations from what the PR and its row say

- "Wherever its seam is", "at every seam", "which is every pose": not so (m1, m2, m3). Silent.
- "The arithmetic of the move is unchanged": so. The looser check and the controls: reported.
- That `offset_charts_together` can now hand back other keys than it was given: silent (Style 3).

## The rubric

- Idiom and structure: **4**. One loop serves both doors, and the diff is small and well cut.
- Test quality: **3**. Volume, mesh and origins at 72 seams is a strong row and kills the main
  mutants, but only on cylinders of one radius; the nappe and `of_two_walls` are unpinned.
- Doc and comment honesty: **3**. The controls and the looser check are owned to; the title, the
  module docs and a row's doc claim every pose.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files that the diff touches. The ones that
matter most are 1 and 3.

1. **The nappe's turn still has two homes** (Q1). `offset_axial::as_minted` and the loop of
   `replace_face::offset_charts_staged` do the same: match a cone, ask `group_nappe`, turn the
   distance. Each has its own long paragraph on "a consumer obligation", in nearly the same
   words. The body says the move and the translation now read one, which is true of one door.
   `offset_nappe.rs` is where both could read it. Sure.
2. **`StagedMove::asking_nothing_of_the_factor` is said to be "a move that changed no
   topology"**, and `offset_charts_together_staged` calls it and then overwrites `moved` with a
   map that says otherwise (Q4, Q5). Sure.
3. **`offset_charts_together`'s public docs do not mention the map** (Q4). They speak of the
   joins alone. A caller that kept its keys across the move was right until now, and is not where
   a cut was laid. `OffsetOutcome::moved` says it; the door does not. I did not sweep its
   callers in tests and demos. Likely.
4. **`carried` drops a refusal** (Q7): `as_minted(..).ok()?` makes an escalated nappe reading
   into "no line moves here", and the loop then returns the earlier refusal. The move itself
   asks the same first, so it may be out of reach. Unsure.
5. **"Half a turn has every pose"** on `a_keyed_shaft_shells_at_every_seam` (Q3, Q5): it has 72
   poses, and the two kinds that refuse lie between them. Sure.
6. `scope_of_moves` runs in the door and again in each `move_together` (Q7). Right for a body
   whose faces changed, a repeat for the first try. Unsure that it matters.
7. `own()` in `shell_keyed_shaft.rs` returns `[(usize, usize); 2]`, which its reader has to
   decode from the doc (Q7). Unsure.

## Executed, and not

- Ran: the probe on both sides at three ε; seams 1° to 45° on eight shafts, with and without the
  fixes; nine mutants or switches on the six keyed rows, two of them on the 44 pipe-tee rows; six
  fault poses on the oracle; the cost table; the edit probe.
- "Main's path" in n2 is the head's code with the loop cut off after its first refusal, not
  main's binary. The later runs used a build with the switches in it, all off.
- My first pair of runs compared one binary with itself, since both worktrees share a target
  tree and cargo reused main's `topo`. I found it by checksum, rebuilt, and threw the runs away.
- Not reached: STEP; the full `sweep`, `topo` or `editor-core` suites; clippy and the gates; the
  interval scalar; a segment-level crossing test; m1's fix on the general door's rows.
- No sight of another review, of `analysis/` or of the logs.
- On `shell/review-12242`: the probes (`probe_12242.rs`, `probe_rows.rs`, `probe_edit.rs`), then
  the mutants as a commit of their own (`MUT=...`), which is not for main.
- Start 15:35 UTC, end 17:06 UTC, 2026-12-29. Tokens, from my own transcript up to the writing of
  this report, each message id once: input 86, output 68,036, cache write 2,212,237, cache read
  7,489,122.
