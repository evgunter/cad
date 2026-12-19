MERGE ADDENDUM 4 (R2): PR 8408, merge 3 c3e36d6d14 (parents 4321b9f37a and main 6629bfb3b6, base 289bf39827).
## Verdict: APPROVE
The resolution keeps both sides and drops nothing of main's but the two names the unit renamed. 631 of 631 rows pass at ε 1e-9 on c3e36d6d14, the unit's rows and main's new injective rows together.
## Hunks read
- **Conflicts:** `git merge-tree --write-tree --merge-base=289bf39827 4321b9f37a 6629bfb3b6` gives one conflict, `.config/nextest.toml`. Diffing that tree against c3e36d6d14, nextest is the only hand-resolved file.
  - **Cost comments:** both sides kept. Main's old-name `narrow_faces…_or_its_bracket` line becomes the unit's renamed `…_refused_by_tier_3_or_a_distance`. Main's lens-at-one-vertex comments are kept.
  - **default-filter, two hunks:** the unit's four near-run lines and main's bar-tangent-to-a-pipe line are both kept. The unit's narrow-faces and whole-slit-ring lines and main's lens-at-one-vertex sliver line are kept; main's old-name narrow-faces line is dropped.
- **Slow-set check:** every `test(=…)` in main's default-filter is in the merged one except two: `narrow_faces…_tier_3_a_distance_or_its_bracket` and `the_carvetail_fold…_at_its_seam_or_the_pair_budget_and_never_holds`. Those are the unit's renamed rows, and both renamed forms are present. Every unit entry is present. The rest-nested strut and the other main additions are in (merged 3664 entries; main 3628; unit 3658).
- **File set:** `git diff --name-only 6629bfb3b6 c3e36d6d14` equals `git diff --name-only bf4bee2c0d 517f9b717a`, as you found.
## Main's injective.rs change (289bf39827..6629bfb3b6) under the unit's reads
- **It does reach one unit read.** The asks' plane-part reading (`part_gap` → `LocalMemo::part` → `injective::plane_part_corners`) calls `present_plane`. Main changed `present_plane` in 7 hunks, factoring the corner presentation into a `quadrant` closure and adding new corner and horn presentations; `plane_part_corners` itself is untouched.
  - This arm is reached only where placement falls back on a plane face (survivor M7, filed P2), and no unit row moved.
- **Unchanged on the merged tree:** the rest of what the asks read (`Boundary`/`Shared`/`Keyed`, the near-run module, `carrier_distance`, `contain`/`cell_region`, `extent`, `cover/carrier`). Between the bases, main touched only `geom/src/cover/tests*` there.
- **`clearance.rs` hold sites:** identical to 4321b9f37a: the asks' call site through `held.get_or_insert`, `let lower_refusal = held.or(lower_refusal);` (once), and `part_gap`.
- **Verdicts the unit's rows assert:** they see the walk after the asks, so main's walk changes could move them. On this tree none moved (below).
## Rows on c3e36d6d14, ε 1e-9, gate profile: 631 run, 631 passed
- topo, 619 passed:
  - `near_run_bodies` 23 (f64 ×10, Interval ×10, `cap_rows` ×3);
  - `part_distance::rows` 5;
  - `injective::near_run::rows` 1;
  - both hold rows at both scalars, 4;
  - `share_nothing_rows` 5;
  - `narrow_faces_rows` 1;
  - injective `presentation_rows`, `lens_reading_rows`, `tied_rows` and `crease_rows`, 581. That covers all 18 rows main added in `injective.rs` (3 presentation, 15 lens and horn), spot-checked by name.
- geom-brep: `extent::near_run::rows` 11.
## Not done
- **Slow rows left out:** `the_cap_scan_clears…`, `a_wall_whose_foot…` and `the_verdicts_are_the_same…`.
- **Not run:** main's topo::all lens-at-one-vertex sliver rows.
- **Not read line by line:** main's other `injective.rs` hunks, outside `present_plane`.
- **No gates or census:** the lane runs them, and nothing I read called for them. Main's `enclosure_mints` red was left.
- Wall clock about 70 min (21:06–22:17Z), mostly the one-job build (two jobs OOM here). No token figure is shown to me.
