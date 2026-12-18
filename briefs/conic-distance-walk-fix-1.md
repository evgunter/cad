# PR 9591 (conic-distance walk): fix pass 1

From the ONEROUND orchestrator, 2026-12-18 at about 23:50Z. Both reviews were read on the frozen head `1700ec43fb`. Read both reports in full; this list is the adjudicated union of the two and what is ruled on each.
- Review 1: `oneround/review-conic-distance-walk-d8a01b0d` @ `ab31fc5ab2`, `review/PR-9591/report.md`.
- Review 2: `oneround/review-conic-distance-walk-dbed6ff0` @ `475c03e0d3`, `review/PR-9591/report.md`.

Their probes are in their appendices: review 1's `review_axis_*` and `review_slack_end_c7`, review 2's `zz_c7`, the C3 probe and the battery.

## Ruled MAJOR

**1. The torus step jet divides by ρ (and by g) with no guard** (review 1 MAJOR 1, demonstrated; review 2 F11).
- What it is: near the axis, `step_jet`'s F‴ reads as noise; the cell is decided on a bound that does not hold, and the door ends in `ImpossibleCount` (base 400/400 right on the aimed rows, head 267 right and 133 faults).
- The module doc (`conic_distance.rs` ~l. 114) already states the rule: a cell that may reach the spine is decided on its value alone. Apply it on the torus. The spine there is the axis (ρ = 0) and the core circle (g = 0). The test is whether the cell can reach the spine, read from an enclosure over the cell, the way the sphere/wall arm's `PerCell` reads it.
- The criterion must come from what the division needs, never a tuned constant. If the near-axis noise starts before the cell can reach ρ = 0 (review 1 shows bad F‴ at ρ ≈ 1e-7 to 1e-12), say what criterion you take and derive it in the doc.
- Rows:
  - review 1's aimed near-axis rows become a row in geom-brep;
  - its 20,000 random near-axis rows (six tori) run base against head: 0 `ImpossibleCount` and 0 wrong. A typed refusal is allowed, and is counted;
  - add a row through the core circle.
- The module doc's sentence must be true of both arms when you are done.

**2. The slack-end row: an uncertified run is read as "not joined"** (review 1 MAJOR 2, review 2 F1; both demonstrated).
- Ruled a defect, not the end rule's meaning. C5 owes an end a meeting, or a refusal. `run_on`'s `false` means "not certified within the budget" as well as "decided off", and the PR turns main's refusal into a certified answer short a meeting at a start 4.5e-13 m from the torus.
- The fix is a three-valued run reading at the end rule as this PR reaches it (`cross::place_past`, and `Span::place_root` wherever it reads the run):
  - on: the meeting;
  - decided off: past the span;
  - not certified: a typed refusal.
- `a_root_beside_the_start_meets_there_only_by_its_run` asserts a meeting or a refusal, judged against the exact oracle's distance, not against `run_on` itself (a row that recomputes the door's own reading tests the wiring, not the outcome). Fix its doc to match.
- This is the C5 fix of the P0 issue `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md` (its option (b)). That issue says (b) may be a design question because of its **17 gap-band rows**: arcs whose start lies in the band's gap.
  - Run its battery base against head: `analysis/oneround/conic-distance-walk/cdw_edge_pos.rs` on `oneround/conic-distance-walk-wip-alt-probe`, 98 rows.
  - Also run both reviews' `near_villarceau` stand-offs, and review 2's delta-review fat-torus case (R 1 / r 0.25).
  - **If any gap-band row moves from an answer to a refusal, stop before pushing and tell me the count and one example.** That row goes through the design fork first.
  - Otherwise cite the issue in the PR body and say which of its instances this closes.

## Ruled MINOR (all taken)

3. **Bisecting on the residual is unpinned in geom-brep** (review 2 F2; review 1 called the mutant equivalent, and review 2's two red sweep rows show it is not). Add a geom-brep row that reads a stored bracket's two ends with `implicit_residual` and asserts opposite signs. Mutant "bisect on δ" must go red in geom-brep.
4. **Main's answers refused at the band's edge** (review 1 MINOR 3, one row; review 2 F4, 18 whole-turn rows and 3 sub-arcs). They are sound refusals; no code. The PR body states "0 of main's answers refused" as true of its own batteries, and lists these rows with the trace (`least` at Kε, ε 1e-8).
5. **The sixteen-value sum's pin** (review 2 F3; review 1 MINOR 7). Add review 2's three poses over the row's threshold (its appendix B; worst 2.78e-2 of the floor) and any worse pose you find. State the measured worst in the row's doc and in the body (the body's "≤ 3.8e-4" goes). Keep a threshold that holds with margin over everything measured.
6. **What the unit row said goes, still there** (review 1 MINOR 4, review 2 F5; SILENT).
   - Delete every item with no production caller: `conic_torus_implicit`, `conic_torus_jet`, `conic_torus_residual`, `conic_torus_split`, `TorusDegreeTwo::degree_two`, `f_per_metre_surface`, `ring_floor`, `conic_torus_form` / `ConicTorusForm`, their `lib.rs` exports and their `bare-rounding` markers.
   - A row that used one as its oracle moves to `conic_oracle::exact`.
   - Also: the roster's `ROOT_SLACK` and `TORUS_ROOT_SLACK`; `window_rows.rs`' `RootSlack` refusal naming `conic_quadric_sub_root_slack`; `quadric_ladder`'s `_span`; the torus arm of `ConicDistance::fourth` / `jet`, unless it is the subject of the C2 sampling row (if so, say so).
7. **Stale docs** (review 1 MINOR 5, review 2 F6). Every site both reports cite: `circle_torus.rs`, `ellipse_torus.rs`, `torus_method`, `conic_quadric_method`, `conic_quadric.rs` ll. 77–79, 166 and 344, `conic_distance.rs` l. 114 (after fix 1), `docs/predicate-dimension-audit.md` ll. 614 and 617, and the `work/hone` note citing `circle_walk`.
8. **Weakened rows** (review 1 MINOR 6, review 2 F9).
   - `ellipse_torus.rs:624`: rename it to what it now checks, or restore the check.
   - Rows that pinned `Unsettled::Meter` pin the refusal now expected, by kind.
   - `certified_near_gap` and `the_near_gap_families_certify_by_their_stored_form` judge against the exact oracle, not the kernel's `f64` eval.
   - `conic_oracle::settled` fails on a certified root it cannot place; no vacuous pass.
   - The far-frame graze row pins its refusals' kinds and count.
9. **`RootFault::UnchargedJet` has no row** (review 2 F7; review 1 M9 survived). One row handing a `Read` jet to `certified_subdivision`, or types that make it unrepresentable, whichever is smaller. The mutant removing the guard goes red.
10. **No door row notices an understated fourth-derivative bound** (review 2 F8). One door row per arm where the halved bound changes the door's answer, if the batteries hold one. If none can be found, say so in the body, with what was searched.
11. **Style, taken:**
    - one spelling of δ's value (`value` against `jet(..)[0]`, `step_value` against `step_jet(..)[0]`, and `implicit_residual`'s torus arm if it is the same function);
    - one `hypot`;
    - `fourth: distance.slope_hi()` goes, with `Local`'s two `Option`s becoming one enum that says which arm;
    - `n = 16` tied to `SUBDIVISION_START`.
    - **Do not** share the sixteen-point transform with `exact::Truth`: an oracle does not share the code it checks.

## Not taken (record in the PR body, no code)

- Roots past ε outside the 1 km box (review 1 NOTE 8, review 2 F10).
- The oracle's spurious failure at ε 1e-12 on carriers of radius 1500 (review 1 NOTE 9). Fix it only if a gate row trips it.
- `degree = 2` and an off-orthonormal frame (review 1 NOTE 10).
- A root's parameter differing between two arcs (review 2 F12).
- `steps_the_quartic` (review 2 F13; disclosed and filed).
- The parallel `Surface` enum, and `torus_walk` living in `ellipse_torus.rs` (review 2 F14): leave them unless fix 11 moves them anyway.

## Also run

- Review 1's unfinished slow-set row `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body`, on base and on the fix head.
- Replant both reviews' mutants on the fix head: all red, except any you show equivalent, with the reason.
- Re-run both batteries base against head and restate the counts.
- The local suite: geom-brep, sweep, and the slow rows of the files you edit, at profile ci; clippy with CI's flags; `demos/tour` and `demos/wild` clippy if a public signature changes.

## Report

Push once. Update the PR body: the claims table re-stated with what stands, every deviation named, and the counts. Send me at most 50 lines. Stop first and tell me if the gap-band condition in fix 2 trips.
