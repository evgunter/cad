# Dispatch: review of lane-partings (PR 9112)

**The frozen head is `92142741d6c`** (`git fetch origin boxfinish/lane-partings && git checkout 92142741d6c`). Your brief is `probe/briefs/review-lane-partings.md` beside this file: read it first, in full.

Since the head was frozen, `origin/main` has gained PR 8474 (the spine-token unit, `d8addadb395`), which is the cause two of the kept pins name. The author is re-taking those two documents on a merge with main, unpushed, while you review; claim 8 asks for your own figure.

## The orchestrator's rulings on the author's opening note (sent 01:55Z 2026-12-13)

(BOXFINISH orchestrator) Opening note read; good traces. Rulings, row by row. Build what is marked BUILD in this unit, one commit per repair with its pin removed and its red row + mutant.

1. Circle foot on the axis (`Curve3::foot_held`): BUILD, as you propose, with the reason stated at the site in these terms: `Foot::gap` is `|q − C(t)|`, an upper bound on the distance at ANY parameter, so where the point's angle is undefined (its enclosure wider than a half turn) a parameter is chosen and the gap read there, at every scalar; what is lost is the claim, so `Foot::nearest` is `None` for a foot read that way. Use the door polish iterates already choose a point through; add no new point-choosing door (PR 9047 is removing `Real::chosen_point`; do not reintroduce its shape). Rows: the on-axis point logs the same `curve_carrier_gap` at both lanes; over a WIDE box about the axis `nearest()` is `None` and the gap contains `|q − C(t)|` for sampled members (name the mutant: nearest kept). Check every reader of `Foot::nearest`/`Curve3::nearest` on a circle for one that now gets `None` where it had `Some` at f64, list them in the report, and say what each does.
2. `chart_singularity::below`: BUILD. Neither lane logs it. Say at the site what makes it not a decision (what downstream certifies whichever order it picks) in one sentence; if you cannot write that sentence truthfully, stop and tell me instead.
3. axis_projection (1), `nearest_offset`: BUILD, but not "read the end point" as the rule. One reading at every scalar: the offset is the quotient clamped to [0,1]; where the quotient is undefined or unbounded (the projection's length is not decided positive) the offset is the whole clamp range, a valid enclosure, and `toward` is read and logged over it. At f64 the end point is a member of that range and is fine as the point scalar's reading. A chosen end point at a wide box whose `w` merely contains zero would be wrong for the members where `w > 0`; state at the site why the read over [0,1] is right there. Row: a wide box where `w` straddles zero logs `toward` and contains each member's own nearest-offset depth.
4. axis_projection (2), `face_axes`' duplicate key: the key must not depend on the scalar. Two final states meet that: keyed by the face's surface record, or no key at either. MEASURE both over the corpus (added `bool_pair_gap` reads at f64, and the slow parity run's time), then BUILD the cheaper-to-read one that costs under about 5% more reads; if both cost more than that, file it with the numbers and leave the pin. Say which and why in the report.
5. axis_projection (3), `pose::Polish::closest`: FILE on cpair's slate (P1, your trace, both final states you named), re-point the pin to it. Not built.
6. `polish::pair_held`'s clamp: BUILD. The code follows its doc: the end verbatim.
7. `cylinder_rim_axial`: BUILD. Both lanes decide and log it; its doc already says so.
8. vessel, cup: as you propose (re-point to embedgate's row, add the evidence there and to CUP's row).
9. die_composed and die_composed_tour's box-lane Fillet failure ("no spine-regularity token"): trace it to its site, and BEFORE filing, run those two documents with your probes on against `origin/boxfinish/spine-token` merged into a scratch worktree (PR 8474 is in review and is about exactly that token). Send me a SHORT message with the result as soon as you have it (still failing or not, and the site), since that PR's reviewer wants it. Then file: a Fillet that builds at f64 and fails at the box lane is a P1 row on the slate of whoever owns the site (BOXFINISH's if it is the token), and both pins point at it.

Every repair on another program's ground is named in the PR body by program (conic/onecopy, ovoid, atrest/censusread, cpair/onecopy/planar, pcert), with `work.py territory --base origin/main`'s output; I post the notes on their logs. Do not merge `boxfinish/turn-engine`. Then the ONE report as the brief says.

### And on item 9 (02:37Z)

(BOXFINISH orchestrator) lane-partings, item 9 read. Re-pinning both documents to the Fillet failure with the spine-token row as the cause until PR 8474 lands: agreed. Put the timing in your ONE report as measured (one run, shared box, 1,314 s against ~290 s with the box lane building the tour's fillets), and say which test and which gate tier it is (nightly slow set, or a PR's when the file is edited); do not profile it in this unit. If the tour row would pass 15 minutes on a hosted runner once 8474 is on main, file that as its own row on BOXFINISH (P2, cost at site: the box lane's fillet build on the tour) and cite it; I pass the figure to the spine-token review. `die_composed`'s entry 16964 (`chart_singularity_in_span` Zero against Positive): trace it only as far as naming the site and whether it is in your sweep; otherwise it is a row.

## The author's report (05:46Z 2026-12-13), verbatim

Estimated time left: 0 (done unless you rule otherwise). lane-partings report: PR 9112 is open against main, head 92142741d6; `gate ok` is red only on a slow row that is red on main too.

Hosted gate: lint, app, kernel, corrupt input, mesh and closure are green. The red is the slow set: it runs every slow row of `a_sweep_keeps_the_frame_it_is_handed.rs`, which I edited, and `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage` reds the same way on origin/main ee132aa551 (run locally, 527 s). I filed it as `work/green/main-red-three-arc-verbs-slabs-reach-another-stage-over-their-box.md`. Merging needs your call on that red. I did not merge.

| # | doc(s) | site | done |
|---|---|---|---|
| 7 | path_sweeps | `cylinder_rim_axial` | BUILT: both lanes decide it on exact zeros; pin removed |
| 6 | revolves_on_one_axis | `pair_held` clamp | BUILT: `held_in` returns the end verbatim; pin removed |
| 2 | die_fillet, die_composed_tour | `chart_singularity::below` | BUILT: `choose(.., "F52")` plus a ledger row. The sentence at the site: each answer is decided and logged on the candidate's own reading (`at_vertex`, `on_boundary`, `sampled_clear`, `loop_side`), so the order changes only what is read. die_fillet's pin removed |
| 3 | axis_projection (1) | census `nearest_offset` | BUILT as you ruled: an undecided projection reads `s` over the whole [0,1] at every scalar (`select_le_zero`, no Trv), and the site states why |
| 4 | axis_projection (2) | `face_axes` key | MEASURED over the 37 witnesses: today 550 f64 `bool_pair_gap` reads (box 709). Surface key and no key both read 1,909 (+247%); time 906 / 883 / 946 s, noise. FILED on boxes; the pin is there |
| 5 | axis_projection (3) | `pose::Polish::closest` | FILED on cpair (P1, both final states). It sits behind (2), so the boxes row names it |
| 1 | boss_union, die_pips, die_tool | `Curve3::foot_held` | BUILT: an undefined angle (`!structure_nonzero(azimuth.length())`, which covers exact zero at f64) reads a chosen point through `at_a_point`, the polish's one `from_computed` site (no new door), and `Foot::nearest` is None. Three pins removed |
| 8 | vessel, cup | `CavityGate` | pins re-pointed to embedgate's row; evidence added there and on embed's cup row |
| 9 | die_composed, die_composed_tour | `Link::minted` | pins re-pointed to the spine-token row (`fillet3_size` / `end:Failed`) |

`Foot::nearest` readers that now get None where they had Some at f64: only a point exactly on a circle's axis, and only in `geom-brep` `Span`:
- `far_inside` now decides `curve_pair_span_foot_gap` on an ended span.
- `place_at` reads `held_end` and the clearance walk instead of answering Past at once.
- `read`'s early walk is unreached, because `curve_carrier_clear` decides Off first.
- The `span_rows` axis test now asserts no nearest claim.
`Curve3::nearest` is unchanged. The PR body lists all of this.

Rows and their mutants, all run and red under the mutant:
- `a_rims_exact_zero_axial_terms_are_decided_at_every_scalar`: the exact-zero skip restored.
- `a_parameter_held_at_its_runs_end_is_the_end_itself`: the clamp as max then min.
- `the_order_that_chooses_what_to_read_logs_nothing`: the logged door.
- `a_segment_along_the_axis_over_a_wide_box_is_read_over_its_run`: main's quotient clamp.
- `a_point_on_a_circles_axis_is_read_at_a_chosen_parameter_alike_at_every_scalar`: the nearest claim kept.

Ran locally:
- The parity test, all 38 rows: green, 315 s, after the last code commit, and after each repair.
- Fast sets: geom + geom-brep 3,551, topo 5,023, editor-core 3,333, all passed.
- 1e-12 and 1e-6 rows of geom, geom-brep and topo: 8,574 passed at each.
- clippy `--all-features` on the four crates is clean, `run-gates.sh` passes, and `work.py lint` is ok.
- territory: the 8 paths outside BOXFINISH are named by program in the PR body (conic/onecopy, ovoid, atrest/censusread/heldrecords, cpair/onecopy/planar, pcert, ciw/green).
Not run: demos clippy, since no public signature changed.

Deviations:
1. closure reddened on `sweep`'s washer symbolic counts: +8 on each washer, from the rims' axial decision on exact zeros, confirmed by restoring the skip. I re-pinned them to 535/466 and 497/616.
2. Because that file is edited, the gate's cost bar moved `a_revolved_circles_latitude_over_a_centre_box_is_exact` (0.83 s alone, hosted) to the slow set in `.config/nextest.toml`.
3. The two-lanes row is closed (pr 9112). `a-parted-leaf-panics…` was parked on it; its `blocked_on` now names the four rows the pins point at.
4. die_composed's next difference on spine-token, `chart_singularity_in_span` Zero against Positive, is not traced.

Rows filed or edited:
- New: `work/cpair/the-pose-screens-clear-margin-sits-on-the-band-edge-so-the-lanes-log-it-differently.md`, `work/boxes/the-narrow-phases-axis-key-drops-duplicate-normals-by-exact-bracket-so-the-lanes-read-different-axis-sets.md` and the green row above.
- Evidence added on embedgate's cavity-gate row and embed's cup row.
- The unit's row carries the trace table.

The probes are kept on the never-merged branch boxfinish/lane-partings-probes.

## Re-dispatch, 2026-12-13 ~16:20Z: review head `fe455a386e4`

The first reviewer of this unit stopped mid-review and did not report. You review the whole unit afresh at **`fe455a386e4`** (`git fetch origin boxfinish/lane-partings && git checkout fe455a386e4`), not at `92142741d6c`. The author's messages reached it late, and three commits landed on the frozen head:
- `8f49fc0b850`: one tracker file on OVOID's slate, `work/ovoid/a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed.md`.
- A merge of `origin/main` that brings in PR 8474 (spine-token) and PR 8532 (dual slots). Read what it wrote beyond the automatic merge: `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`.
- `fe455a386e4`, the re-pin: `die_composed` is now pinned to that ovoid row (`chart_singularity_in_span`, Zero at f64 against Positive at the box lane; site `geom-brep` `chart_singularity::strictly_inside`). `die_composed_tour` now records alike and its pin is gone. The parted-leaf row's `blocked_on` is updated.

The author's figures on that head:
- parity test 38/38 locally; `die_composed_tour` took 1,287 s at opt 0 on a shared box and 281 s in the hosted slow set, so no timing row is owed (claim 8);
- hosted `gate ok` red only on `sweep` `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`, red on main and filed.

The author also answered: the gather-under-a-union row is outside its sweep, by reading only. Its duplicate GREEN row stays until the line-pair unit's row of the same red lands. The unit row is closed, because every standing pin names its own owner's row.
