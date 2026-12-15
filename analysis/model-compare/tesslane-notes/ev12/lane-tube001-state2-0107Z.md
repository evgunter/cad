Tube 0.01 under State 2 (1/16, K 1024, corrected clause), δ 1e9, gaps 1e-3 to 0.2 rad, both sides. Measured.
- End inside, up to 4.9e-2 rad (0.062 step): the division point is dropped. Meshes, 108 triangles, no round. So State 2 cures the 3e-2 and 4.9e-2 cells that cost State 3 23 and 14 fold rounds.
- 6e-2 rad (0.076 step, just PAST 1/16): laid. ONE fold round on 8v1, then it meshes (144 triangles). It is the same cell and the same fold as under State 3 (first-attempt dot ≈ −3.8e12 × the bound).
- 8e-2 rad (0.10 step) to 0.2 rad (0.25 step): laid. Meshes, no round, nothing under 1e3 (140 triangles).
- End past the division point: everything meshes with no round.
- main: everything meshes with no round (108 triangles).

So at tube 0.01, 1/16 moves the window rather than curing it: the fold persists just past the threshold (0.076 step, 1 round), and it ends somewhere before 0.10 step. Under State 3 the same body takes rounds from about 0.038 step to 0.076. Item 1 (tube 0.001, dense around 1/16, main / State 2 / State 3) will show whether State 2 refuses there or only takes rounds.
