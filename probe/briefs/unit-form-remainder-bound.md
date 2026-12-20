You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules); DESIGN.md's E12 (the read door) and the module doc of `crates/geom-core/src/sym/read.rs`.

## The unit
- **Branch:** `boxfinish/form-remainder-bound`. **Row:** `work/boxfinish/a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide.md` (read it whole, with its 2026-12-20 re-take).
- **What is decided (do not re-open it).** Two designers weighed this row independently and, after two rounds, agreed (record: `analysis/design-fork/gap-a-read-encloses`, both rounds' reports under it). The read door already encloses every operation the row named (`abs`, roots, `min`/`max`, the rounding charge). The width comes from one missing invariant of the door's first-order form `c + Σkᵢεᵢ + r·δ`. A node keeps two enclosures of one real, the form and its range `v`. The range learns from the form (they are intersected), but the form never learns from the range. A wall's aim step has a sharp range (`[0.19, 0.31]` at ±0.25) and a remainder of 1.49, grown at `edge_clearance`'s clamp and its chord over `sqrt(h²)`. When `h` cancels downstream, the remainder survives, not the range.
- **The change:** at the form's one constructor (`make`), hold *the remainder never exceeds `rad(v) + Σ|kᵢ|`*. Where it would, re-centre the form on `mid(v)` with that remainder and the same linear part. The designer's snippet, to be made right, not copied:
  ```
  let (vm, vd) = mid(v);
  let alt = (iv(vd) + iv(radius(&ks, 0.0))).hi();
  if alt < r && vm.is_finite() { return Some(Affine { c: vm, k: ks.into(), r: alt, v }); }
  ```
  - **Soundness (state it in `Affine`'s doc as the type's invariant, with the proof):** at each member the real lies in `v`, because `v` is the meet of the form's range with the operation-by-operation interval over the current brackets, and both enclose the real. `Σkᵢεᵢ` lies in `±Σ|kᵢ|`. So the real minus `Σkᵢεᵢ` is within `rad(v) + Σ|kᵢ|` of `mid(v)`. Rounding: `mid` must return an outward bound on the half-width, and the sum must be rounded outward. Check both in the code. Where the operation's interval is not valid, `v` is the form's own range and the invariant changes nothing. Confirm that the value channel's interval, which can belong to an older bracket, does not enter `v` inside the walk.
- **Measured by both designers** (main `69edb32daf`, ε 1e-9, `lined_brick` and the extrude door's slab; scratch, unpushed): with the invariant alone, all six aims read at ±0.25. The walls' first stop moves from the turn at ±0.12 to the turn at ±0.3 (`[−5.08, 4.21]`, invalid), with the edge gap from ±0.45. Cost on 105 side reads: 5.52 s on main, 5.58 s with the invariant. The `geom-core` suite was unchanged by it (1506 of 1507 both ways).
- **The work:**
  1. Build the invariant in `sym/read.rs` (or wherever `make` lives), documented as above.
  2. Add a row in `sym/read.rs`'s tests that a capped quantity under a cancelling subtraction would turn red without it, e.g. `h − (h − min(c, f(h)))` with `f` loose. Show it red with the invariant reverted.
  3. **The closing test:** turn on the walls' rays in `side_reader::boxed_brick_rows::a_lined_boxed_brick_reads_by_its_caps_own_rays` and `sweep`'s `an_aimed_ray_over_boxed_door_bodies::a_door_slab_reads_its_side_by_its_caps_rays_over_a_wide_box`, reading all six aims at ±0.25. Re-take both `#[ignore]`d remeasure rows (`remeasure_door_slab_each_aim_per_face`, `side_reader_remeasure_rows.rs`) and report each aim's first stop width by width.
  4. **Pins that move.** The invariant only shrinks remainders, so a read can only go from unsettled to settled, or report a tighter enclosure. Run topo's, sweep's and editor-core's whole suites, and the tour. Every pin that moves gets re-baselined with what moved and why (a golden or a count moving for a reading that became right is not a cost to weigh). A pin that moves the other way (settled to unsettled) is a bug: stop and report.
  5. Re-measure PR 7852's ≤1.1× cost bar on the door's corpus instruments, or say why the run above stands for it.
- **File, in your PR, on READREACH's slate** (`work/readreach/`):
  - (i) **The door's exact method reads the box-resolved normal form.** Today it reads the plain form, where `select` atoms have no enclosure; the decision read's depth (`signed::ENCLOSE_DEPTH = 8`) should be a work budget rather than a wall. Measured: the gap reads its constant at ±0.25/0.45/0.6, at +27 % on 105 side reads alone. Acceptance: the gap at ±0.45 under this invariant. It carries the next point as its condition.
  - (ii) **`forms_early` is not forgotten when `Sym::param_over` moves a bracket.** It is latent in the identity test's early pass today.
  - Add one dated line to `work/readreach/log.md` announcing the seam: what you change in `sym/read.rs` and why.
- **The tracker:**
  - On this row: remove `design: true`, with a dated note that two designers decided it and the record is on `analysis/design-fork/gap-a-read-encloses`. Set `status: dispatched`, `branch:` and `pr:`.
  - Close it when the closing test holds. File the turn at ±0.3 (invalid; whether it is READREACH's `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided` or its own question, trace the `checked` memo first) as its own row if it is not that row.
  - Correct the row's brief-level error the designers named: the turn binds before the gap, at ±0.12.
- **Review:** single, on Fable, FULL (an invariant every first-order read passes through, with a one-line proof to check and pins to move); letter M. The orchestrator dispatches it on your report. Write the PR body so it can be falsified: the proof and its rounding, the new row red without the change, every moved pin and why, the closing test, the cost.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main is red today on editor-core's two `a_tilted_cut_read_on_a_later_aim_certifies_whole` rows; another BOXFINISH lane fixes those, and a red on them alone is main's.
- Another BOXFINISH lane (`boxfinish/place-node`) is adding a place node kind in `geom-core`'s `sym`; if both touch the same lines, merge its branch rather than diverge, and say so.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, the measurements, what you could not do, and the rows you filed.
