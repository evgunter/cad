---
id: main-red-two-ring-rows-ask-volumes-to-1e-9-at-1e-6
kind: issue
title: Main red at eps 1e-6: two rows of a ring cut flat ask volumes to agree to 1e-9
status: open
opened: 2026-12-25
priority: P3
cost: E
---

`editor-core::all`, module `a_ring_through_a_wall_unites_and_names`, at
`CAD_TOLERANCE_EPS=1e-6`. Both pass at 1e-9:

- `a_ring_cut_flat_off_its_seam_is_one_face_and_a_cap`: 0.34136226501286554
  against 0.341362264656929;
- `a_ring_cut_flat_across_its_seam_is_cut_again`: 0.19037629282945742 against
  0.19037629399761605.

`close` asks two volumes to agree to 1e-9 of their size, wherever the ring's seam
stands. The boundary is known to ε, so at 1e-6 that is more than the cut promises.
Main at `8ff984f7c` gives the second row's two volumes, measured through Python;
for the first row it gives the same volumes as the branch that found this, on
other seams.

The cure is in the rows: the bound follows ε.
