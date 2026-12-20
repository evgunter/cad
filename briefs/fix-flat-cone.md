# Fix pass: PR 9652, the flat cone (`embed/flat-cone-routed`)

**You are an implementer lane of the EMBED program** in `evgunter/cad`. The orchestrator is `session_018u3gVFQSECnnYvnvggrF2a`. Read first, in full:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding);
- `memories/refusal-text-is-not-cause.md` and `memories/output-stability-as-justification.md`.

Work on `embed/flat-cone-routed` (PR 9652, head d74ad080b3). You are a fresh lane: the unit's author has moved on to the moving-corner unit. Read in full:
- the PR's body (`gh api repos/evgunter/cad/pulls/9652 --jq .body`);
- its diff against its merge base `b33772d2e6`;
- the two reviews, on `analysis/second-reviewer/embed-flat-cone` under `analysis/second-reviewer/embed/PR-flat-cone/` as `R1-report.md` and `R2-report.md`.

The reviewers' probe branches are `embed/flat-cone-review-eb4fbd` (R1, tip fd07974e73) and `embed/flat-cone-review-84a005` (R2, f931853622). Their probes and env-switched mutants are there to reuse.

Open no PR. Push to `embed/flat-cone-routed`. Name no model in commits, and add no `Co-Authored-By` trailer.

Both reviews are APPROVE-WITH-FIXES with no MAJOR, and `jet_along` held every probe. This is the adjudicated list.

## 0. Main first
Merge `origin/main` into the branch. PR 9104 removed `map_scalar`. This branch adds four calls:
- three in `crates/geom/src/surfaces/along.rs` (`.map_scalar(geom_core::lift::Stated(&iv))`) → `geom_core::scalar_map::MapScalar::walked(&x, &geom_core::lift::Stated(&iv))`, as main's `geom-core/src/arc.rs:187` does;
- one in `crates/sweep/tests/self_intersection_proves_injectivity.rs` (`.map_scalar(T::from_f64)`) → `Included::included(&x)` where the target is an inclusion target, else `walked` with `Stated(T::from_f64)`. Check its sense.

## 1. Pins (each red under its mutant; name the row)
1. **The framed centred meet in `rates_on`** (inj.rs ≈18552–18557) is unpinned: `no_meet`/`framedonly` survives every row both reviewers ran. Decide by measurement. Run the topo and sweep fast sets, the tour walk and the slow rows under the mutant, and compare verdicts and splits.
   - If some body or row reads tighter with the meet, pin that row.
   - If nothing does, remove the meet and its second `jet_along` call.
   - Report which, with the numbers.
2. **The routed sites.** With `jet_along` disabled (R1's `world` mutant), only `plane_side` and the slow flat-cone row go red. `curving`, `cornered`, `Zero::Corner`, `tied_read` and `monotone` reverting to the world reading are caught by nothing. Add rows that tell framed from world at each, with n not parallel to the axis, so they also see a rate's sign. Each must go red under `world`.
3. **A body row that kills the leg-sign and cos/sin mutants.** The flat-cone witness and `a_turned_carrier_read_along_its_axis_is_tight…` are both n ∥ axis, so they are blind to every rate-corrupting mutant. Adopt one reviewer body as a fast row if it fits the 0.25 s bar, else as a slow row:
   - R2's `review_tipped_half_revolutions`, untipped: a half cone, half torus and half ball, revolved π;
   - or R1's `reviewer_probe_a_quarter_tube_and_a_ball_cap_hold_as_built_and_turned` (1.9 s).
   It must be red under `leg` and `cossin`.
4. **The meridian row** (inj.rs ≈50524) no longer pins `on_side`'s closed form: `onside` survives it. Either make it pin that (red under `onside`), or rename it to what it now pins. `onside` reddens three rows: `posed_rows::a_cone_crossing_a_posed_sphere_face_past_its_circle_is_not_certified`, `posed_rows::a_sphere_face_beside_a_circle_its_row_reads_by_enclosure_is_read_in_its_pose`, and `tied_rows::a_cylinder_tangent_to_a_torus_along_its_equator…`. That measurement answers the filed row's open question (item 3.1).
5. `clearance.rs` ≈14063: `ask(1.5)` asserts `Some(Ok(_))`. Assert Positive, the truth both reviewers sampled.
6. The fuzz's slack (`along.rs` ≈246) is an absolute 1e-12. Check with zero slack: interval disjointness against `Surface::<Interval>::jet`·n, as both reviewers' probes did and passed.
7. `along.rs`'s rows are `gated_to!["crates/geom/src/curves/boxes.rs"]` only. Add `surfaces.rs`, `azimuth.rs` and `frame.rs`, the files whose closed forms they restate.
8. The rows that assert the world jet's looseness (`boxed.hi() − boxed.lo() > 0.1`, "Red too if … read in world coordinates"). Restate them as pins of the framed reading's tightness, not of the world reading's looseness, so they don't go red the day the world jet tightens.

## 2. One spelling, and cost
1. **The framed-or-world fork** is hand-written five times in four shapes: `rates_on`, `curving` 1987, `cornered` 2036, the corner sine 19456 and `monotone` 23075. Make it one named door that every site calls.
2. Keep `JetAlong`'s names through the topo door. No positional `[Interval; 5]` read by slice pattern.
3. **The Affine chain rule** for Φ_xx/Φ_xy/Φ_yy is spelled three times: `jet_on`, `along_twice_on` and `Presented::jet_along`. Make it one, or tie the copies with a row that goes red under R2's `transpose` mutant at every copy.
4. `curving` and `cornered` compute the world second derivatives and discard them on the framed path. Stop computing them there.
5. **Cost.** The framed jet is recomputed, trig included, at every call: twice per `rates_on`, then again by `curving`, `cornered`, `tied_read` and the corner arm on the same rectangle. Cache it per presentation and rectangle as `Presented::Cache` does the world jet, or measure and state why not.
   - Then re-time the tour's slowed bodies (lily_sepal_a/b/c, twisted_loft, twisted_duct_shadow_y) at base and head, release, alone.
   - R2 measured +6% over 48 bodies, against the body's +38% on lily_sepal.

## 3. Rows, docs and the body
1. The filed row (`the-framed-centred-form-may-subsume-…`):
   - give it a `priority` and a `cost` (work/README.md: "two implementations of one underlying logic" is P1's example; P4 if it is only cleanup, so say which and why);
   - correct "the row still pins on_side";
   - record the `onside` measurement (three rows need the closed form).
2. **The rates row's title** ("…a linear separator's rates no longer do") overclaims: on a spline chart they still depend on pose. Retitle it to analytic charts.
3. **Stale prose.** For each of these, say what is true now:
   - inj.rs 18772 "Red with the centred form off";
   - 18805 "with the centred form off, the apex control is not signed";
   - `on_side`'s doc ≈18973 (the centred form's error growing with the side's length squared);
   - `Psi::rate`'s doc ≈18291;
   - `tied_read`'s doc ≈2612: the rate now comes from `rate_on`, and `f` survives only as a norm divisor;
   - `sign_on`'s divisors `|Φ_w|`/`|Φ_xy|`, which are world and keep the sine's magnitude pose-dependent;
   - `rates_on`'s two-paragraph doc;
   - inj.rs 1563–1566-style comments that no longer hold, if any.
4. **`along.rs`'s doc:**
   - say that each arm is `Surface::jet`/`revolved_jet` with the legs dotted, and give the per-kind f and g;
   - say why a product of separately enclosed ranges encloses;
   - say that "a rigid invariant" holds to rounding;
   - say that the sphere is `revolved(0, r)` here, though `Surface::jet` keeps it apart;
   - say what the spindle's apexes do (reach 0);
   - say that the harmonic is re-minted by `from_bounds`, so only the certified cut is carried, not a `Def`/`Dac` decoration.
5. The rates row proposed routing through the cover (`Arc::harmonic_along`, `support_over`). This PR built `jet_along` beside it instead. Add one sentence to the row saying the route changed and why.
6. **The PR body.** Write a report I can turn into the body. It must say:
   - the leg-sign mutant is killed by 12–14 topo/sweep fast rows, plus the new body row;
   - the framed reading replaces the world reading on an analytic chart and is not met with it;
   - `tied_read` and `plane_side` on a C¹ spline now meet the world centred form;
   - the tour numbers from 2.5.

## Not taken
- The `(f64, f64)` cell vocabulary and `JetAlong` as `pub`: leave them, or state the convention in one line.
- The sweep witness sits in the slow set: fine.
- The ball and torus crossings are refused without a witness: a known gap, not this unit's.

## Then
Run:
- the slow-set filter for the diff;
- geom's, topo's and sweep's fast sets against the base, comparing failures by name;
- new rows' times alone (0.25 s for a fast row);
- fmt, clippy `-D warnings`, `scripts/run-gates.sh` and `python3 scripts/work.py lint`.

Report as a fix pass: each item → what you did (file:line, row names), the mutants red by name, the timings and the head sha. Use send_message to the orchestrator, starting "9652 FIX PASS". Then end your turn.

How to run: one `CARGO_TARGET_DIR` outside the checkout; long runs `setsid`-detached and polled; one heavy build at a time; sweep at `CARGO_BUILD_JOBS=3`.
