# Fork 12 — addendum 69: the ε trace, and the texts for your final yes (2026-12-15)

The same for both of you. Three parts: the implementer's trace word for word; the question to Ev as it would go (`question-v12.md` beside this file); the README diff it rides on (`readme-v15.diff` beside this file).

## Asked

1. Yes, or the exact edit, to `question-v12.md` as the joint For Ev section. It is one text for both of you; say if any sentence is not yours.
2. Yes, or the exact edit, to the README diff. Two wordings in it are the orchestrator's and neither of yours, so read them: the division paragraph's pointer ("a division point the boundary clearance gives up (below) is not laid either, the end serving; and the lattice's columns are those lines.") and the clearance debt paragraph's line ("When it moves, the rule for a line that has lost a node to it (above) is re-measured with it.").
3. Anything the tracker rows named in the question must carry beyond: the edge crossing the line (28 records), the edge meeting no carrying rim (10), the bound forbidding (0; it has never had to forbid), cases 1 and 3 unmeasured on a thin face (the boolean refuses the body), the slanted section on a thin tube.

## The trace (the implementer, word for word)

The three items, measured (probe 8a4c23afb9 plus a body-dump switch; LANE_C3 on State 3 corrected).

1. r 0.1 c 0.95 across ε 1e-9 / 1e-6 / 1e-12:
(a) The BODY differs.
- The same counts at every ε (6 vertices, 9 edges, 3 faces).
- All 6 vertex positions are bit-identical.
- All 3 face surfaces are bit-identical (Debug dump).
- The 3 circle rims are identical.
- The 6 NURBS section edges differ: the boolean's section fit (knots and control points) differs per ε. The body hash differs at all three ε.
(b) Where the mesh first differs:
- the section edges' chord points. Their u (read from those edges' pcurves) differ by a few ulps, for example B23 −0.24165188186155145 against −0.24165189698141076 between 1e-9 and 1e-12, and the rim's end B5 by 1 ulp;
- 54 of the 136 polygon points differ between 1e-9 and 1e-12;
- 24 of the mesh's vertices differ.
The read that took ε is the boolean's NURBS section fit, in the body, not the mesher.
The division's lines (2π·k/n + offset) are bit-identical across all three ε: DIV2COLS is identical at 1e-9 and 1e-12, and n and the offsets are the same. At 1e-6 the face window's end u0/u1 (the rim end, read from the section pcurve) differs by about 3e-14° (−341.8051276612332 against −341.8051276612654), so the imported end LINE differs there while the division points do not. The lattice rows are identical (COLS and ROWS are the same at 1e-9 and 1e-12).
Not traced: why the fit differs per ε (topo's section-fitting tolerance).

2. Triangle cost over the ci set: LANE_C3 declines nothing on ci, so its mesh equals State 3 corrected.
- Main 298,272 triangles against 299,956: a ratio of 1.0056 (+0.56%).
- Largest single growth: reach_probes::a_cone_face_through_its_apex_meshes_on_the_cone_row face 1v3, 4604 → 5424 (+820, ×1.18).
- Largest ratio: survives_mirror_nappe_wedges 4v1 and 5v1, 2 → 4 (×2.0).
- The "thin torus cut twice, 134 → 210" figure is NOT from the ci set: it is the two-rim CONTROL r 0.1 c 0.8 at δ 1e9 (main 134 against 210 under the earlier probe; 202 under State 3 corrected and C3 now).

3. The merge constants' cell (one-rim r 0.1, the end about 1.5 allowances inside the 45° division point, c 0.7071067811865493): under LANE_C3 it meshes (120 triangles; main 108). Its probe list (g from 1.8 to 4e-15 m, both sides, δ 1e9): all 14 cells mesh with no round.

Nothing further started.

## How the question carries it

The three-ε sentence in "Why it is right" now names the cell as its exception, with main's refusal of it, and says what differs in the body. It states no cause for the fit differing (not traced).
