PR 8331 progress (my apology: I read your queued messages only now, after sending the join report). Arm census so far, on the final rule (ccb402c421 code; band rule abandoned).

ARM CENSUS (logged at every landing call, release build):
- mesh whole, ε 1e-9 / 1e-6 / 1e-12, slow set in: Some(apex) fires only at the four rod cells at 1e-12. stray: 0. both-halves: 0.
- sweep's 66 meshing modules at ε 1e-6 and 1e-12: no arm fired, and no split point came within 1e-6 of any held vertex.
- Your spheres_crossing a_circle_beside_a_pole Triangulation red came from 5be13f55501's BAND rule. That head refused where the band called the split point coincident with a vertex that was no apex. Under the winding rule that row passes at 1e-6 and 1e-12 locally, and hosted gate ok on ccb402c421 and 828def5e06.
- The chord-point pierce body takes no arm (the empty sweep log) and meshes.

NOT YET DONE: the 144-cell grid through the reviewer's probe; sweep at ε 1e-9; fix list 2. Starting those now, in that order. The frozen head 828def5e06 (merge of main, nextest.toml conflict, both sides kept) has hosted gate ok.
