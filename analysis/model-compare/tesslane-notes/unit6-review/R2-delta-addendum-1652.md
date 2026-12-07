PR 8613 delta addendum, head 97479a8958. Nothing MAJOR. Mutants were env-gated and are reverted; the checkout is clean.

**1. F22: closed, with a MINOR. sure, BY-INSPECTION, and the stand-down set measured.**
- Ran `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes` with --no-capture at three ε:
  - ε 1e-6: exactly one stand-down, "ball less a slab at 0.3 turned 3e-1".
  - ε 1e-9 and 1e-12: none.
  - Green at all three.
- **Can it still red on the other eight? Yes.** `moved` compares by name every body that built, so the eight others plus the two slabs that build are all checked. MUT_F1 reds its sibling row, which shows these pins are live.
- **MINOR:** `k_slab` (route_rows.rs:133-155) accepts the escalated `SectorSide`/`curve_face_departure` refusal at any ε, for all three slab bodies. A regression that made all three slabs escalate at default ε would leave the row green, and the stand-down print is discarded on gating jobs. Compare `a_thin_lemons…`'s `lemon()`, which asserts `tol.eps() <= 1e-12` before standing down. The guard should be bounded to the measured cell (1e-6, that one body), or the row should red outside it.

**2. F11 and F12: closed. DEMONSTRATED.**
- `the_one_slit_band` (3 rows) and `the_one_face_ball` (5 rows) are green at ε default, 1e-6 and 1e-12.
- F11 mutant: I widened the "on a row" test in `off_row_meridian_points` by 1e15 (MUT_F11, so every meridian point reads as on a row). `a_revolved_band_meshes_with_its_meridian_points_between_rows` reds at all three ε; the other 7 stay green. The participation assert is live and is the only row reading that count.

**3. F2's nearest-copy half: SKIPPED.** Rebuilding sweep's test binary was measured at 23–27 min here, past your 15-minute bar. The nearest-copy rule's red is still not re-run by me.

**4. F15–F18**
- **F15: checked by a run.**
  - `compare.py base-sweep fixpass-sweep` reproduces fixpass-sweep-compare.txt's table line for line.
  - Its figures match the body: rectangle cylinder fewer 14 and refused-now 3 (shell10_r2 at three scales); chart sphere fewer 1,810 and greater 13; chart cylinder refusal-changed 3.
  - Mesh rectangle sphere refused-now 19 = mesh7r1 seamed 18 + the strutted cap 1, which matches the body.
  - **NOTE, sure:** the strict join keys on the test name, so every ported or renamed row is one-sided and compared to nothing. The base-only keys include:
    - curved::tests' ported fixtures: 4,422 + 390 + 216 + 162 + 18 keys;
    - the_one_slit_band's renamed row: 132;
    - d9: 12 + 12;
    - mesh11 and the route_rows renames.
  - So the rows that moved house carry no count comparison in this census. The d9 slit-complement "refused now" the body lists does not appear in the table's refused-now column (mesh rectangle cylinder shows 0), because it is base-only. The body discloses one-sided keys as a class, but not that this is exactly the ported set.
- **F16: checked by a read and the F3 row.** The whole lemon's 16 triangles = nu 8 × one row × 2, consistent with "nu 8 (whole), floor row". The wedge's nu = 5 was not run.
- **F17: read.** The row `work/tesslane/the-chart-lane-costs-a-doubly-curved-face-more-than-the-retired-lane.md` exists. Its direction agrees with my earlier timing (revolve probe +10–15%; lemon and ball the dearer kinds).
- **F18: read against the census.** The strutted cap's base at-rest reading is ok/no/no (closure fails), consistent with "invalid at rest, loop open where the strut meets the cap". I did not re-run its tiers.

**5. F13, F20, F21: closed by read.**
- **F13:** the gate subject now reads "the chart lane call of the identified-vertex fan census".
- **F20:** no "trimmed lane" remains in crates/mesh. The remaining hits (sweep `split_edge_fitted_rows.rs:415/439`, `m8_4_intersection_iso.rs:652-666`) are props' quadrature lane (`measure_unvalidated` / `mass_properties`), correctly kept.
- **F21:** in nextest.toml, the whole frustum is re-noted at 0.72 s and stays slow (≥0.25 s), the K stream row leaves the slow set, and the three sweep rows' notes carry the six-pass times.

Still unread: the A/B/C/W items, F14's README text, the render, and anything needing the sweep build.
