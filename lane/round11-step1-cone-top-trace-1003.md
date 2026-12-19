corner-readings, round 11, step 1: the cone-top trace on oneround/corner-prototype @ 86914329a. Run with CORNER_MODE=encl SLACK2=1, f64, default ε, in a probe worktree; nothing is pushed.

The test on this state: 28 of 30 legs refuse. Only 45° cone ∪ box mirrored and 45° cone ∖ box mirrored embed.
- 45° cone ∪ box (4 poses): Departure 4v5/10v1 e7v1.
- 45° box ∪ cone (5): 6v3/7v1 e20v1.
- 45° cone ∖ box (4): 4v5/6v1 e10v1.
- 80° cone ∪ box (5): 4v5/6v1 e10v1.
- 80° box ∪ cone (5): 3v1/6v3 e17v3.
- 80° cone ∖ box (5): 4v5/6v1 e10v1, but turned and mirrored are 2v3/4v5 at vertex 7v1.

Traced leg: 45° cone ∪ box, as built, 4v5 × 10v1. The pair hits the depth floor (40); the cell pair was recorded at pair depth 3.
- THE REFUSED CELL: cone 4v5, u = (6.283185307179586, 6.283185307179587), ONE ULP WIDE; v = (−1.4142135623730967, 3.14e-16).
  - Its partner: plane 10v1, u = (−0.225, 0.225), v = (−1.15, −0.15), presented Affine.
- What made the strip: the cone's u window is full_turn() = (0, turns(1).hi()) = (0, 6.283185307179587). Mode encl starts it at 0.0. The cell's low side is the ruling line edge 2 at its stored value 2π = …586. Its high side is the window's far end …587. So the strip lies between the stored line and the outward-rounded end of the turn.
- LINES AND SEAM COPIES on its sides, all at turn count k = 0:
  - edge 2, held U, stored [6.283185307179586, …586]: the box's ruling, from the apex (v 0) to v −0.636. It sits ON the cell's low side, gap 0. Gap to the high side: 8.9e-16 (1 ulp).
  - edge 4, held V, stored −0.6363961030678926: it moves on u from …586 down to π, so it ENDS exactly at the cell's low u side. Its v lies inside the cell.
  - edge 1, held V, stored −1.414213562373095: the base circle (full turn, moving π → 3π). It is the cell's low v side, 1.8e-15 away.
  - No other copy of any line meets the cell.
- THE APEX: vertex 7v1, at v = 0, is IN the cell, since v runs to 3.14e-16. The presentation is Ok(Of), chart rectangle x = (…586, …587), y = (−1.414213562373095, 0), with a zero Side(YHi) along vertex 7v1.
- THE DECISIVE "APART": the REACH (the line_cores / meets_core reader), on edge 4.
  - CORNER_TRACE: reach old = true, new = false; want = (6.283185307179586, 6.283185307179587); cores = [(3.141592653589793, 6.283185307179586)]; ranges the same.
  - Read on its exact range, edge 4 ends exactly at the strip's low side and does not reach the strip, so it never clips the cell at v = −0.636.
  - The presentation therefore keeps y up to the apex. That includes the notch above edge 4, where the face is not but plane 10v1 is, so the pair never parts.
  - Main's reach reads with `inward`: the strip is narrower than the touch, so it is "reached by every range". Edge 4 then clips the cell, and the pair certifies.
- The other trace sites on this test (old ≠ new counts): on_side 194, past 113, width 72, reach 21. Every reach flip near 2π is the line above.

Next: step 2. The window starts at a seam line's stored lower bound and runs one turn outward (turn_from). Built behind an env gate; running now.
