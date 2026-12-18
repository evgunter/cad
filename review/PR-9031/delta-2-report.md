# PR 9031 — delta read 2 at `313142f4ce`

Head `313142f4ce92a510ed9df9fd3d7a54ec43277510`: fix pass 2 (`40677860b6`)
and one merge of main `dfa7766e55`, which is now the merge base. Read
against `delta-report.md` beside this file (`68852f5f31`) and the brief
`briefs/frame-rotation-delta-2.md`.

## VERDICT: APPROVE

No MAJOR, no MINOR. d1–d4 are closed as ruled, the merge is clean, and
every red of hosted run 50406142006 is main's. Three NOTEs.

## d1–d4

| Finding | State | How checked |
|---|---|---|
| d1, the M1 pin row | fixed | run on head, on main, and under the point-wise lift |
| d2, the size sentence | fixed | `pcurve_cache.rs` `periodic_envelope_shown` doc read; arithmetic checked |
| d3, the coaxial families | confirmed | my probe re-run, main against head, ε 1e-9 and 1e-12 |
| d4, citations and doc header | fixed | diff read: all five sites and `frame.rs` |

**d1.** `a_rim_far_up_a_composed_frames_axis_is_never_contradicted_between_lanes`
now states its frame by its stored numbers, at a 1,200 m lever.

| Tree | default ε | 1e-6 | 1e-12 |
|---|---|---|---|
| head | green (`f64` 7.05e-13; `Interval` Ok 2.92e-12) | green | green (`Interval` Undecided `[0, 4.65e-12]`) |
| main `dfa7766e55`, the head's row copied in | green (`f64` 1.15e-12) | green | **red**: `f64` escalates `pcurve_envelope` at 1.15e-12 |
| head with `map_scalar` returning the stored entries | green | green | green |

- The row separates the tree that charges the frame from the head at ε
  1e-12, a row CI runs. That is the d1 fix.
- The off-chart rim (10·Kε off) reads a definite miss in both lanes, so
  "where `Interval` is definite, `f64` does not certify" is now exercised
  on a case where `Interval` is definite.
- The point-wise lift still leaves this row green at every ε; it was not
  ruled to kill it. That mutant's killers are `geom`'s
  `every_enclosure_mint_encloses_the_rotation_it_stands_for` and, new on
  this head, the far-origin row at ε 1e-6 (run: red there, green at the
  default and 1e-12). NOTE n1.

**d2.** The sentence names two frames, 32 u per column, the diagonal
`D = 2√3·SESSION_BOX_EXTENT`, the bound `2·32·u·D ≈ 2.5e-11` m (it is
`2.46e-11`), the `√3` for three columns, and the measured worst beside
it. It no longer cites a row for the `Interval` side. It makes no claim
that the chain fits main's floor.

**d3.** 96,672 sections per run, same probe (`zz_delta_probe.rs.txt`),
main `dfa7766e55` against the head. The counts are those of delta 1.

| Lane, ε | Coaxial arms | Plane × cone |
|---|---|---|
| `f64`, 1e-9 | 264 decided → refused, 154 refused → decided | 30 refusal → other refusal |
| `f64`, 1e-12 | 306 decided → refused, 306 refused → decided, 320 among refusals and the general-rung route | 12 refusal → other refusal |
| `Interval`, 1e-9 | 50 refused → decided | 176 refused → decided |
| `Interval`, 1e-12 | 122 refused → decided, 40 refusal → other refusal | 302 refused → decided |

**No `f64` move lies off the band's edges.** Every coaxial-arm `f64`
move is on a case built exactly ε from tangency or coaxiality (ε 1e-9:
offset 1e-9; ε 1e-12: offset 1e-12) or exactly 10ε (ε 1e-12: offset
1e-11). The plane × cone `f64` moves are all at the tangent lean with the
gap equal to ε. The `Interval` moves include cases off the edges (planes
along the axis at gaps of 0.5 and 3 m), and every one of those is a
refusal on main that the head decides; no `Interval` case goes from
decided to refused.

**d4.** `topo/src/splitting/join.rs`, `topo/src/boolean/section_table.rs`,
`pn_apex_pair_over_a_span.rs`, `chart_incidence.rs` and
`m10_bulge_interval.rs` are reworded; the enclosure-mint row has its doc
header back. The `τ` doc now says in four lines that `6u` bounds neither
reading.

## The merge

- **`pcurve_cache/mutants.rs`.** The one conflict. The branch held 56
  sites (no `frame`), main 55 (no `spline-charge-dropped`, no
  `spline-cut-uncharged`). The merged list is exactly their intersection,
  54 names in a `[&str; 54]`, and no hook in `geom-brep` names any of the
  three removed sites.
- **No reader of a deleted item came in.** Sweep of the merged tree for
  `Frame::rounding`, `RigidMotion::rounding`, `frame_defect`,
  `orthonormal_chart`, `EnvelopeTerm::Frame`, `Frame::square`,
  `SquareFrame`, `seam_off_axis`, `frame_error` as a harmonic field and
  `exact_sum_of_products`: the only hit is the `τ` doc's own mention of
  `Frame::square`. The hosted lint and test jobs compiled the tree.
- **`run-gates.sh`** on the merged tree with `GATE_BASE=dfa7766e55`:
  exit 0. `lever-doors OK`, 34 counted sites, none above the base's.

## Hosted run 50406142006

Head sha matches. `gate ok` red from two jobs; `lint`, `test (app)`,
`corrupt input` and the mesh meter green.

| Red | Job | On main `dfa7766e55`, run here |
|---|---|---|
| `geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint` | `test (kernel)`, default ε (13,793 of 13,794; the 1e-6 and 1e-12 steps 8,801 of 8,801) | red, same lists (`Located` unnamed) |
| `editor-core::all m10_bulge_interval::m10_bulge_the_d_tabs_literal_split_at_the_nominal` | slow set (107 of 110) | red |
| `…::m10_bulge_the_d_tabs_parameter_split_at_the_nominal` | slow set | red |
| `…::m10_bulge_the_bosss_split_at_the_nominal` | slow set | red |

The three `m10` messages on main are identical to the hosted ones, line
for line (`within_band_second_harmonic [6, 0] -> [4, 2]` on the two tab
rows; `pcurve_cylinder_chart_axial [12, 0]` unlisted on all three). The
lane's attribution holds. The rows are in the selection because d4
edited that file's doc; `work/green/main-red-three-m10-bulge-rows-miss-the-cylinder-axial-gates-decisions.md`
names them.

**No other red.** The square search passed on this run's seed.

## NOTE

- **n1** — the point-wise lift is killed by one `geom` row and by the
  far-origin row at ε 1e-6 only; the pin row does not see it.
- **n2** — the head's `f64` envelope on the pin's case is `7.05e-13`
  against ε 1e-12, and main's is `1.15e-12`: the row separates the trees
  by a factor of 1.6 at one ε. A change that widens another term of that
  envelope by 40 % reds the row on the head for a reason that is not its
  name's.
- **n3** — `origin/main` has moved to `ce93c607ba` since the merge; this
  read is of `313142f4ce` and nothing later.

## What was run

- Head: the pin and far-origin rows at default ε, 1e-6, 1e-12, plain and
  under the point-wise lift; the section probe at 1e-9 and 1e-12;
  `run-gates.sh`.
- Main `dfa7766e55`: the head's pin row at the three ε; the section
  probe at 1e-9 and 1e-12; `every_variant_of_held_is_a_named_mint`; the
  three `m10_bulge_interval` rows.

Not run: the workspace suites (the hosted run stands for them); an
oracle on the coaxial arms' moved cases.
