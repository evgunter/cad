corner-readings, round 12, plus the items still owed from your 09:54Z, 09:56Z and 10:20Z messages. Everything was run locally on the prototype (86914329a, CORNER_MODE=encl SLACK2=1) in my probe worktree. New gate: CR_INNER. Under it, turn_from(lo) = (lo, wrap_by(lo,1).lo()), and full_turn() = (0, turns(1).lo()); it applies to every whole-turn window. CR_SEAMSTART is kept. No hosted run: steps 1 to 4 are not clean on either form (see 6). Nothing is running.

== ROUND 12: SEAMSTART + INNER (your build)
1. Cone top: ALL 30 LEGS EMBED.
2. The three ball soundness guards: all PASS (141 s, 285 s, 81 s).
3. a_revolved_ball_holds_only_after_it_splits: FAILS on the pin alone. The two lunes HOLD with receipt splits 0 (3 candidates, certified 1, by kind 2).
   - The pin asserts BOTH. assert_holds checks the verdict, and assert!(receipt.splits > 0) checks the work done.
   - Its doc makes the split count a canary for a soundness fault: "Red if the lunes hold without a split: one was then read as holding nothing in its own window, on an extent off its sheet."
   - Here the lunes' windows are exact half turns that meet only at their shared meridians, so the pair certifies with no split. I see no reading of the lunes off their sheet: the verdict holds and the two windows are the true half turns. But the pin cannot tell this case from the fault it guards against, so it needs re-stating rather than reading green.
4. Residues:
   - the rod ∪ mirrored: PASS (the whole test passes, every pose);
   - the pole-cornered window: PASS;
   - a_nodes_corners_hold: FAILS. On the grid, ∪, as built, Interval refuses (Departure 1v1/5v3 e5v1) where f64 holds. It passes on the pushed state.
5. A's end against B's (every window read on the cone top):
   - 28 of 30 reads EQUAL: 4v5 ×16 and 6v3 ×8 at 9.42477796076938, and 4v5 ×4 starting at −π, ending at π.
   - 2 DIFFER: face 6v3, start π. There the seam's other use is stored a sheet away (k = 2), so A's copy is [9.42477796076938, 9.424777960769381]. It HOLDS B's 9.42477796076938 but is not equal to it.
   - The wedge–collar and the others were not printed per leg.
6. Hosted: not run, because 4 is not clean (a_nodes_corners_hold) and the revolved-ball pin fails.

== THE SAME, ON B'S OWN FORM (CR_INNER only, start at 0, no seam start)
- Cone top: 4 legs refuse, all mirrored, reproducing B's count:
  - 45° box ∪ cone: 6v3/7v1 e20v1;
  - 80° cone ∪ box: 4v5/6v1 e10v1;
  - 80° box ∪ cone: 3v1/6v3 e17v3;
  - 80° cone ∖ box: 2v3/4v5 at vertex 7v1.
- Ball guards: all 3 PASS. Revolved ball: the same pin failure (splits 0).
- Residues: the rod PASS, the pole PASS, a_nodes_corners_hold PASS (425 s).
- So the nodes failure comes from the SEAM START. With CR_SEAMSTART alone (outward end), nodes fails on a different leg: on the grid, ∪, mirrored, f64 refuses (Departure at an edge) where Interval holds.

== THE WEDGE–COLLAR (09:56Z item 2, on every form)
- Pushed state, seamstart+inner and inner only: f64 embeds in all 5 poses. At Interval, as built, turned and 100 off refuse (Departure 1v11/7v7 e20v1); mirrored and ×1.1 embed.
- SEAMSTART alone (outward end): Interval embeds in all 5; f64 refuses as built, turned, 100 off and ×1.1 (Departure 1v11/3v3 e21v1).

== WEDGE–COLLAR PRINT, AT INTERVAL (09:56Z item 3), as built, pushed state
The refused pair is 1v11 × 7v7 at the depth floor.
- Cylinder 1v11: cell u = (7.853978637918262, 7.853981633974489), v = (0, 1.9e-6), at corner vertex 5v3.
- Its high side lies on edge 4: held U, stored [1.5707963267948926, 1.5707963267949008], a WIDE line of ~37 ulps. Its k = 1 copy is [7.853981633974478, 7.853981633974489].
- The cell's XHi side is the copy's HIGH bound (gap 0). The other ~1.07e-14 of the line lies INSIDE the cell. Edge 0, held V at 0, is the YLo side. Presented as Of, with a zero Point(XHi, YLo, 5v3). Plane 7v7 presents as a Pair.
- line_on_side, encl: it reads the line ON the side wherever the side lies anywhere in the enclosure, so it reads the line's FAR (outer) end.
  - CORNER_TRACE: on_side old false, new true, line − at = [−1.07e-14, 0] at XHi, ×117. Also [0, 1.07e-14] at XLo ×35, and [0, 2.7e-15] ×36.
  - Main reads "on the side" only where the line's NEAR end is at the side or outside it (within few_ulps), so main CUTS this cell at the line.
- The cell-past-a-line reading, encl: ((line.lo − far)·out).max((line.hi − far)·out) ≥ 0. Any value of the line at or past the far side counts, so it too takes the FAR end. Main takes the near end (min ≥ −few_ulps).
  - On this test the past reading never flips. The flips are on_side (268) and reach (132): reach old false, new true, edge 0's turned core against want (7.07…, 7.853981633974489).
- MY OWN TYPES TAKE THE SAME ENDS FOR A STORED LINE. line_on_side is One::at, which is lo ≤ x ≤ hi. The past reading is Enclosed::at_or_past, which takes the max for One and the min (every value) only for a posed line, read as Many.
  - The wedge's as-built leg is not posed, so my types read this cell as the prototype does.
  - My round 5 slow set also refused the wedge–collar, and that departure came in with the corner-readings commit c295f96c5.
  - So I do not think the fault is the prototype's form. It is the bullet's "holding reads as the same", applied to a stored line about 37 ulps wide at Interval: the side is read as the line, and the cell keeps the line's inner 1.07e-14 uncut. Whether that concession is meant at that width is the designers' question.

== STILL OWED, NOW ANSWERED
- (09:56Z item 1) Cone top 4v5/10v1 e7v1, as built, f64, on the pushed state: the seam is not at −1.96e-17 in this leg.
  - As built, the cone's seam edge (used twice) is stored at π and 3π, and the ruling at exactly 2π = …586 (k = 0).
  - Only ONE end refuses: the far end, the 1-ulp strip (…586, …587) between the ruling and the window's outward end turns(1).hi(), with the exact reach deciding (step 1).
  - At the start (0) there is no line certainly past a window side.
  - The −1.96e-17 line appears in the mirrored poses (CRSEAM lines: −1.9626155733547193e-17, and 5.6e-17 in another pose). On the pushed state 45° cone ∪ box mirrored EMBEDS.
  - So B's "a reader at each end" is not what I see as built. I see one end, the far end.
- (09:54Z a) Holding the far end as a count plus the stored value: I built an outward float only for the seam start (turn_from .hi()), and that is step 2's result: the copy reads On on the XHi side, but the strip remains. CR_INNER's .lo() end equals the count-plus-stored value in 28 of 30 reads and lies inside it in the other 2 (item 5 above).
- (09:54Z b) The three residues on the seam-start window (outward end): the rod ∪ mirrored PASS; the pole-cornered window PASS; a_nodes_corners_hold FAIL (on the grid ∪ mirrored, f64 Departure at an edge, Interval holds). With the inner end added, nodes still fails, on as built at Interval (above).
- (09:56Z item 4) I built no readers-only comparison from my own types, so there are no extent_of or window_of figures to check.

Logs: ~/.local/share/cad-work/corner-readings/p12_*.log.
