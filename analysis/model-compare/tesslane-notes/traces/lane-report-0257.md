7g and the sharpened 7d: report. Branch tesslane/pieces-a-turn-traces @ 4e831e429 (main merged in, tracker text only, lint ok). Measured on main a4eed2641, N = 8. 7e/7f were reported earlier (22be80c87).

7g FIRST: IT MESHES WRONG WITHOUT REFUSING.
- Body: extrude by 0.1 of the unit circle (bulge_loop through (±1,0)) with a hole of radius 0.01 centred 0.97 from the axis at azimuth 22.5°. That is the middle of outer chord 0°–45°; the octagon passes 0.924, so the hole is wholly outside it and no chords cross.
- δ 1e9, 1 and 0.1: mesh::tessellate returns Ok. validate::check_mesh says MismatchedWinding{edge: (2, 14)}.
- Both planar faces (1v1 at z 0.1, 2v1 at z 0) are 12 triangles of area 2.82871: the octagon's 2.82843 PLUS the hole's octagon, 0.00028. 2 triangles of each cover the hole's centre. THE HOLE IS FILLED, while its wall faces (5v1, 6v1, 8 triangles each) are meshed.
- δ 0.01: 24 rim points; closed; 0 triangles cover the centre; area 3.10555. Correct.
- Contrast at δ 1e9:
  - hole at 0.90 (inside the octagon): closed, 16 triangles per face, area 2.82814 (octagon less hole). Correct.
  - hole at 0.924 (straddling the chord): refuses Triangulation{1v1}.
- I did NOT file it, per your note. Possibly related, but not the same row: work/tesslane/a-thin-arc-bounded-face-refuses-as-corrupt-geometry-at-a-coarse-delta.md is the crossing-chords Triangulation class. That fits 7a's flat ring and the 0.924 hole, not this silent fill.

7d, as the face winds: PREDICTION HOLDS.
- Face: less_box tube 0.25, inner face 5v1, sense true. A chart-CCW small triangle at (180°, 180°) is outward, so the face winds chart-CCW. Read on A (156°, 90°), B (204°, 90°) and C on the bottom rim circle (v 270°), in chart-CCW order A, B, C.
- C at the chord's middle azimuth (180°): dots A −0.0703, B −0.0703, C +0.0703, bound 1.5e-15: FOLDED. This matches −2·sin(w/2)·R·(1 − cos(w/2)) = −0.0703 at w 48°.
- C at the chord's end (204°): 0, 1.65e-16, 1.65e-16, bound 1.7e-15: a tie, read FOLDED.
- 8v1 reads the same triangle identically.

Caveats: local debug runs only; scratch tests not committed; worktree removed.
