corner-readings, round 11, step 2: the candidate window start, on the prototype with CORNER_MODE=encl SLACK2=1. It is built behind CR_SEAMSTART in a probe worktree.

What it does: in window_of, a periodic axis whose window spans a turn starts at a seam line's stored lower bound, and the window is turn_from(lo) = (lo, wrap_by(lo, 1).hi()). The far end is rounded outward and is never snapped to another stored value. For the seam I take an edge the face uses twice on that axis, and otherwise the first line held on it. On the cone top it always found the true seam: 4v5 and 6v3 each use one edge twice, stored at π, or at −π in some poses.
- Windows: 4v5 and 6v3 go from (0, 6.283185307179587) to (3.141592653589793, 9.424777960769381) in 24 reads. In the poses whose seam is stored at −π, they go to (−3.141592653589793, 3.141592653589794).

CONE TOP: STILL REFUSES, 26 of 30.
- Now embedding: 45° box ∪ cone mirrored, 45° cone ∖ box mirrored, 80° cone ∪ box mirrored, 80° cone ∖ box mirrored. 45° cone ∪ box mirrored now refuses.
- 45° cone ∪ box (5 poses): Departure 4v5/9v1 e9v1. 45° box ∪ cone (4): 6v3/9v1 e22v1.
- 45° cone ∖ box (5), 80° cone ∪ box (4) and 80° cone ∖ box (3): 4v5/6v1 e10v1, as before, plus 80° cone ∖ box turned at 2v3/4v5 vertex 7v1.
- 80° box ∪ cone (4): 3v1/6v3 e17v3.

Trace: 45° cone ∪ box, as built, 4v5 × 9v1, at the depth floor 40. Partner: plane 9v1, u (−0.225, 0.225), v (−0.15, 1.0), Affine.
- REFUSED CELL: cone u = (9.42477796076938, 9.424777960769381), ONE ULP at the window's FAR end; v = (−1.4142135623730967, 3.14e-16). The apex 7v1 is IN it. Presented Of: x is the strip, y = (−1.414213562373095, 0), zero Side(YHi) along 7v1.
- On its sides:
  - edge 0, the seam: use 1 stored 9.42477796076938 at k=0, ON the low side, gap 0; use 0 stored π, whose k=1 copy is [9.42477796076938, 9.424777960769381], spanning the whole strip (gap 0 on both sides);
  - edge 3, the ruling, held U, stored 9.42477796076938 at k=0: on the low side;
  - edge 4, held V at −0.6363961030678926, running u from 2π to π: its k=1 copy begins at 3π, inside the strip's ulp;
  - edge 1, the base circle at v = −1.414.
- WHICH READER MEETS THE SEAM AT EACH END:
  - NEAR END (u = π, the window's start = the stored seam): on_side reads the seam ON the cell's XLo side (new true, old false; 96 reads at 3.141592653589793). No refusal at this end.
  - FAR END (…381 = the outward end of the turn): on_side reads the seam's k=1 copy, [−1.78e-15, 0] off the side, ON the XHi side, so At (15 reads). The decisive "apart" is again the REACH: edge 4's k=1 core starts at its low end's far bound, 3π.hi() = …381. That is the strip's own high end, so it reaches nothing in (…38, …381), and the notch above v = −0.636 is never clipped (CORNER_TRACE: reach old true, new false; width old true, new false, w 1.78e-15).
  - The "past" flips sit on the near-end copies: line−far [−1.33e-15, −4.4e-16] at far = 3.141592653589794, with main reading past.
- So the candidate moves the 1-ulp strip from the turn's end at 2π to the turn's end at 3π. The seam meets the strip on both sides (At). The refusal is the exact reach of a line whose copy begins inside the outward ulp.

THE THREE BALL SOUNDNESS GUARDS, under the candidate: all PASS.
- a_ball_at_the_base_cuts_rim_corner_is_never_read_embedded: 123 s.
- a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere_reads_violated: 251 s.
- a_base_tipped_through_a_cut_cones_wall_never_reads_embedded: 73 s.
- They pass on the state as pushed too.

Step 3: the cone top refuses, so I read "if 2 holds" as not met and run the hosted set on the pushed state only. Dispatched on probe commit 653642c43, which has CORNER_MODE=encl and SLACK2 on by default, plus ecc143f8b for shard 0 and the eight bodies, which also prints every reflex-corner leg so all the pins are read: the slow set, 6 shards at default ε, and the eight bodies at default/1e-6/1e-12. The workflow offers no 2e-13, so I run the eight at 2e-13 locally. Tell me if you want 2 hosted anyway.
