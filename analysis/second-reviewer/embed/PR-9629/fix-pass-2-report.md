PR 9629 fix pass 2 (briefs/fix-share-nothing-2.md): done. Head 3dcb562595 on embed/share-nothing-parts (pushed, verified on the remote).

ITEMS
1 M1: `bounded_side_loops` (cover.rs) now takes the shoelace about the loop's first corner rather than the chart's origin. `piece_slack` also translates each curved piece to its start before `chart_box`. This is the f64 re-posing; no rounding pads (the bare-rounding gate forbids them).
   - Row: `clearance::cylinder_window_rows::a_thin_wall_far_up_the_axis_lies_in_its_window`, 0.05 s, fast set.
   - Walls: r 50, v at 100 and 990, span scaled with ε (30ε rad × 100ε), tilt 0 and 0.3, revert both ways, f64 and Interval.
   - It asserts that the bounded side holds every point in a narrow window, and that the complement takes the whole turn.
   - Red on f05ff0a342's cover.rs: "f64 r 50 u (3.0, 3.00000003) v (100.0, 100.0000001) tilt 0 complement false revert true: the window is the loop's span, not the turn: (-5e-324, 6.28…)". Before the narrow-window assert was added, it went red on the complement instead: "…complement true…: the complement takes the whole turn: (2.9999999999999996, 3.0000000300000003)".
   - Green at head at ε default, 1e-6, 1e-9 and 1e-12.
   - Torus/sphere: a one-loop complement face reaches the same shoelace, which is now centred, so the far-from-origin exposure is gone there too. By the reviewer's m1, no curved harmonic image is minted off the cylinder/cone, so their loops are straight chords with zero slack.
2 Slack rounding to 0: closed differently from asked. The products now scale with the piece, not with its distance from the origin (centre plus per-piece translation). The gate refuses an outward pad outside geom-core [simple.conditioned].
   - Row: `cover::curved_piece_slack_rows::a_harmonic_pieces_area_from_its_chord_is_within_its_slack`, 0.014 s.
   - It holds 8 pieces asserting 0 < area ≤ slack. Among them are the far-short piece at (3, 1e5) over 1e-6 and the tightest fuzz piece (ratio 0.529).
3 Sense both ways: the thin-wall row carries a bounded face with sense against and a complement with sense along (revert × face-sense flip). alongtrust and againstnone are both red on that fast row (table).
4 Slack, box and piece-count pins:
   - halfslack (curved_piece_slack × ½) is red on the slack row.
   - noslack and the decision's factor 2 survive. Catching them needs a loop whose chord polygon's area has the opposite sign to the true area: a face between two near-coincident curved rims. No fixture builds one.
   - endsbox acts inside `step_corners`, which the bound row cannot see, so it is not pinned.
   - PIECES is pinned by the deep-rim wall: canonical 0.7, us (-3,3), vs (-0.3,2.7), tilt 2. It decides at 16 pieces and is undecided at 4 and 2, so MUT_PIECES=2 and 4 go red on the holds row. The PIECES doc says so.
5 Two readings: not unified. Filed work/quad/the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign.md (P1, cost H). Why:
   (a) The lane needs `AtRestPolicy::quad_lane()`. `window_of` is bound only on Certifies+CertifiedBounds and `bounded_chart_window`/`chart_boundary` only on Decide, so the bound would spread to every window caller.
   (b) `cylinder_material_sign` refuses ellipse rims (NotIsoRectangle), and ellipse rims are exactly this case.
   (c) The postures differ: band with exempt-on-refusal, against band-free with undecided → whole turn.
   (d) The lane refuses the torus.
   The row names the one-home design.
6 PR-body facts, for you to edit in:
   - m1: the scope claim moves nothing; only the cylinder and cone mint curved harmonic images.
   - m5: drop "the rule reads no arithmetic". It reads a signed chart area with per-piece slack.
   - Add the centring and per-piece translation as the f64 re-posing. The readers of PIECES are `bounded_side_loops` and `chart_boundary`.
7 m4: the Interval brick row `band_turn_overrun_fillet_model::a_brick_across_the_fillet_cylinder_by_its_ruling_crosses_at_interval_and_one_past_its_trim_is_clear` is in the ci slow set.
8 Spindle row: rebanded P3 → P4 with a note: a latent refusal, not unsoundness.
9 Style:
   - Done:
     - one `piece_cut`, shared by `step_corners` and `chart_boundary`;
     - slack returned from `step_corners` and summed in the fold, not accumulated as a side effect;
     - the harmonic match folded into `step_corners` (straight / curved / None);
     - `b`/`bb` renamed;
     - slack doc's last step stated (box convex, so it holds the chord; the chord adds at most the variation);
     - 120-col line reflowed (one older long line, ~2438, predates the PR and was left);
     - third `const TURN` → `crate::injective::TURN`;
     - type alias for clippy.
   - Kept, with reasons:
     - the case macro: a generic fn needs a compound bound that the bounds gate refuses, and the doc says so;
     - `bottom`: an independent oracle, spelled from the fixture's statement (doc says so);
     - `named` by Debug substring in the sweep test: not touched this pass.

MUTANT TABLE (red rows; fast rows in bold)
trust: complement, crossing-walls
straight: holds, sweep re-baselined witness
nosense: holds, complement
cuthi: **thin-wall**, holds
cutlo: **thin-wall**, holds
quarterslack: **slack**
halfslack: **slack**
PIECES=2: holds
PIECES=4: holds
againstnone: **thin-wall** (rerun at head)
alongtrust: **thin-wall** (rerun at head), complement, crossing-walls
origin (= centred reverted): **thin-wall** (rerun at head), complement
notranslate: **slack**
noslack: survives (reason in item 4)
alongonly: survives
endsbox: survives (reason in item 4)
norounding: moot (no pads)
factor-2→1: survives (reason in item 4)
centred (the fix): all green.
Rows not marked "rerun at head" were measured earlier this pass, on the pad version, with the same rows.

ROWS FILED
- quad P1 above (new).
- Spindle row rebanded P4.

VERIFICATION AT HEAD
- fmt ok; clippy (`--workspace --exclude viewer --all-targets --all-features -D warnings`) 0; `scripts/run-gates.sh` 0; work.py lint ok.
- topo ci profile `clearance::|cover::`: 142/142.
- The new rows plus `walls_read_through_a_motion_are_parted_as_built_in_place`: 5/5.
- sweep `band_turn_overrun_fillet_model`: 8/8.
- The window rows are green at ε 1e-6, 1e-9 and 1e-12.
- Timings alone:
  - holds: 0.22–0.26 s;
  - complement: 0.20–0.29 s;
  - thin-wall: 0.05 s;
  - slack: 0.014 s.
- The two broad rows went into the ci slow set (their docs say so); the thin-wall row is their fast witness.
- The last full topo fast run (before the final row moves) had 2 reds, both main's side_reader tilted_cap rows (PR 9632), not this diff.

Nothing running. Standing by.
