Item 2, all three tubes, State 3 corrected against main. δ 1e9; end INSIDE the division point (past it: everything meshes with no round in every state). Gap in rad, then as a fraction of the step. Measured.
| gap (rad) | fraction | tube 0.01 | tube 0.003 | tube 0.001 |
|---|---|---|---|---|
| 1e-3 | 0.0013 | ok | ok | ok |
| 2e-3 | 0.0025 | ok | ok | ok |
| 5e-3 | 0.0064 | ok | ok | REFUSES (32 rounds) |
| 1e-2 | 0.0127 | ok | 7 rounds, 180 tris | REFUSES |
| 2e-2 | 0.025 | ok | 22 rounds, 3252 tris | REFUSES |
| 3e-2 | 0.038 | 23 rounds, 580 tris | REFUSES | REFUSES |
| 4.9e-2 | 0.0624 | 14 rounds, 536 tris | REFUSES | REFUSES |
| 6e-2 | 0.076 | 1 round, 144 tris | ok, 140 | ok, 140 |
- "ok" means it meshes with no round and nothing under 1e3 × the bound. Refusals are FoldedTriangle on 8v1 after 32 rounds.
- main meshes every cell on all three tubes (108 triangles, no round).
- State 2 (1/16), so far only tube 0.01 is run: the division point is dropped up to 0.0624 step (all ok), and 0.076 takes the same 1 round; 0.10–0.25 step is ok.

Read (measured): the window's lower edge falls as the tube thins (about 0.038 step at 0.01, 0.0127 at 0.003, 0.0064 at 0.001). Its upper edge sits near 0.06–0.08 step at every tube (0.076 still folds at tube 0.01; 0.076 is clean at 0.003 and 0.001). On these three tubes, 1/16 covers all of the window except a sliver just above it at tube 0.01, which costs 1 round and does not refuse.
Inferred, not run: the upper edge looks tied to the step and the clearance rather than to the tube. A thinner tube (0.0003) and the dense points around 1/16 at tube 0.001 under State 2 (item 1, running) will test that.
