## No run gates a cell's certificate (part one: the first-order arms)

Ev on PR 8452 (`docs/DESIGN.md` `[topology.tiers]`): "A certified pair of cells is proved to meet only on what the cells share: no length gates that proof, and it answers for no part of a boundary." The two asks that stand in for the lever (each boundary part's distance to the other face; a face with no such part) are on `embed/near-run` (PR 8408), and this branch is stacked on it. Part one takes the run out of the two first-order arms. The second-order reads (`second_order_edge`, the pencil), the tie's arm and the five-more widths wait for the designers' fork; tier 3's kept runs stay until it is answered (part two).

### What the certificate reads after, per site (`crates/topo/src/injective.rs`, `first_order`)

- **a) The carrier arm** (one face's carrier `ψ`, the other face presented). Before: each piece of the other face was signed by `sign_on`, and a piece leaving `ψ` across a zero side had to pass `parts([rate], ψ, extent_of(..))`: its sine × `|∇ψ|` × the lesser kept run, past the band. After: each piece is signed and nothing else. It is `Departs::Clear` (its separator value decided at the band, a distance) or `Departs::At` (its sine decided one strict sign by `departing`, under `Band::enclosure_sign`); the turn is still held to tier 3's crease (`held_to_turns`).
- **b) The planes through the shared cell and the shared edge's graph** (`apart`, and the one-shared-vertex arm that reuses it). Before: two faces on opposite sides, where both left the separator across zero sides, also had to pass `parts([ra, rb], ψ, extent_of(..))`. After: opposite sides suffice.

**Why that is the whole of "meets only on what the cells share".** `ψ` vanishes on the shared cell (a carrier on its own face; a plane or graph through the shared edge or vertex). Each presented piece lies in `ψ ≥ 0` or `ψ ≤ 0` and is zero only on its zero set, which lies on the shared cell; the presentations cover each face's part of its cell up to the module's ε concessions (now stated on `sign_on`). So a point of both faces has `ψ = 0` on both, which puts it on the shared cell. The run never entered that argument: the product `sine × run > band` answered whether the faces stand within the band of each other off what they share, or whether an ε move turns one face through the other, and both are now the asks' (`clearance::part_distance`), read before the walk. At a point scalar the side is the side of the body as stored; a body a rounding from the other side is the asks' to refuse.

Also changed: `parts` is now read only at the tie's arm, and its doc says so. The carrier-concession paragraph moved onto `sign_on`. `departing`'s "Why no band" now cites the ruling. The predicate-dimension audit rows for `self_intersection_departure` and `self_intersection_departure_side` are re-worded to match.

No merge before PR 8521 and PR 8533 are answered.

### Rows

- **New**, in `near_run_bodies::{at_f64,at_interval}::rows::no_lever` (near-run's fixtures, reused, not copied):
  - `a_narrow_arm_in_the_band_is_refused_by_the_asks_by_name`: the L and the notch in band, every pose. `S, P` is refused as `Sliver { near: Some(part) }` with the gap under the band, and the body is never `Embedded`.
  - `an_edge_from_the_shared_vertex_within_the_band_is_refused_by_the_asks_by_name`: the taper in band, every pose. `S`'s edge from `P0`, a vertex of the shared edge, lies within the band of `P`, and the body is refused by `S4`'s distance to `P`, by name. **This row took the case the cell row below no longer refuses**, an edge that meets what the two share and lies within the band of the other face.
  - The in-band tongue stays near-run's `a_part_within_the_band_of_the_other_face_refuses_by_name`.
- **Rewritten to the ruling** (each pinned the lever on presentation fixtures, and is now the detector for a run that gates the certificate again):
  - `a_fold_certifies_by_its_side_at_any_opening` (renamed)
  - `a_crease_under_the_carrier_and_under_the_bisecting_plane_decides_alike`
  - `a_flat_strip_inside_the_band_of_its_plate_is_certified_on_its_side` (renamed)
  - `an_eared_strip_in_band_reads_its_ears_run`
  - `the_carrier_arm_reads_each_piece_of_a_two_piece_corner`
  - `a_thin_wedge_on_a_convex_corners_edge_is_certified_from_the_rays_sine`
  - `a_partner_on_one_edge_crossing_the_other_piece_is_never_parted`: `end = 180.0` moves from never-parted to pinned parted (the cell rows read at `Interval`). That face's `-x` edge is stored `sin π ≈ 1.2e-16` above the line, so the half-plane meets it only at the vertex. Its body form is the taper row above.

### Mutants (built; tree diffed clean after each)

- **Asks off, lever off** (`part_distance::ask` returns `None`): every `no_lever` row is red by name at both scalars: "the L, as built: S, P refuse a part in the band by name: Embedded" and "the taper, as built: … Embedded". On 2a2c0255a1, 13 of 16 `near_run_bodies` runs went red the same way: the L, the notch, the taper and the revolved notch in band read `Embedded`, and the tongue read `Budget { Depth 40 }`.
- **Lever back** (sites a and b restored): in `topo --lib` (injective, near_run_bodies, clearance, rest_facts, wedge_reach; 531 rows), exactly the six rewritten cell rows go red; no body row moves. In the sweep set below, the same failures and messages as near-run's head, and the receipts are near-run's head's to the line.

### Verdicts

Gate profile (libs opt 1, LTO off), ε default. Sweep `all` filtered to `self_intersection_proves_injectivity` and twelve files around the second-order arm, ties and cusps (270 rows since near-run added one). Tour walk: release, ε 1e-9.

- **Against near-run's head, part one moves no verdict.**
  - On f0620b0dd1 against 2a2c0255a1: the same 41 sweep failures with identical messages, and the tour at 76 of 85 on both, every verdict line identical.
  - With the lever put back, the sweep's receipts are near-run's to the line.
  - Receipts move on `Embedded` bodies only. On the sweep, one row's splits fall from about 1,100 to about 100. On the tour, all with fewer splits: diefillet 784→728, diecomposed 7723→7667, hollowring 1310→1006, hollowtorus 1314→954, projectbox 2424→2160, cutaway_below 1974→1842.
- **On the merged head** (966048e69c merged in):
  - Sweep: 258 pass / 12 fail. Three are the main-reds already filed. The other nine:
    - `a_band_across_a_rods_seam_is_embedded_in_every_pose` (`Budget { RunCuts }`);
    - `a_lens_of_two_spheres_holds_at_both_scalars_read_in_its_poses`;
    - six rows that pin a crossing or `Violated` and now read the asks' `Sliver` first: the closed spine, three flaps through, the carvetail fold and loft;
    - near-run's new shallow-arch row, which panics building its fixture.
    All nine are near-run's, reported to the orchestrator.
  - Tour: 82 of 85, as on main; the three benches cross.

- `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root` (asked for because of EMBEDCHART's PR 8558): passes in about 0.1 s (gate profile) on the base (near-run 966048e69c's `injective.rs`), on this head, and under the PR 8533 probe's S0, S1 and S2. It logs no end or tie read. PR 8558's gap rows are not on this base: **merge checklist**, whichever of PR 8558 and this unit lands second re-runs them.

### The rows of the unit's measure-first, and what part one does to each

- `a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`: waits for part two (tier 3's kept runs remain for the second-order reads); its ruling 1 is superseded by PR 8452, and ruling 2 is a property of the asks.
- `five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep`: untouched; with the fork (the five-more widths).
- `one-run-per-pair-is-levered-at-the-least-sine-in-a-cell`: closes for the first-order arms here (no run × sine product is read there); the second-order reads wait for part two.
- `a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3`: waits for part two (the raise feeds `extent_of`, still read by c and d). The asks' wholeness reader (`a_point_clear_of`) does not reuse `spanned`.
- `no-negative-body-row-reaches-a-run-read-twice-too-long`: closes for the first-order arms; the run no longer reaches them. The obligation is the asks' (their ×2 band mutant).
- `the-angle-between-two-faces-at-a-vertex-shared-alone-is-not-stated` (near-run): closes for the certificate, which reads no angle's magnitude across a vertex shared alone now (sides only).
- `a-pieced-locus-at-interval-reads-the-whole-net-where-its-halvings-round`: waits for part two (the locus goes with the kept runs); the class re-homes to the asks (near-run's `halved` in `extent.rs`).
- `a-face-past-a-clamped-splines-domain-end-reads-its-distance-to-the-curves-end`: waits for part two.
- `the-near-run-reads-from-the-shared-edges-own-span-where-the-far-run-reads-its-whole-carrier`, its far-run half: waits for part two.

### Shared ground

`injective.rs` is shared with EMBEDCORNER (`embed/joint-lift`, `embed/one-unread-corner`): this branch edits `first_order`'s two arms, `departing`, `parts`, `sign_on`'s doc, and seven rows in `margin_reach_rows` / `presentation_rows`. `embed/wedge-clears` (PR 8359) routes pairs sharing an edge to `strip`, which goes through `certify_pair_in` and so reads the side alone here too; with the gate off on its head, the control tongue's B,F, B,G, A,F and F,G pairs certify, and its A,G pair still refuses (traced: `present_plane`'s corner reads on the needle triangle G, not the lever).

Review tier: dual, letter H.


---
_Generated by [Claude Code](https://claude.ai/code)_
