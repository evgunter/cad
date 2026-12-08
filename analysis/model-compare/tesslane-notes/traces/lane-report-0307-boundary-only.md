7h, boundary-only folds: report. Read from 7h's logs, no new run. Branch tesslane/pieces-a-turn-traces @ 05088c1fc (lint ok).

OUTCOME FIRST: refusing a boundary-only fold at once (the answer as written) would turn 15 map cells and 2 mesh ci tests from meshes to refuses. On main and under B′, the centre cure mends all of them.

Pole-circle map (1e-7 only; no 1e-3 cell has one):
- Every 1e-7 cell's sphere face (5v1, or 3v3 for b ∪ a) has 2–3 boundary-only folds on main (2–9 under B′).
- Shape: one corner on the pole vertex, chart (2π, π/2), and two points of the circle 1e-7 from the pole. Example: (6.27849, 1.5707350), (6.27750, 1.5707043), (2π, π/2). This is the "chord joined to the pole vertex" case.
- MESH ONLY BECAUSE THE CENTRE CURE MENDS THEM (15 cells): 1e-7 × {a ∪ b, b ∪ a, a ∖ b} × δ {0.2, 0.1, 7e-2 (2 rounds), 1e-3 (3 rounds), 2e-4 (6 rounds; 7 under B′)}.
- The other 9 at 1e-7 refuse on main and under B′ alike.

mesh ci set: two tests mesh only because the centre cure mends boundary-only folds.
- route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes: sphere face 4v1, 17 boundary-only folds per meshing (4 meshings), mended in 2 rounds. Points on a small circle near the pole, v ≈ −1.53.
- reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice: cone face 6v3, 1 boundary-only fold beside the apex (slant ≈ 1e-3, u 0 / 1.048 / π/2), cleared within the face's 5 rounds (2 meshings).
- No other ci face has one.

Caveats:
- "Boundary-only" here means all three corners are trim-polygon points (Slot::Boundary), with no lattice node and no cure/correction point. I did not separately classify which of them is a chord.
- The per-fold round in which each was mended is not logged. The counts are per face, and the rounds are the face's total fold rounds.
