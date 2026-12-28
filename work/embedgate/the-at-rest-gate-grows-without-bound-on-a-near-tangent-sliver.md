---
id: the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver
kind: issue
title: The at-rest gate's memory grows without bound on a turned near-tangent sliver (about 1.3 GB a minute), where it should refuse as Budget
status: closed
opened: 2026-12-16
closed: 2026-12-24
priority: P1
cost: M
---

## Finding

`sweep::all a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume` (`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs:64`) runs its process out of memory on `embedgate/gate`. It splits a unit cylinder by eight near-tangent planes (`POSES`, ψ from 1e-3 down to 3e-6, `:52-61`). It turns each sliver rigidly and asserts `topo::validate_geometric(turned) == Ok` (`:101`). Main is green on it.

- **Local**, on PR 9444's head `a5e6247f6d` (main merged into the gate), in CI's closure config with `--profile ci`, on the kernel shard at four threads. RSS was sampled every 5 s: 1.0 GB at 1 min, 4.5 at 4, 8.6 at 7, 12.5 at 10, and 13.7 GB at 11 min. That is about 1.3 GB a minute, linear. The kernel then OOM-killed it. Every other kernel test over the same 9,098 peaked under 180 MB.
- **Hosted**, on PR 9426's `test (kernel)` job 153029733005 (its merge ref into the gate, before main's merge): `SIGKILL [1784.782s] (2273/8224)`, and the run's summary is "2273/8224 tests run". The gate's kernel jobs since then read as finished, but they were cut short here.
- On PR 9444, four `test (kernel)` runs lost their hosted runner at about 80–85 minutes, with one runner taking the whole kernel partition.

A limit refuses typed, as `Budget`. Growing until the process is killed is a gate defect, whatever the body.

## Measured (2026-12-16, PR 9444's head)

The test ran alone under a 9 GB virtual-memory cap, under gdb, catching the allocator's abort.

- **The pose: the first, ψ = 1e-5, φ = 0, L = 0** (`POSES[0]`). It fails during the split (`topo::splitting::split`), before any turn. The split side's `finish` asks the at-rest embedding question, and the process aborts on a single 12 GiB allocation, a `Vec` doubling.
- **The structure that grows is `k_stats`' verdict log.** `Sweep::run` asks the question inside `k_stats::unlogged("F41", …)` (`crates/topo/src/clearance.rs:2002`). That opens a `Bracket` (`crates/geom-core/src/k_stats.rs:921`), and every decision of the whole sweep is pushed onto it (`record_verdict`, `k_stats.rs:721`). They are dropped only when the sweep ends. A `Verdict` is a name, a sign and a role, about 24 to 32 bytes. So 13.7 GB is about 400 million decisions in 11 minutes, about 600,000 a second.
- **The decisions come from the departure arm's curved presentation.** The stack at the abort:
  - `certify_pair_in` → `departure` → `first_order` → `present` → `present_chart` → `present_curved` → `curved_walls` → `graph` → `graph_read`;
  - then `injective`'s rim graph (`injective.rs:1274`) → `cell_region::clear_of_arc_as` (`cell_region.rs:299`);
  - then `splitting::containment`'s arc walk (`ArcPieces::clear`, `geom::curves::on_carrier::point_walk`, bisecting pieces) → `decide`.
- **What bounds what.** One arc walk is bounded by `geom_core::bisect::PIECE_BUDGET` (4096 pieces). The sweep is bounded by `GATE_BUDGETS`: 65,536 cell pairs, depth 40. Nothing bounds how many decisions one pair's presentation makes across its cells, rims and arc walks. Nothing bounds the verdict log `unlogged` keeps, either. So the work is finite but has no budget a refusal reads, and the memory grows with it.

## A second test reaches it (2026-12-23)

Main added `the_faces_beside_a_slivers_ellipse_run_its_width` to the same file (`df51e08ca9`). It splits the unit cylinder at the same eight `POSES`, so each split's finish asks the at-rest question of the same slivers. On the gate with main `fdb854f90f` merged it had no answer after 25 minutes of CPU, at a steady size, beside `a_turned_sliver_validates_and_measures_its_own_volume`, which had none either. On the gate it is in the slow set, since it cannot end in a fast slot. It blocks the landing. It answers now, and red ("Measured on the third merge of main", below).

**`a_turned_sliver_validates…` passes since main `49b271874d` came in** (2026-12-23, `embedgate/merge-main-3`, default ε, 2,073 s beside three other tests). A split that the gate refuses is a skipped pose to it, so a pass does not say that every sliver certifies: the landing census's trial merge counts three bodies refused in it. It is in the slow set now.

## Next

Two parts, of different size:
1. **Memory.** `unlogged` keeps verdicts that it drops unread (`drop(scope.finish())`). A bracket that counts nothing, or that discards verdicts as they come, would hold the log at constant size. `unlogged_but_escalations` keeps only the escalations it may relog. This is small. Alone it trades an OOM for a long run.
2. **Work.** A budget on a pair's presentation, its decisions or its arc walks charged to the pair, would refuse typed as `Budget` rather than run on. That is the fail-loud fix, and a design question: what the charge is, and where it sits.

## Spec: a budget on the question's work (part 2; a design fork)

### The ruling (2026-12-16; it supersedes the draft below)

Two Opus designers reconciled the fork in three rounds (`log.md`, 2026-12-16 21:38Z). Both measured on `embedgate/unlogged-keeps-nothing`.

- **The draft's premise was wrong.** The cell budget is cumulative over the whole question (`Walk::split`'s `committed`), not per level. So the sliver does end, at `Budget{Pairs}`. With defect 1 fixed, it refuses deterministically after 112,271 tasks, in about 6 minutes. The draft's "hours" estimate is withdrawn.
- **Two defects, each its own row:**
  - `a-carriers-point-walk-levers-every-piece-at-the-whole-carriers-top-speed`: the arc walks' 140× piece overcharge, a class across every `point_walk` caller;
  - `departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver`: pair `(0, 2)`'s growth in depth.
- **The wall is a fixed decision bound per question**, after Ev's PR 6102: per-question constants, never dependent on how the faces are cut.
  - `Budgets.max_decisions`, checked in `walk` as each task is admitted. It refuses as `CellBudget::Decisions { max_decisions }`, read as `EmbeddingUncertified { Budget { stop: Decisions, a, b } }`.
  - The count lives on the scope frame, so there is one source of truth and no second meter. Every frame counts whatever its `Keep`, and a nested frame adds its count to its parent's on close.
  - The frame stack moves out of `k_stats` under a production name (for example `geom_core::scope`), and `k_stats` keeps the probe recorder.
  - The size is 2^26 for now, re-measured once both defects are fixed, so that no valid body sits within 4× of it.
- **Not per face pair**: that grows with how the faces are cut. **Not per task**: the valid maximum is 99,293 tasks, against the sliver's 112,271.
- A clause for Ev, raised separately: each kernel question states one fixed bound on its work, in one unit, which its refusal reads. The build does not wait on it.

**The module's name waits for main (2026-12-28).** What the ruling needs is
the count on the frame, `decisions()`, and frames that keep no verdicts, and
those stay. The move to `geom_core::scope` is folded back into `k_stats` for
the merge of main at `405b44efc9d`: main never took it, about 65 of its merges
since `9275293ec2` change `k_stats.rs`, and holding the split against them at
every merge costs more than the name gives. The move is then its own small PR
into main, before the gate lands, so that both sides have it.

### Defect 2's ruling (2026-12-17)

Defect 2 is the departure arm's run lever, not a separator reading the pair wrong. The sliver is valid. Its pair parts by a margin of about α · run ≈ 1e-10, read off two loose lower bounds, and `parts` multiplies them, which ratified `[topology.tiers]` retires (`departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver`, parked on `embed/no-run-gate`).

Until that lands, this row accepts the sliver's question refusing on the decision wall, `Budget { stop: Decisions }` (PR 9539), as the per-question backstop. The wall's size is re-measured once `embed/no-run-gate` reaches the gate.

### The draft (superseded by the ruling above)

### What was measured (2026-12-16, CI's closure config, f64)

A temporary counter, since removed, counted every classified decision per thread. The clearance walk read it before and after each cell-pair task, and summed per face pair and per question.

**The sliver, `POSES[0]`, the split side's question.** Three face pairs. One of them, `(0, 2)`, takes it all:

| at | tasks done | decisions | largest task | depth reached | that face pair's decisions |
|---|---:|---:|---:|---:|---:|
| 1st sample | 2,604 | 4.3 M | 24,773 | 20 | 3.7 M |
| 2nd sample, 10 s later | 5,043 | 9.6 M | 24,773 | 23 | 8.6 M |

So it does about 2,000 decisions per task, at about 500,000 decisions a second, and keeps going. The pair budget (`GATE_MAX_CELL_PAIRS` = 65,536) is a bound on the frontier per level (`clearance.rs`'s `walk`: `discharged + violated + refused + frontier.len() > max_cell_pairs`), and the depth floor is 40. So the walk can visit about 40 × 65,536 tasks, about 2.6 M, before either refuses. At 2,000 decisions a task, that is about 5 G decisions and hours: finite, but no bound a refusal reads in time.

**The census' slowest valid bodies.** These are the 15 slowest passing `sweep::all` tests of PR 9426's hosted kernel job, each a valid body the gate certifies. The maxima over all of their asks:

| test | asks | largest task | largest face pair | largest question |
|---|---:|---:|---:|---:|
| `blend_band_reach_chain_ends::a_cut_off_face_at_another_links_end_is_metered_against_the_link` | 9 | 8,883 | 3,947,257 | 3,982,768 |
| `a_cylinder_split_just_off_its_rim_vertex::a_sliver_just_off_the_rim_vertex_builds…` | 12 | 869 | 1,001,963 | 1,011,664 |
| `band_planar_consume::a_tilted_bore_inside_at_both_planar_caps…` | 6 | 8,284 | 772,451 | 776,187 |
| `band_planar_consume::a_tilted_bore_inside_the_chamfers_prism_goes_with_it` | 10 | 8,284 | 772,451 | 776,187 |
| `a_plane_moved_to_a_cone_apex::…plans_the_ellipse_it_cuts` | 3 | 2,097 | 207,087 | 238,011 |
| `a_plane_grazing_a_short_ruling_at_an_apex_reads_the_ruling::…` | 7 | 1,099 | 130,381 | 130,381 |
| `a_thin_tube_cut_by_a_brick_meshes::…` | 6 | 746 | 115,242 | 123,924 |
| `a_ring_on_a_sphere_face::a_pierce_ring_beside_a_sphere_island_stays_outside` | 14 | 947 | 80,225 | 160,543 |
| the other seven | 6–44 | ≤ 1,192 | ≤ 63,131 | ≤ 125,322 |

The valid maxima, then: **8,883 decisions per task, 3.95 M per face pair, 3.98 M per question.** The sliver passes the valid face-pair maximum within about 10 s, and its tasks are not the largest (24,773 against 8,883 is only about 3×).

### What is charged: options

1. **Decisions per face pair.** A counter in `k_stats`' funnel (`classify`, one increment), read by the walk per task and summed per `(i, j)`. It refuses the face pair once its sum passes the bound.
   - For: it charges every kind of work, the presentation, the arc walks and the certificates, and the sliver separates by its face pair at once.
   - Against: a counter in the funnel's hot path, read by a caller that is not the funnel. And a decision is not a fixed cost.
2. **Decisions per question.** The same counter, summed over the whole sweep.
   - For: the simplest. It is the one number a question's price is.
   - Against: a body with many face pairs, each modest, approaches the bound by its size, not by any one pair. The census' largest is 3.98 M, against a face pair's 3.95 M, so today it is one pair either way.
3. **Tasks per face pair** (the cell pairs a face pair is split into, at every level). No counter in the funnel: the walk counts its own tasks.
   - Measured (2026-12-16, the same config and counter, now removed, counting the walk's own tasks per `(i, j)`) on the same 15 valid bodies. The largest face pair is `blend_band_reach_chain_ends::a_cut_off_face_at_another_links_end_is_metered_against_the_link`'s: **99,293 tasks**, carrying its 3.95 M decisions, about 40 a task. Next are the two `band_planar_consume` tilted bores at 20,699 and `a_cylinder_split_just_off_its_rim_vertex` at 20,399; the other eleven are at 11,303 or under.
   - The sliver's face pair had 2,604, 5,043 and 7,120 tasks at three samples 10 s apart: about 200–250 a second, and falling. It does about 2,000 decisions a task, so it is heavy per task, not many-tasked.
   - So tasks separate the sliver badly. Its face pair passes the valid task maximum only after several minutes, against about 10 s for the decision maximum. A task bound 4× over the valid maximum (about 400,000) would take it half an hour or more, if the rate held.
   - Against: it misses one task doing unbounded work. The largest task here is 24,773 decisions, so that is not today's failure, but nothing bounds it.
4. **Arc-walk pieces per face pair.** `PIECE_BUDGET` already bounds one walk at 4,096 pieces. This would charge the pieces to the pair.
   - Against: it is targeted at today's hot path, and misses any other.

### Per pair or per presentation

The growth is the number of tasks (cells) of one face pair, each ordinary. A per-presentation charge, one task's work, does not catch it: the largest task is 24,773 decisions, against 8,883 valid. A per-face-pair charge does.

### Size

The valid maximum per face pair is 3.95 M decisions. A bound of 64 M per face pair is 16× over that, and the sliver reaches it in about 2 minutes at f64, at CI's opt level.
- At `Interval` and `Sym`, a decision costs more, but the count is the same, so the bound reads the same work.
- To be checked before landing: the same counts over the census' whole sweep (`work/embedgate/the-at-rest-gate-certifies-embedding.md`'s price section has every ask). No valid body within 4× of the bound should refuse.

### Where it sits and how it reads

- **Where.** `Budgets` gains a field, `max_pair_decisions`, beside `max_cell_pairs` and `max_cell_depth`. `GATE_BUDGETS` sets it, and `editor_core`'s whole-body question takes its own.
  - The walk (`clearance.rs`'s `walk`) reads the funnel's counter before and after `q.pair`, and keeps a sum per `(task.i, task.j)`.
  - Past the bound, it refuses that pair's remaining frontier tasks. Those are its tasks in `w.next` and in the current level, which it would otherwise go on to split.
  - The counter is a thread-local `u64` in `k_stats`, incremented in `classify_quoting`.
    - A detached job on a rayon worker counts on its own thread, so `map_detached` must hand the count back with its recording and `splice` must add it. That is the same composing half the verdicts use.
- **How it reads.** A new arm, `CellBudget::Decisions { max_pair_decisions }`, beside `Depth` and `Pairs`. It reaches the at-rest gate's finding as `ValidationError::EmbeddingUncertified { refusal: Budget { stop: Decisions { .. }, a, b }, .. }`. `embedding_refusal_words` gets "a face pair took {max} decisions, the decision budget". Recourse is as for `Pairs`: a budget, not a finding about the body.

### Questions for the designers

1. Is the charge decisions (1), or tasks (3), which needs no counter in the funnel? And per face pair, or per question (2)?
2. Is the size 64 M per face pair, or should the bound scale with the face pair's own complexity (rims, degree)?
3. Is a hot-path counter in `classify` acceptable? `k_stats` already writes a thread-local there, the frame, so the counter adds one `Cell` increment per decision.

## Measured on the gate (2026-12-17, EMBEDGATE's census)

`sweep::all a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume`
now finishes red rather than growing: "VACUOUS: turned slivers {"split
refused": 8}" (`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs:132`).
Every turned sliver's split refuses, so none is left to measure.
- It took 1408 s in CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`).
- Locally (`--profile ci`, default ε, alone in its binary) it took
  1223 s on the gate `66af4b60ee` and 1312 s on PR 9553's head.

Memory was not read on any of these runs.

## Measured on the third merge of main (2026-12-23)

On `81b220626a` (the gate `758e427dbb` with main `41e77190d8`), default ε,
each test alone in its process, at opt-level 0, on a box of four cores that was
busy with other tests and builds, so the times are upper ones:

- `a_turned_sliver_validates_and_measures_its_own_volume` **passes**, in
  1,634 s.
- `the_faces_beside_a_slivers_ellipse_run_its_width` **is red**, in 1,594 s:
  "VACUOUS: runs beside a section ellipse (read 20, split refused 3) —
  "read" reached 20 of the 32 this row needs". A split that refuses is a
  skipped pose to it, and three of the eight poses still refuse, so it reads
  the runs of the other five and falls short of its floor. What it owes is
  those three splits' verdicts.

## Closed (2026-12-24)

Both parts are in: an unlogged scope keeps no verdicts, and the question has a
decision budget. The sliver no longer reaches either, since the wall and the
cut a hair off it are signed by the wall's bend (`injective::bows_off`). At the
default ε, one container:

- `a_turned_sliver_validates_and_measures_its_own_volume` builds and turns all
  eight poses, in 2.3 s, and now asks for all eight;
- `the_faces_beside_a_slivers_ellipse_run_its_width` passes, in 1.5 s, where
  it was red at 213 s on `be8ea023f5`.
