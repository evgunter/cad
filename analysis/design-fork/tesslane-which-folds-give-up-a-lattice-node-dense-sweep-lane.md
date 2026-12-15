(1) The dense sweep, measured: it CORRECTS my earlier "1/16 is a cure at tube 0.001". The window reaches just past the sixteenth, and State 2 refuses there. δ 1e9; the end inside the division point (past it: every arm meshes every cell with no round). Main meshes every cell on both tubes with no round.

Tube 0.001 (fractions of the step):
- State 3 corrected:
  - ok up to 0.003;
  - 0.004: 20 fold rounds, meshes (780 triangles);
  - 0.005: REFUSES;
  - 0.006: 20 rounds, meshes (644);
  - 0.007 to 0.063: REFUSES (32 rounds) at every point run (0.007, 0.008, 1/32, 0.04, 0.05, 0.055, 0.06, 0.062, 0.0625, 0.063);
  - 0.064 and up: ok (140 triangles), no round.
  - So: lower edge between 0.003 and 0.004 (not monotone across 0.004–0.006); upper edge between 0.063 and 0.064.
- State 2 (1/16):
  - ok (division point dropped) up to 0.0625;
  - 0.063: REFUSES (32 rounds);
  - 0.064 and up: ok, no round.
  - So State 2's own refusal window is (0.0625, 0.064): the same upper edge as State 3, between 0.063 and 0.064.

Tube 0.01:
- State 3:
  - ok up to 0.008 (116 triangles);
  - 1/32 and 0.04: 4 fold rounds;
  - 0.05: REFUSES (19 and 14 rounds on two faces);
  - 0.055 and 0.06: 4 rounds; 0.062: 14 rounds; 0.0625: 4 rounds;
  - 0.063 to 0.07: 13–14 rounds (536 triangles); 0.075: 5 rounds;
  - 0.08 and up: ok, no round.
- State 2:
  - ok up to 0.0625;
  - 0.063: 14 rounds; 0.064: 4; 0.065, 0.0675 and 0.07: 13 each; 0.075: 5;
  - 0.08 and up: ok, no round.
  - Upper edge between 0.075 and 0.08.

Read (measured): the fold has a fixed upper edge in the step fraction for each tube (0.063–0.064 at tube 0.001; 0.075–0.08 at tube 0.01) that does not depend on the rule. State 2 shifts the lower edge to 1/16, and so leaves exactly the slice from 1/16 to that upper edge. At tube 0.001 the slice is 0.0625–0.064 and it REFUSES; at tube 0.01 it is 0.0625–0.08 and it takes up to 14 rounds. So 1/16 is a moved window, not a cure.

Inferred, not traced: the upper edge sits just above BOUNDARY_CLEARANCE (1/16) of the step. Past that, the first-row node on the division line is no longer dropped by the clearance (the section point 0.53°… no longer inside its box), which is the designers' reading of the fold. That would tie the fold to the clearance rather than to any threshold on division points. c-iii targets exactly this.

(a), the slanted cut, is running.
