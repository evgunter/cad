# Fix list: check 6 reads spline faces (PR 9650), after its review

You are the implementer of PR 9650 (`boxfinish/spline-sense-gate`). The reviews read the frozen head `76def5740f`; your head is `bd731eade1` (your merge of main and the three single-wall rows). Two reviews are in, both APPROVE-WITH-FIXES with no MAJOR, and both found no honest body refused. This is the ONE list to act on; it is the orchestrator's adjudication of both. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else**, merge main into your branch (PR 9610 has landed, and PR 9104, the two doors, is landing: it removes `MapScalar::crossed_to` and seals bracket reads, so expect a port), then merge both review branches:
- `boxfinish/review-spline-sense-gate-1` @ `6853c3c22a`: topo `spline_trim_area_rows.rs` (`spline_trim::area_rows`, nine rows, one `#[ignore]`d and red at the head: the thin rational triangle), and two sweep rows (`offc_r1_probes::a_curved_approx_wall_with_its_bit_flipped_is_refused_by_name`, `spline_subtract_intersect_census::one_walls_flipped_bit_turns_its_four_creases_and_no_other_edge`).
- `boxfinish/review-spline-sense-gate-2` @ `530f90fe68`: topo `spline_trim::chart_side_rows` (four rows) and sweep `a_lone_flipped_spline_face_is_refused_at_it` (two rows, one added to the slow filter). These copies were not recompiled after rustfmt; fix what does not build.

Keep every row; fold duplicates (both wrote a counterclockwise/reverse row, both a four-creases row, and your `bd731eade1` rows may overlap the census ones) into one each, keeping the stronger. A review row that a fix below turns red is the point of the row: change the code, not the row, unless the row asserted what the fix rightly changes, and then say so.

## Must-fix

1. **Decide the side through the siblings' metered predicate, not a raw sign.** `signed_area_sign` decides by `total.lo() > 0.0` / `total.hi() < 0.0` on a chart-unit area, with no band. Your brief said to compare the ±1s "as the other arms do", and both sibling arms decide this question through a named predicate metered to a length (mean width `2A/P`) against the band, with `Zero` exempt: the planar arm through `loop_winding`'s `bool_ring_run_winding` (validate.rs ~9167), the cylinder/torus arm through `mean_width_side("props_chart_area_side")` (`geom-brep/src/props/curved.rs` ~1975). DESIGN `[verdicts]` forbids deciding a sign inside the band.
   - One review DEMONSTRATED the cost: the triangle through the origin and homogeneous nodes `[F45, F44, 83]`, `[F44, F43, 91]` has exact area `+1/15106` and reads `Ok(Negative)` at `f64` (one in 28,170 such triangles read).
   - Also: `[simple.conditioned]` treats `f64` values as real numbers and charges no rounding, so "at `f64` the sign is the stored data's, rounding paid" is false as written (the nodes' `c / w`, the Bézier cuts and the de Casteljau midpoints are rounded and unpaid) and is not the house rule either.
   - Fix: the spline arm's side goes through the same metered predicate the siblings use (one predicate; do not add a third spelling of it), `Zero` exempt; `f64` reads its nodes as real numbers. Remove "rounding paid" and "no band and no ε enter, so tightening ε cannot flip a verdict" from the doc and the body. (The review brief named that ε criterion. It was the orchestrator's error, not yours.)
   - The thin triangle's row is un-ignored and asserts the arm never reads a side the nodes do not have (here: `Zero`, exempt). Add a row where a spline face thinner than ε is exempt where it used to read a definite side.
   - Re-take the corpus measurement: no honest body refused, and how many faces moved from read to exempt.
2. **Every arm under a row.** No row of the PR reached the lune term, the halving loop, `AREA_PIECES`, a ring, a rational piece or an `Approx` face; every face its rows read was 4 pieces, 1 loop, degree 1. After the merge, run these mutants and report a table (mutant → the rows red under it):
   - lune dropped; lune halved; no halving (cap = 1); rings dropped; rings doubled; `Approx` skipped; `Unread` read as disagree; convention flipped; and, after item 1, the band ignored (a raw sign again).

   Every mutant must be red under some row, or the body says why it cannot be on valid data. Both reviewers argue two such cases, and you may adopt the arguments, stated:
   - the halved lune is unseeable because the bound has at least 2× slack (`⌈n/2⌉·box` against a lune at most half the box for `n = 2`);
   - an honest ring lies inside its outer loop, so it cannot change the outer loop's sign.

## Fixes

3. **The ratified README sentence.** `crates/topo/README.md:892-896`:
   - "on an embedded shell whose faces agree so every aimed ray reads one side, and a shell that crosses itself…" has no main verb, and line 895 is unwrapped.
   - "reads each face's sense bit" overstates, since exempt faces exist.

   The sentence came through Ev's PR 6592 (`d0fc180f2a`). The added premise is a re-wording that follows the code, which may land with the change, so keep it, but it must parse and name the exemption. In the body, say what moved in that sentence and why it is not a new decision, citing its provenance.
4. **`CurvedSenseInverted`'s exemption list is the code's list.** `validate.rs` ~1666-1674 misses:
   - a pending face (`SplineTrimGap::Placeholder`);
   - a chart decided closed that states no period or another (`Periods`, distinct from `Moved`);
   - an outer loop with no row (`NoClosedLift` by an empty lift);
   - a non-positive weight, which reads `Chain(NoBox)`.

   Make the doc list what `chart_side`'s `# Errors` lists, and keep the two in step (one cites the other).
5. **The residue gets a file, and three sentences stop saying otherwise.**
   - File a row for the exemption residue on the slate whose ground it is. Its practically large class: a wrong-sense spline wall whose loops wind a closed channel (any seamless closed wall, e.g. a periodic tube between two rims) still passes check 6, and check 10 only by which ray reads first. Also name rows unstored at a dual scalar with fitted rows, and `Undecided`.
   - Then correct three sentences:
     - the closed row's "which that row lists";
     - "Every face kind now has its sense read against its traversal" (the planar arm's `all_lines` row, `work/restfront/check-6-planar-arm-skips-ellipse-and-nurbs-loops.md`, is open);
     - `side_reader.rs` ~758-762's "the premise's one gap", since the planar arm has its own unread residue (validate.rs ~9207-9212: a planar loop with an enclosure-only edge at a scalar that does not certify, `LoopRoleInverted`'s).
6. **Stale pointers.**
   - The claimed row cites the dead test name `…_a_flip_is_invisible_below` (body line 19).
   - The row's old RESTFRONT home is still cited in `work/meta/m6-carried-items-register.md:25` and `work/verdict/m6-sense-gate-recorded-residuals.md:227`.
   - IMPORTGATE's dated note says the row's arc-bounded-cap bullet "is as the row says"; that bullet has been false since ATREST-4/13.
7. **The body's unread causes.**
   - The two `Approx` faces in `r1_lane0_e2e::the_interval_seam_refuses_at_every_public_door` log `Unlifted`, not `NoClosedLift`.
   - A third unread `Approx` face is missing from the body: `offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal` (`Unlifted`).
   - The fast census rows are in `bd731eade1`, not the frozen head; say which head each claim is about.
8. **One home for "a loop's signed chart area, refined to a sign".** `topo/src/loop_winding.rs` is the declared one home for the planar case ("One home is what keeps them from answering about different carrier sets, by different claims, or by different arithmetic"), with its own ladder (`ENCLOSURE_PIECES`) and lune bound. `chart_side` is a further spelling, and so are two uncertified flux-lane readers in `geom-brep`: `props/quad/trimmed.rs` `polygon_winding` (~2487) with `lune_area` (~563), and `quad_lane.rs`'s `Turn` (~1477).
   - Put the spline arm's area reader through `loop_winding`'s home where it can go, which likely also gives you item 1's predicate. If it cannot without rewriting that home, say at the site why, and file a P2 row naming the spellings for one home.
   - Either way, correct "the form the spline flux lane integrates", which is said three times: the lane's sign is an uncertified `f64` shoelace and it refuses any ring on a spline face (`props.rs` ~6453 `RingOnCurvedFace`).
   - Say in the body whether the reader still belongs in `spline_trim.rs`, which is about a point against a trim.
9. **Stale prose.**
   - `validate.rs` ~1575 and ~7138, and `injective.rs` ~706, still say "the analytic curved kinds".
   - `validate.rs` ~1627's "no new margin: the derived side reuses the flux lanes' already-length-metered named decides" is true again after item 1; check it says so.
   - `work/tesslie/planar-mesher-posture-rests-on-a-refusal-check-6-does-not-make.md:64`.
   - `spline_trim.rs`'s module doc says "Three doors read it", and `README.md:58`'s home row omits the fourth.
   - The `m5_s10` rows are still named "…at_every_planar_cap_arcs_included" and "…is_refused_at_its_caps" though they now assert the walls.
   - `every_subset…` says "and by no other face" but `sense_refused` filters `CurvedSenseInverted` only.
   - The check-4 comment at validate.rs ~9093-9097 states a measured fact; point it at the row that now pins it.
10. **Complete the sweep list.**
    - Check 9's off-plane arm skips every spline face (`one_region.rs` ~82; the `geom::` prefix defeated your pattern). It is tracked by `work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`.
    - No gate checks a ring's nesting or winding on a spline face, where the analytic siblings refuse `RingWoundWithFace`.
    - The chart-singularity arm passes silently where `place_on_boundary` errs `Unread` (validate.rs ~9712).

    Name all three in the body's list. File what is not filed.
11. **No `unreachable!` for a non-spline surface.** `chart_side` and `topo::test_support::spline_chart_side` (`lib.rs` ~405) panic on a non-spline face, and the helper's doc promises "else why not, as text". Take a spline-only type or return a typed refusal. Nothing calls the helper: use it or remove it.
12. **`kernel_sidecar_fields_match_live_kernel`** is red at the frozen head on five fixtures (`cut_cylinder`, `boss_union`, `loft_prism`, `nonuniform_loft`, `swept_elbow`: last-digit volumes and pads). The arm's 24 spline reads there all agree. Run it on the merge base: if it is main's, say so in the body; if not, it is this PR's.
13. **The band's entry through periods.** `chart_side` takes `band` and used it only in `ChartPeriods::of` (whether a net is closed). After item 1 it also meters the side. Say in the doc what each use decides.

## Left as notes (no change asked)

- Halving is uniform, not adaptive.
- The exemption's cause is typed and then dropped at `if let Ok`: "listed" in your brief meant the class is listed (item 4), not a runtime record.
- `orientation_refused` carries spline faces into `region_errors`' skip list (validate.rs ~10087). That is harmless while that arm skips splines; add a line at the site if you agree.

## How to finish

- Push as you go. Mark nothing as done that a row does not show.
- Report ONE message to the orchestrator (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - each item's disposition;
  - the mutant table (item 2);
  - the corpus re-take (item 1);
  - the rows filed;
  - the new head and its hosted run, at step level.
- Then hold: the review delta read runs on that head.
- First, within ten minutes: one line with your estimate.
