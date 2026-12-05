PR 7573 report. Head 56f3ec37d0, pushed: the pair trigger on the merge of main 080fefddfe. The PR-body sections follow as text in the next message.

BACKGROUND RUN: alive. It is on the leg `mesh` whole with the slow set at ε 1e-12, 579/585 done.
- That leg has three reds, all (a), main's own. Each is red on origin/main 080fefddfe alone at 1e-12 too:
  - `d9_mesh_goldens`' two rows: a fillet refuses `DescriptionUncertified` before anything meshes.
  - `perf1_torus_sizing::torus_sizing_sweep_is_sound_tight_and_on_the_ideal`: "pinned to stop on limb 2's kernel limit at ε = 1e-12, and it passed".
- Already passed on this code: fmt, benches fmt, work lint, gates, workspace clippy, doc gate, budget clippy and tests, pyo3 clippy, `mesh` slow at 1e-9 and 1e-6 (585/585 each).
- Left: editor-core pick, viewer's two slow rows, pncad-py, the three tools roots, tour and wild, and `sweep`'s meshing modules uncapped. One more line when they end.

THE PAIR TRIGGER'S COST, and the two facts of the (c) ruling:
- Against the merged tree with the trigger off:
  - `mesh` +0.01%, 0 flips, 13 rows.
  - `sweep` **+4.94%** (414,888 of 8,399,380), 0 flips, 6 rows; without `spheres_crossing_off_every_edge`, +0.026%.
- Fact 1, volume off → on, as a share of the body's true volume:

  | row | triangles | volume, off → on | trigger |
  |---|---|---|---|
  | `a_circle_beside_a_pole…` | +243,884 | 0.802 → 0.807 (the 1e-5 circle), 0.804 → 0.807 (the 1e-3 ball) | for nothing |
  | `a_trimmed_face_cut_beside_its_pole…` | +169,500 | 0.803 → 0.807 | for nothing |
  | `bisector_nodes::slanted_bores…` | +1,224 | 25.10446 → 25.10440, 18.22871 → 18.22863 (no closed form read by the row) | for nothing |
  | `snowman::a_cut_ends…` | +228 | flat (−7e-20) → positive (2.1e-6) | cures |
  | `snowman::a_cap_thinner…` | +20 | flat/negative → 0.66–0.69 | cures |
  | `a_ball_near_tangency…` | +32 | 0.406 → 0.51–0.69 | cures |

  - **Said plainly: on the three lens rows and the slanted bores, the trigger adds triangles where the trigger-off mesh was already sound.** That is 414,608 of the 414,888 triangles, for nothing.
- Fact 2, the lens density:
  - The shared circle carries 16,001 chord points at δ 5e-3 (31,430 for the 1e-5 circle; 1,601 on the trimmed row), where the arm's π/4 cap asks 8.
  - They are sized by the trimmed sphere arm's chord schedule, uniform in the carrier's parameter, chorded everywhere as finely as its approach to the pole needs. The circle passes about 5e-7 from the small ball's poles.
  - origin/main alone lays the same 16,001 and 31,430. Main's own lens faces are 47,994 and 94,281 triangles, more than this head's with the trigger on: against main, these rows LOSE 104,178 and 66,956 triangles.
  - Already held by `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md` (P1, the 1/d schedule). I added dated evidence there with the three rows, both counts and the trigger's price, rather than filing a new row.

MUTANTS (`mesh`, pair trigger):
- Two corners swapped: 14 rows red, every row through `split` among them.
- Pieces read on another face's row: 0 red, until `every_lane_reads_the_pieces_of_its_split` took the bored ball at δ 0.02 (12120eacda). It reds there with `CertificateExceeded` (bound 0.046 against 0.02).
  - Why it was silent: the cylinder and sphere certificates are one-sided (r − distance), so a wrong row reads past δ only where its radius is the larger.

MOVED LISTS against origin/main 080fefddfe (renamed rows paired by their old names):
- `mesh`: 13,874 calls, 13,677 identical, 27 flips. Every flip is main refusing where this head meshes (OverusedSide on the bored ball, EmptyLoop on the lone ring, FoldedTriangle on the ringed tube); none goes the other way.

  | row | triangles |
  |---|---|
  | cone sliver | +436 |
  | rod sliver | +560 (the review's figure; the PR's +3,676 was wrong) |
  | crossing rods | −632 over the calls inside the 5-min cap (review −1,288) |
  | ball under its pole | +8 |
  | ringless cone near its apex | +36 (added to the named set) |
  | needle funnel | +664 |
  | quarter-turn | −24 |
  | walked bores | −436 and −88 |
  | split-side frustum | −172 |
  | k_stream | −8 |
  | lens | −8 |
  | collapsed lofts | −380 over four rows |
  | d9 | −90 |

- `sweep`'s meshing modules: 3,805 calls, 3,602 identical, 0 flips.

  | row | triangles |
  |---|---|
  | `bisector_nodes`, 11 rows | −19,500 (main's insert gone) |
  | `spheres_crossing_off_every_edge`, 5 rows | −175,532 |
  | `snowman::a_cut_ends…` | +100 |
  | `tilted_sphere_pair`, 2 rows | +178 |

- Three `sweep` rows were red only with the trigger on, all 5-min-cap timeouts while other runs shared the machine. They pass in 185–226 s with it off, and none of their calls moved. The uncapped leg re-runs them.

CONDITIONS on the merged tree against origin/main:
- 636-cell class: 0 refused, 0 flat, 0 negative (least 0.363; with the trigger off, 28 flat and 25 negative).
- Bored ball: 0 refused or non-positive where main is positive.
- Three-face family: unchanged (least 0.014).

LOFT ROW: closed in 56f3ec37d0, cured on main by PR 7478 (0c54076d3b, merged 2026-11-24). Both bodies mesh on origin/main alone, with `check_mesh` Ok:
- `[0,1,0]` at δ 1e-3/2e-3/5e-3: volume 9.4696.
- `[0,1,0.3,0]`: volume 13.8947.
- The row's three cases all mesh at all three δ.

PR 7592 ANSWER (the retired in-lane rule): it is in my message of 12-02 and in the three-face row, unchanged.
