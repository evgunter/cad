(corner-readings) Print: cut rod ∪, form B, round 5. The ruling IS at the cell's side, so I'm going ahead with the extension. Details:

Turned, the refused pair at the depth floor, depth 14, read Split{Departure, Edge 7v3, refine Second}:
- 8v3 (stub cylinder), cell u=(0, 0.12359877559829859) v=(99.25, 99.5). Rulings: edge 2 at u=0 on the low side and edge 4 at u=0.1236 on the high side, gap 0 on both, both read At. The cell is exactly the face's u span. present → Err(Local(None)), so beside_line is never reached: present_chart fails first, on Local.
- 7v3 (rod cylinder), cell u=(0, π/4) v=(−2.2759572004815725e-15, 0). This is a sliver below the line v=0 (edges 2 and 4 hold V at 0, At on its high side). The sliver exists because round 5's window starts at the joint enclosure's low bound −2.28e-15, and the cut is on v=0. present → Ok(Of), corner true, zero Curve(YLo, the ellipse harmonic). It is not read as the face's outside.

As built, the matching pairs:
- 8v3's same cell, u=(0, 0.1236), with the same rulings at gap 0, is also Err(Local(None)).
- 7v3's window starts at −1.28e-15. No sliver cell ever shows up in a split pair, and the walk ends by depth 11, so those pairs resolve.
- Turned keeps splitting the sliver against 8v3's ruling-bounded cell until the floor.

So two things meet:
(a) the 8v3 presentation refuses a cell whose two u sides are rulings: Local, gap 0;
(b) a sliver of 7v3 lies outside the face (past v=0), and it is presented rather than read as outside.

The extension addresses (a). Whether (b) also needs the sliver read as outside is a question for you or the designers. I'll measure the extension and see.
Seam B−A mirrored at 2e-13, round 5 alone: it refuses at the same edge (Departure 3v1/5v5, edge 18v1). It doesn't end on the budget.
