# Confirming read of `oneround/turn-lever` at `fc69f8b802`, reviewer r1

Raw results, scripts: `analysis/oneround/turn-lever/review-r1/confirm/`. No helper used.
**Verdict, for the fix pass as far as read: APPROVE.** No MAJOR, no MINOR, 4 NOTE.

## K1, the declaration tied to its consumer: CONFIRMED (executed)
- Each of the nine rows constants, type and `acts` field swapped to the other
  type, one at a time, `cargo check -p geom-brep -p topo --lib`: none builds,
  and each fails at its consumer (`swap.txt` the five in topo, `three.txt` the
  four in geom-brep). The two gates fail at `Ok(decided)`, `return Ok(opposed)`.
- Sealed in fact: an `impl geom_brep::Acts` planted in topo fails on
  `reach::sealed::Sealed` (`two.txt`). No helper generic over `Acts` exists
  outside `reach.rs`; no consumer collapses the answer (read).
- **N1** (NOTE, DEMONSTRATED, `sure`). The singular turn's three signs act alike
  once through the door (`Ok(Decided { .. }) => Err(stop)`,
  `pcurves/decision.rs:437`), so its tie is that pattern's type name alone.
  Two edits, `Ok(_)` and the swap, build. One row then reds,
  `a_turn_on_the_mark_straddles_where_the_bound_from_above_reads_off_it`
  (319 of 320 pass in topo's turn, mark, period, pcurve rows; `four.txt`).

## K2, the charged hold: CONFIRMED (executed)
- Re-run and pushed past (`far-*.txt`): the brick, a 1e-3 × 2e-3 × 900 brick, a
  block with four filleted edges, a dome; each as built and turned about two
  axes; offsets 1 to 1e10, 1e12, and 1e15, 1e100, 1e300 at ε 1e-12; ε 1e-6,
  1e-9, 1e-12. 312 readings: every edge bounded from above, every hold Zero,
  no Positive, none undecided, no panic. I found no input that reaches it.
- The control is real: charge taken out, the unit's own row
  `a_far_bricks_plane_covers_hold_their_vertices` panics at ε 1e-9 and 1e-12.
- A bound on the rounding: measured, not proved. The charge is 16 half-ulps of
  `|p| + far`. Cut to 1 half-ulp, 240 readings (ε 1e-9, 1e-12) stay clean; cut
  to a quarter, 44 go Positive or panic (`six.txt`): the charge stands 16
  times over the rounding on these bodies. On `Interval`: only read, `likely`.
- **N2** (NOTE, BY-INSPECTION, `sure`). The charge is 1.8e-15 · (|p| + far). At
  ε 1e-12 it passes ε from about 560 units out and is about 3ε at the session
  box's corner, so a vertex is taken as held when off by up to the band plus
  that; `holds_points`' doc says "by less than the band". It errs toward
  serving, by about 3e-12 m at most inside the box; at ε 1e-9, 0.003ε.

## K3, the merge's bound: CONFIRMED as far as the kernel runs (executed)
- `demos/tour`, `demos/wild`, `benches` build; `cargo check --workspace
  --all-targets` passes plain and with `--features probe` (`five.txt`).
- **N3** (NOTE, DEMONSTRATED, `sure`). True of every scalar handed to topo or
  sweep, not of every `Real`. `ScalarLanes` holds for `f64`, `Interval`,
  `Sym<f64>`, `Sym<Interval>`, `Dual<f64>`, `Dual<Interval>` (compiled), and
  `Probe` under its feature; not for `Sym<Dual<Interval>>`,
  `Dual<Sym<Interval>>`, `Dual<Dual<f64>>` (compiled). Only the first is
  used, in two geom-core test files that reach no body.
- No public door carries the bound idly: `graft_disjoint`,
  `graft_disjoint_all`, `insert_void`, `insert_voids`, `joinable_vertices`,
  `edge_wedge`, `edge_wedge_description`, `run_battery`, `run_battery_for`,
  each put back to main's `Decide`, fail to build. Not tested:
  `face_azimuth_window_traces` (feature-gated) and `graft_disjoint_all_keyed`.

## The two lines asked for
- `decide_past_a_zero`: as the row says (a `debug_assert` only; one caller).
- **N4** (NOTE, BY-INSPECTION, `sure`). `gate_at_reach`: one caller outside
  geom-brep (`slit.rs:2616`). `folded_lever`: two in topo's production code,
  not one (`contact_verify.rs:328`, `:600`), and a test (`ops.rs:10545`);
  both read the sign of a sagitta, which the lever's length cannot turn.
Not run: topo's whole `ci` set on any mutant, and nothing of V3, V5, V6.

## The merged head, `crates/topo/src/cover.rs` at `59aa1595ad`: nothing moved
- **The charged hold is kept exactly** (DEMONSTRATED, `sure`). The block from
  the reach's ruled cover through `holds_points` is byte-identical to
  `fc69f8b802`'s (`diff` of the two ranges, empty); `running.rs` is untouched;
  `holds_points` has the same two callers. Re-run on the merge
  (`seven.txt`): my 240 far readings at ε 1e-9 and 1e-12 are clean, and the
  unit's far-brick row with topo's cone rows pass (175 of 175, both ε).
- **The resolution is main's arms with the unit's `lifts` guard** (read,
  `sure`): against `3125ddf637` it differs in `face_cover_in` only by `lifts`
  on the cone's apex read, the sphere's window and the torus's window. An
  unlifted read keeps the apex in the hull, the wider side.
- **Main's cone arm meets the hold nowhere new** (BY-INSPECTION, `likely`).
  The hold reads `face_cover` through `wedge_reach::held` as before. A plane
  face's cover is still its boundary's convex hull (`Surface::face_region`),
  so the panic's premise is the one I tested. The cone's cover changes in one
  case: two loops each winding once now leave the apex out of the hull. That
  cover still holds every stored vertex (they are in the boundary's hull) and
  is no plane's, so it can shorten a bound from above but cannot reach the
  panic or drop a hold. I ran no cone face far from the origin.
- `98512dd6d3` touches nothing I confirmed: it renames two test modules
  (`reach_rows`, `wedge_reach_rows`) and shrinks a shared surface key once in
  one row; no rows constant, consumer, hold or bound changes.
