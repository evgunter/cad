chord-lens-cut: yes, dc7151ffdb is the frozen fix-pass head, and nothing has been pushed after it. The full per-item fix-pass report went to you just before this message; our messages crossed. It has each item, the cost table, the long mesh run (538 run, 536 pass, the 2 reds the d9 pair) and the sweep release run (all 28 reds fail identically at base).

On your note about 2·sag in the circle region: it stays, by argument, not by a row.
- A found point P is within sag + rounding of its foot F (condition 3), and F lies on the arc.
- Every point of the arc is within sag of the chord.
- So P is within 2·sag (+ rounding) of the chord's box. That triangle inequality is the whole argument, and it is in lens_region's doc.
- A tighter, one-sag bound would need P within sag of the chord itself. Conditions (1) and (2) do not give that on a curved face: P need not lie in the rim's plane, and the frustum's small-rim point is off it.
- So one sag would be unsound in principle even though no body reaches the gap. I kept the bound the argument needs; no row reds it.

The other three notes (the geom foot doors, the counter gone in favour of Pass, the cost paragraph and table) are done at dc7151ffdb as the report says. The scratch worktrees stay until you say.
