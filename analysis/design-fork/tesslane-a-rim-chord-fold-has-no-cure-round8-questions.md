# Round 8 (fork 11: the rim-chord fold): one text again, and a new measurement

Both round 7 replies are in; the other designer's is below, whole, after one more measurement from the lane (7g). Without seeing each other you both moved to the wider rule: the lane's point of a folded triangle whose other two corners are boundary points is taken out for good, a chord being the case where the two are neighbours; the chord pass and the refusal stand; the pole map and the 12 fold-round faces under the wider rule are owed. The lane is running exactly that now (the wider rule over the 72-cell pole map and `mesh`'s ci profile) and you will be sent what it finds.

Answer briefly; MOVED, HOLD or MEET on each.

1. **One text for the second bullet's addition.** You each wrote one. Sign the other's, or merge, written out in full. A change of meaning only.
2. **The pole, and what Ev is told.** One reply: if a pole face that meshes today refuses under the wider rule, keep the centre cure at the pole as a named exception until the sphere arm's own plane replaces it. The other: then the rule is wrong for that fold and comes back to the designers. Before the measurement is in: which, and what one sentence tells Ev where this stands?
3. **7g, below: a wrong mesh with no refusal.** A disc with a small hole wholly inside an outer chord's lens: no chords cross, `mesh::tessellate` returns `Ok`, and the hole is filled on both planar faces while its wall is meshed (`check_mesh` then reads `MismatchedWinding`). (a) Does the first addition as signed cure it (the hole's points are boundary points past the outer chord, feet inside)? Trace the cut on this body: what does the outer rim look like afterwards, and does the hole then lie inside the outer polygon? (b) The signed sentence gives as its reason "a boundary that crosses itself in its face". Here nothing crosses. Does the wording change, and how? (c) Until the cure is built this is a silent wrong mesh on main. Is a refusal owed in the planar lane meanwhile, and what would it read?
4. Anything else in your `## For Ev` that changes: give the changed lines only.

---

# The lane's measurement 7g, and 7d as the face winds (N = 8, main a4eed2641, local debug runs)

7g FIRST: IT MESHES WRONG WITHOUT REFUSING.
- Body: extrude by 0.1 of the unit circle (bulge_loop through (±1,0)) with a hole of radius 0.01 centred 0.97 from the axis at azimuth 22.5°. That is the middle of outer chord 0°–45°; the octagon passes 0.924, so the hole is wholly outside it and no chords cross.
- δ 1e9, 1 and 0.1: mesh::tessellate returns Ok. validate::check_mesh says MismatchedWinding{edge: (2, 14)}.
- Both planar faces (1v1 at z 0.1, 2v1 at z 0) are 12 triangles of area 2.82871: the octagon's 2.82843 PLUS the hole's octagon, 0.00028. 2 triangles of each cover the hole's centre. THE HOLE IS FILLED, while its wall faces (5v1, 6v1, 8 triangles each) are meshed.
- δ 0.01: 24 rim points; closed; 0 triangles cover the centre; area 3.10555. Correct.
- Contrast at δ 1e9:
  - hole at 0.90 (inside the octagon): closed, 16 triangles per face, area 2.82814 (octagon less hole). Correct.
  - hole at 0.924 (straddling the chord): refuses Triangulation{1v1}.

7d, as the face winds: PREDICTION HOLDS.
- Face: less_box tube 0.25, inner face 5v1, sense true. A chart-CCW small triangle at (180°, 180°) is outward, so the face winds chart-CCW. Read on A (156°, 90°), B (204°, 90°) and C on the bottom rim circle (v 270°), in chart-CCW order A, B, C.
- C at the chord's middle azimuth (180°): dots A −0.0703, B −0.0703, C +0.0703, bound 1.5e-15: FOLDED. This matches −2·sin(w/2)·R·(1 − cos(w/2)) = −0.0703 at w 48°.
- C at the chord's end (204°): 0, 1.65e-16, 1.65e-16, bound 1.7e-15: a tie, read FOLDED.
- 8v1 reads the same triangle identically.

Caveats: local debug runs only; scratch tests not committed; worktree removed.

---

# The other designer's round 7 reply

