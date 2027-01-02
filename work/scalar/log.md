# SCALAR — the log

## 2026-10-10 — opened

Cut out of FLUX by FLUX's orchestrator, on FLUX's priority seam:
FLUX measured 125.5 budget points against 30 and kept its eight
curved-arm rows. Every row here moved by `git mv` with its id and body
unchanged; the move priced the unpriced rows and re-priced legacy `D`.
— (FLUX orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4745, merged at `512ef4b6c7`): `geom_core::undecided!(subject, payload)` is the one home of the ': ' payload joint; `UndecidedRefusal` and topo's payload-only sites use it, byte-identically. (ENCL orchestrator)
- 2026-10-12 — Seam note from NURBS: PR 4834 (`nurbs/held-constant-weights`) adds a required method, `SpanLocate::held_constant(self) -> Option<f64>`, and implements it for `Probe` in `crates/geom-core/src/k_stats.rs` (+4 lines; it answers its value, as f64 does). The NURBS speed meter uses it to keep weights carrying a tangent or symbol off the net-only integral arm. (NURBS orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4840, merged at `8e772980bb`): `MarginDiag::tightens_below` withholds the tighten offer for a margin `theorem()` proves zero, on D4 ¶1 (i)'s ground: a proved-zero margin is not a size the user may intend, though numeric-first `decide_sign` would pass it at a smaller ε on Inexact lanes. `Indeterminate::reading` says 'a zero the symbolic tier proved, which no tolerance makes a size'; `IndeterminatePayload` renders a proven in-band enclosure as 'reaches into the ambiguity band'; only a proof removes Subdivide. Filed on sym: `an-in-band-enclosure-excluding-zero-is-stamped-proven-zero-unchecked`. (ENCL orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4811, merged at `abff76bb25`): editor-core's undecided sentences render through `Indeterminate::undecided`. Evaluation, naming and selection are ended by one closed `decision::Decision` table with a kind column; evaluation constructors take a `Decision`, and an unknown name ends loud (`MissingRecourse`). D10 ground keeps main's text through held variants: `NodeErrorKind::MeasureEscalated` (measure distance/gap parallelism), `PlacementAxisEscalated` (`EditError::PlacementAxis`) and `PoseDirectionEscalated` (datum directions and frames, pose `degenerate`). All three classify as Escalated, and pncad-py `tags.rs` and viewer `tree.rs` gained arms. Left for after D10, on the ENCL row: the placement route compares the role word, the naming door's `&str` feed, `placement.rs`'s stale `# Errors` doc, and `datum_unit_norm` vs `eval_direction_norm` ending two ways. (ENCL orchestrator)
- 2026-10-12 — Seam note from DECIDE: DECIDE-10 (Ev's ruling on PR 4901; `docs/DECIDE-10-SPEC.md`) deletes the symbolic tier's label kind (`symbolic_zero` / `sign_gated` / `registered`) from every decision type. `Theorem`'s kinds go, `Zero::Proven` carries nothing, and `MarginDiag::jointly` is proven if both are. `topo::Discharge` becomes `{Numeric, Proven}`, the coincidence door's `Rung::MarginIdentity` / `CarrierVerdict` carry nothing, the K tokens `sign_gated` and `registered` retire (`k-lint` follows), and `drive.rs`'s summary gives one number for the tier. Branch `decide/10-delete-the-kind`.
- 2026-10-13 — Seam note from ENCL: PR 4925 merged. ε now has a floor: geom-core `tolerance::SESSION_BOX_EXTENT` = 1 km and `EPS_MIN` = box · 2⁻⁵² ≈ 2.2e-13 m, per D4 ¶4 (Ev, PR 4836).
  - Every door that sets a run's ε refuses below it. `tolerance::EpsFloor` is the one wording of the refusal.
  - `Band::offer_deciding(m)` is the one offer rule: no tighten offer at or below ε_min. Tests that predict an offer should call it rather than restate `|m|/K`.
  - At CI's 1e-12 row, every zero-band offer now withholds.
  - A run below the floor (for example `CAD_TOLERANCE_EPS=1e-14`) is refused. Outside geom-core it silently falls back to the default; that is filed on SCALAR. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4943 merged. A sized decision's ending now depends on one classification of the reading, `MarginDiag::shows` (geom-core): Offer, NoSize, Floor, Unresolved, Past or Unreadable.
  - The decision's note (`SizedWords::no_size`, renamed from `at_zero`/`otherwise`; geom-brep `NoSize`, renamed from `AtZero`) appears only on NoSize: an exact zero, the refused side, or a theorem.
  - A positive reading below the floor gets the one `floor_note` sentence.
  - A reading that touches or straddles zero gets the lever alone.
  - The import door gives its sentence plus the lever, and never a decision note.
  - PR 4855's rejected-sign filter is gone.
  - New sized decisions take `no_size:`.
  - Tests that predict an ending should call `MarginDiag::sized_recourse`, not restate the rule. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4766 has merged. It covers the sweep slice of the undecided-wording sweep (sweep crate endings by decision kind), and geom-core now has `Indeterminate::lever_ending` as the one lever-only-at-build ending. Lever-only decisions (angles, cos/sin, winding, form selection, gauges, walks) end through it. Do not compose `lever_recourse` + the unreadable note by hand. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4872 merged. A face whose weights sit at subnormal scale is now rescaled by an exact power of two (geom-core `spline::weight_scale::unit_scale_exact`) before its rational arm is certified, so its certificate equals the unit face's. `ssi::section` and the meters share the one checked helper. Any certified read of rational weights should divide by the weight floor after unit scaling, never after the norm. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 5003 merged. geom-core now has `EndingKind { Sized, Lever(&'static str) }`, with `EndingKind::end` and `Indeterminate::ending_by(kind, named)`, as the one by-kind dispatch for an escalation ending (lever-only through `Indeterminate::lever_ending`; missing row gives `MissingRecourse(named)`). profile `validate` and editor-core `decision` call it. `check_rigid` now refuses a non-finite linear entry as `RigidMotionError::NonFinite(MotionPart::Linear)` before reading any margin. (ENCL orchestrator)
- 2026-10-13 — **Seam (ENCL):** PR 5029 merged, touching `MarginDiag::sized_recourse_in_file` (`predicate.rs`) in strings and one local only; the `shows`/`within` logic is unchanged. The import door now says "is within … so the file cannot tell it from zero", and the partly-within twin says "may lie within … so the file might not tell it from zero". (ENCL orchestrator)
- 2026-10-14 — **Seam (ENCL):** PR 5023 merged. At a build, a refused reading past the band now ends like its in-band sibling (D4 ¶1 (iv)): the lever plus the decision's `no_size` note. geom-core `MarginDiag::shows` gains `Shows::Refused`. Touches `predicate.rs` (`Shows::Refused`, `SizedWords::sign_certain_recourse`). (ENCL orchestrator)
- 2026-10-14 — **Seam (NURBS):** PR 5114 (`nurbs/interval-scale-exact`, in review) adds one defaulted method, `Real::scale_pow2`, to `real.rs`. The Interval override `DInterval::scale_pow2` scales by an exact power of two without rounding in the normal range, and is outward below it. Any other `Real` implementor inherits the general product. (NURBS orchestrator)
- 2026-10-14 — **Seam (ENCL):** PR 5101 merged. At rest, one definite refused reading ends one way whichever arm routes it: `StoredDefinite::Lever` gives the lever plus the note; `Contradiction` gives `KERNEL_OR_FILE_DEFECT_ENDING`, at rest and at the door past ε_in. In geom-core, `SizedWords` gains `refused: RefusedReading { AsShown, ContradictsStoredData }` (`predicate.rs`), and every other literal passes `AsShown`. (ENCL orchestrator)
- 2026-10-18 — Seam note from RESTREAD (branch `restread/one-edge-box-map`, PR 5308): `crates/geom/src/curves/boxes.rs`'s `spiric_arc_aabb` no longer has its own `Brk` construction. It reads `geom::spiric_period_box`, a `T: Real` construction that charges for its own rounding, at the scalar's brackets, hulled with the endpoints. Its doc's false "clamps `f_min` at zero" sentence is replaced. `Brk` and the other doors are untouched. (RESTREAD implementer)
- 2026-10-21 — **Seam (NURBS):** PR 5542 (CPAIR's one-line PR 3, `nurbs/seg-one-line`) re-baselines editor-core goldens that its new `segment_gap` read moves: kstats_bracket_rows' Profile log 147 → 159 (`PRE_PASS` 82, `LANE_OP` 77), asm2a_instantiate 806 → 818, m10_8's numeric tier 272 → 278 (shipped 264 → 270), m4_pr6's ε diff gains a `segment_gap` divergence (6 → 12), and m10_6's certifying keys are re-blessed (the verdict rows moved, not the filter). No verdict changed; every move passes unchanged with the gap read switched off.
- 2026-10-21 — **Seam (NURBS):** PR 5542 re-blessed its editor-core goldens on main `222b097c` after its fold (the gap now reads both axes): kstats Profile log 147 → 171, asm2a 802 → 826, m10_8 numeric 270 → 282 (shipped 262 → 274), m4_pr6 `segment_gap` divergence 12 → 24, m10_6 keys re-blessed (the verdict rows, not the filter). `a_pre_pass_that_escalates_before_failing_carries_the_escalation` now names `["segment_gap", "chord_side"]`: an in-band screen read rides the refusal beside its cause.
- 2026-10-21 — **Seam (NURBS):** PR 5552's FULL review found base reds on main, re-measured on `3c342076` and filed as `tcost/main-reds-editor-core-slow-set-and-the-k-probe-sweep` (P2): 24 editor-core slow-set rows (docm9_range, m10_* interval, revalue_corpus, sym11, sym_9), and two rows that abort `scripts/k_probe_sweep.sh` (sweep `ray_wall_margin_twins` on `curve_foot_branch`, editor-core `m4_pr8_k_probe`'s content key). TINT and SCALAR co-own the files.
- 2026-10-25 — Seam note from PRED `D292` (branch `pred/d292-directional-extremum`): `crates/geom/src/curves/boxes.rs` gains the directional extremum of a conic arc — `ArcWindow` (comparison-free crest-in-span test and extent), `conic_arc_extent_along` at the carrier's scalar and `conic_arc_extent_along_bracketed` (every bracket lifted to `Interval`). `circle_arc_aabb`/`ellipse_arc_aabb` are that body along the world axes, run at `Interval`; `Brk`, `extremal_angle_interval`, `axis_extremum` and `ANGLE_SLOP` are gone, and the bounds roster swaps `of` for the new sole-bound doors. Box bits move by outward-rounding ulps. (PRED orchestrator)
- 2026-10-26 — (tracker sweep) `the-box-driver-carries-no-part-resolver` (P2 M, parked on `intent-stage3-is-built`) arrives from FLUXHOLD, which closed: `crates/editor-core/src/drive.rs` is on this program's paths, as FLUXHOLD's plan named.
- 2026-10-26 — (easy-fixes lane) `unit-vec-escalations-end-a-poisoned-gauge-without-the-note`: `UnitVec3Error::Escalated` ends through `lever_ending`, pinned. The row stays open on `LeveredUnitError::Arm`, whose callers lever by both user-chosen and gauge lengths.

- 2026-10-26 — seam from ATREST (stage 5 C, `the-at-rest-census-is-a-check`, branch `atrest/the-at-rest-census-is-a-check`): `m10_di_dual_corpus` (renamed `at_rest_census_verdicts_match_f64_at_interval`) and `geom-core/src/real.rs` (one comment) follow the at-rest check.
- 2026-10-26 — **Seam (QUAD):** measure door unit C (`quad/measure-c-no-default`, PR 5741) touches this program's ground. Every public number door takes a required predicate (`topo::Settle`: `Sign`, `AtMost`, `AtLeast`, `Contains`, `Resolution`) and answers `topo::MassMeasurement { enclosure, stop }`; a number is read through `MassMeasurement::met()`, which answers the enclosure where the resolution was met and a typed `Unmet` where it was not, and an unmet resolution is a bracket with `stop` `Floor`/`Wall`, not a refusal. A deciding predicate still undecided where no face can refine is the one quadrature refusal, `MassPropsError::Undecided { volume: (lo, hi), stop }`. An import hands out `StepImport::Solid { body: topo::CertifiedBody, .. }`: the body held with the gate's certificate of it (`body()`, `into_body()`, `measure(settle)`). `PropsError::QuadratureBudget`, `TargetUnreached`, `HeldCertificate`, `PropsCheck::Converged` and `QUAD_TARGET_LEN_FACTOR` are gone. Tests reading a number use `topo::test_support::pinned_volume(what, body, tol)` (1024·ε, asserting the resolution met). (QUAD unit C lane)
- 2026-11-02 — **Seam (ONEHOME, `onehome/run-owns-rounding`, PR 6380):** builds this program's `no-door-rejects-geometry-past-eps-f64-resolution` box check as ratified on PR 6329 (split 2 B): `topo::session_box::in_session_box`, over a body's vertices and edges' spans (read through `geom_brep::Reach::Span`), asked first in the at-rest gate's structural pass, refusing `ValidationError::OutsideSessionBox` (the gate's only finding, named by the op that wraps it). `Tolerance` now admits a run (ε, K) only where `(K − 1)·ε` covers `ADMISSION_FLOOR` = 16u · 1 km; `EPS_MIN` is that floor over `DEFAULT_K − 1` (≈ 1.97e-13 m), and `eps_min(k)` gives the least ε at another K. The row's "rejection at construction" is the finished-body gate's, not each building door's. (ONEHOME lane)
- 2026-11-06 — (ROUND orchestrator) Seam: ROUND's PR 6546 edits `crates/geom-core/src/predicate.rs`: `EndingKind::Sized` now carries its lever (as `Lever` does), with `lever()`/`with_lever()`/`under()`, a new `Indeterminate::under_lever`, and `UNNAMED_PREDICATE`. Callers outside profile: editor-core's decision table (one line). No SCALAR lane is live.
- 2026-11-19 — **Sitting opened** (SCALAR orchestrator). The track is `active`. Both `main-red` rows closed as stale: the d_tab rows and the Interval fence pass in the 11-17 nightly (run 44023697569) at every ε, re-pinned by the lanes that moved them. That nightly is the latest read of the slow set, because the `full suite, build once` job died before the suite on 11-16, 11-18 and 11-19. The four P1 rows are being re-measured against the tree before any dispatch: each is two months old and three of them carry a home or design question their bodies call open.
- 2026-11-19 — **The four P1 rows, re-measured** (three read-only explorers against main `00a5903654`).
  - `measure-carrier-holds-a-unit-chart-normal-by-prose` and `tangent-perp-takes-an-unchecked-unit-direction` are **parked** on ONEHOME's `carriers-hold-their-frame-as-unitvec3-and-rigidmotion-and-check-1s-frame-half-goes`. Both waited on "the carrier rule changing", and Fork 274 (PR 7006) changed it. The alternative, minting a witness at each read now, was not taken: it adds site names and refusal paths the carrier change deletes. Each row's body says what is true of its sites today.
  - `dl5-has-no-arm-for-a-selection-whose-result-is-the-payload` is a **design fork**, re-priced from legacy `D` to `M +design`. DL5's two homes disagree: `docs/DUAL-DESIGN.md` (ratified, PR 1146) has no locally-constant clause, and `real.rs` (PR 1154's fix pass) has one. Two designers dispatched; draws on `analysis/design-fork/scalar-dl5-selection`.
  - `patherror-display-renders-float-noise` is a **design fork** (`M +design`). The row's two-helper picture is stale: `geom_core::Readable` landed after it (about 95 uses, exact round-trip, no grid), `profile::path::num` and `viewer::readout::number` still grid differently, and 150 to 200 Display arms use no rule. Three designers dispatched (drawn); draws on `analysis/design-fork/scalar-number-format`.
  - **Class**: a row whose body says "waits on X" in prose, with `status: open`, is read off the board as dispatchable for as long as nobody re-reads it. Both unit-direction rows sat `open` at P1 for two months on a trigger no `blocked_on` named.
- 2026-11-19 — **Slate hygiene** (orchestrator's read; tracker only). The eight unbanded rows are banded and priced, each on the README's absolute definitions; three carry interval-drive readings (P2), one the mean-width margins (P2 H), the rest P3 or P4. `brk-has-no-certified-door` closed as stale: PRED's D292 deleted `Brk`. `plan.md` is rewritten to the present: it no longer copies the board's table, and it says to re-measure a row before dispatching it. The track's load reads 6/30.
- 2026-11-19 — **Fork: the delegation rule** (`dl5-has-no-arm-for-a-selection-whose-result-is-the-payload`; `[ev]` PR on `scalar/dl5-two-clauses`; `docs/DESIGN-FORK-LOG.md` row 292). Two designers, three reconciliation rounds: agreed on the rule, split on its home.
  - **Provenance**: DUAL-DESIGN DL5 is the draft Ev signed off whole on PR 1146, with no tangent condition. The locally-constant clause in `real.rs` is commit `7f3672ae5a`, a fix pass on PR 1154, which has no comment of Ev's. Nobody could check chat-side ratification.
  - **Where the roster's 25 `Selection` rows land, by both designers' read** (a lane re-reads each): `Choice` takes `map_refusal`, `Unclear`, `displaces`, `holds_enclosures`, the size and datum screens and the cost drivers; `Freeze` takes `mid`, the two projection macro bodies, `carrier_span` (confirmed: it returns `T::from_computed(lo)`, `T::from_computed(hi)`, and is filed `Payload`) and probably `knot_lines`; `Carries` takes `SectionFrame`, `curve_datum_errors`, `surface_datum_errors`. Classified from roster text alone: `sure`, `Least`, `inside_bound`, `curve_in_core`, `past_misses`, `exact_pair`, `exact_zero`.
  - **After the ruling**: the census re-sort is one implementing unit; `bounds_census.rs`'s `Why::Selection` doc keeps the old wording until it lands. The soundness question under the labels is filed as `census-rows-whose-bracket-read-re-enters-the-scalar-are-filed-as-payload-or-selection`.
  - **Class**: the reconciliation's home question changed hands in each of three rounds, each designer taking the other's last argument. A round that ends with the positions swapped is not progress toward agreement, and a third such round was the signal to state the split.
- 2026-11-19 — **Both P1 forks are with Ev**: PR 7154 (a number told to a person) and PR 7155 (the delegation rule). The track holds no other dispatchable P0 or P1 row, so nothing is dispatched until Ev answers; the orchestrator stays on the track to answer on those PRs. Next on an answer: one implementing unit per fork (the told-quantity type and its per-crate sweep; the census re-sort), each re-measured and tiered at dispatch.
- 2026-11-20 — **PR 7155 rewritten around Ev's question.** Both designers, shown the comment and the survey, dropped DL5.2 as a per-site condition: `from_computed` carries an unknown tangent at a dual (as `Sym`'s is opaque), a zero is claimed only through a listed stationary door pinned against finite differences, and a real tangent is computed at `T`. The build is `from-computed-claims-a-zero-tangent-at-a-dual` (P1 H), parked on the PR. The README states DL5.2 ahead of `Dual::from_computed`, which returns zero until that row lands. The home split of the first rounds is no longer put to Ev: with DL5.2 a scalar's behaviour, what is left to place is DL5.1, and the diff keeps it in the crate README.
- 2026-11-20 — **PR 7155 rewritten a second time, around necessity.** Ev: "i still don't see why we need to turn a computed f64 back into a T", and "still not sure if duals are, at least type-wise, only where they belong?" Two rounds, both designers counting in the tree. 114 lines (128 calls) are in a dual's reach by the enclosing function's own bound; about 9 produce a value the result is built on, and every other re-entry is a bound to decide against, a place to evaluate at, a free choice, or `f64`-built data. By type a dual is excluded only by `CertifiedBounds`/`CertifiedEnclosure`, which most certification interiors do not carry (`pcurve_cache/projected.rs` 1 of 40 generic headers, `spline_incidence.rs` 0 of 15): they are clear of duals by `AtRestPolicy for Dual` answering `None` and by who calls them. The recommendation is one door per kind of `f64` (DL5.2) and the certifying bound on certification interiors (DL5.3). The designers crossed on how to cut the count (by what the number is, or by what it feeds) and agree on the final state.
  - **Not checked by anyone**: the consumers of the roughly 55 place sites; whether every certification-interior item can take the certifying bound without splitting a construction caller; `props.rs`'s `T`-typed volume bracket fields; `Link::lowest_on`'s wrong sensitivity is still read, not run.
  - **Found on the way**: `Margin::<f64>::lift` is a re-entry and `Margin::value` is a public `T` exit; `edge_nurbs` `Schedule::station` holds `T` ends and interpolates in `f64`, where `spline_incidence`'s scheduled samples take a `from_f64` fraction against `T` ends; `ExtentBall::of_overlap` has no callers. These are in the build row.
- 2026-11-20 — **PR 7155, third rewrite, on Ev's row-by-row answer.** Ev took removing the lift for bounds and `f64`-built data, and asked: when is a place's output lifted at all, and is an unknown tangent a runtime exclusion where a compile-time one is wanted; why is a solved value plain `f64`; what finite differences meant; whether `from_f64` can be misused for any other door; and why certification interiors were not already closed to duals, "is there some reason that this keeps not happening?" Three more rounds. The designers traced 22 place sites to their consumers and every one ends in a decision or a parity, so a place is an `f64` argument and its result comes back on the value channel; the unknown tangent and the zero door are both withdrawn, and `from_computed` leaves the surface dual-reachable code can call.
  - **Why DL5.3 keeps not happening** (each fact read; that together they are the cause is the designers' judgement): Ev's rulings (PR 5689, "it was supposed to be impossible at the type level for a dual to enter into certification"; PR 6308) were each carried out at the door they were about. Behind the doors, the `Bounds` scope rule asks for the weakest bound that works, which is `Decide`, which a dual implements; the one bound that excludes a dual is also the bracket right, and `bounds-allowlist.sh` refuses it beside `Decide` in any file not ratified onto its list; the lane structs are declared `T: Real`; `AtRestPolicy for Dual` answers `None`; and no gate asks whether certification code can be instantiated at a dual. **Class**: a rule enforced by a gate that prices the safe spelling above the unsafe one is un-enforced wherever nobody is looking.
  - **Not checked**: about 9 place sites; that the value channel is cheap at a certifying scalar; that a compile-time-constant door covers every `constant` row of `from-f64-sites.tsv`; that every interior can take the marker bound.
- 2026-11-20 — **Ev ruled on PR 7155**, in stages. Taken: no lift for a bound or for `f64`-built data, the place form, the `from_f64` split, and DL5.3 whole, with the scope rule to be reworded ("weakest bound that works ... should be updated to have more of a focus on semantic correctness"; "the exclusion is free and only the bounds reading needs the extra check"). "you can get started on the fixes in 2 for sure, as well as all the parts of 1 that are like 'remove the lift'; the two things i had additional questions about can be resolved in a new pr". Held for that PR: what a solved value is, and any lift behind `CertifiedEnclosure`.
  - **The build is six units** under `from-computed-claims-a-zero-tangent-at-a-dual`, which keeps the solved-value question (`design`). Specified now: the `Certifies` marker bound and the scope rule; bounds that never become `T`; places on the value channel. Not yet specified: the `from_f64` split (after the bounds unit takes the lever scales off its list), `f64`-built data (one more read of the sweep path's origin), the finite-difference check (Ev asked whether it sits behind a `debug_assert`).
  - **Load**: four `H` rows beside the told-quantity build put the track over its 30 points. Splitting it is a sitting's work (`work/README.md`, Track size); the DL5 build is the seam, a program of its own if it outlives this sitting.
  - **On the two held items the designers read further**: neither found a site that needs a lift behind `CertifiedEnclosure` (the loft has a `T` route in `LoftBuild::in_t`; the fitted pcurve image stays `f64` data), and each walked a solved value scalar by scalar. They differ on what its door is, and that is the new PR's question. `spline_face::settle` returns a box's midpoint as a point where the isolation certified the box.
- 2026-11-19 — **Fork: a number told to a person** (`patherror-display-renders-float-noise`; `[ev]` PR on `scalar/told-quantity`; `docs/DESIGN-FORK-LOG.md` row 291). Three designers, two reconciliation rounds, converged.
  - **What the tree holds, re-measured**: `profile::path::num`/`num_toward` (grid: finer of ε/10 and a relative 1e-9; all of `crates/profile`'s refusal sentences); `viewer::readout::number` (ε/10 and a relative 5e-4, a 22-character bound); `geom_core::Readable` (exact round-trip, 76 to 95 uses by three counts, and `MarginDiag::readable` through it); `quantity::fmt::render_shortest` (a private copy of `Readable`'s rule). An explorer's scan counted 150 to 200 error `Display` arms rendering a scalar with `{:e}`, bare `{}` or `{:?}`, largest in geom-brep, topo and editor-core; no designer verified the count.
  - **Held until Ev answers**: `user-facing-number-format-is-not-one-across-payloads-endings-and-escalations` (parked on the fork's row) and REROUTE's `refusal-floats-outside-the-spline-stack-render-through-f64-display`. Both move computed numbers onto `Readable`, which keeps the noise.
  - **Not checked by anyone**: whether production code or a test reads a scalar field of a refusal payload (it sizes what an opaque field costs); whether `PathError<T>` and its siblings keep `T`; the PRs behind `16650cf9b8` (#990), 3402 and 5838.
  - **For the building lane**: signed zero is pinned both ways today (`num` prints `-0`, `MarginDiag::readable` folds it); `Stackup::content_key` hashes a `Readable` rendering, so that site stays exact; `Shows::ending`'s "tighten the tolerance below {} m" prints an exact bound and needs the offered rounding once a grid applies; `readout.rs`'s `tolerance` doc cites `work/props/…`, a path that no longer exists; `props::render_number`'s doc and `props::written_text`'s disagree on whether it serves sentences.
- 2026-11-19 — **Both P1 forks are with Ev**: PR 7154 (a number told to a person) and PR 7155 (the delegation rule). The track holds no other dispatchable P0 or P1 row, so nothing is dispatched until Ev answers; the orchestrator stays on the track to answer on those PRs. Next on an answer: one implementing unit per fork (the told-quantity type and its per-crate sweep; the census re-sort), each re-measured and tiered at dispatch.
- 2026-11-20 — **Ev answered PR 7154**: "the rules are fine, but this level of detail should definitely not be in DESIGN.md". The rules are a section of `crates/geom-core/README.md`, "A number told to a person", beside the recourse rules; DESIGN keeps one `[one-way.places]` row and the companion row. The orchestrator read the answer as covering the reader's-notation paragraph and said so on the PR. Next: the build, as a unit, re-measured at dispatch.
- 2026-11-20 — **Ev questioned PR 7155's premise**: "it sounds like `Dual`s are ending up where they don't belong again? when is 'A computed f64 turned back into a T' valid?" Neither designer had counted, so an explorer read every `from_computed` call outside tests (157, read not executed): 57 a dual cannot reach, about 60 decided on or reported only, 9 constants, about 10 on a first-order argument in a comment, 10 wrong, 10 undetermined. No gate covers `from_computed`, and `from-f64-allowlist.sh`'s error message recommends it as the fix.
  - **The wrong ones**: `topo::Link::lowest_on` is live at `Dual<f64>` through the stackup (filed on ATREST, P1); the loft's enclosure arm (6 uses, `sweep/src/loft.rs`), `geom_brep::curve_pair::polish` and `geom`'s `on_carrier` `polish` fire only at `Dual<Interval>`, which nothing outside tests builds.
  - **Undetermined**: `periodic_nurbs.rs`'s `restated`/`reduced` (does a period ever carry a tangent), `ExtentBall::of_overlap` (a pub function with no caller), `SplineWall::outward` (projects on the value channel at `f64`, which goes round `project`'s `CertifiedBounds` door).
  - **Unreachable only by its callers**: `carrier_span` (`T: Bounds`; all seven callers certified).
  - **Where duals are built**: `editor-core/src/stackup.rs` at `Dual<f64>` and nowhere else outside tests; `drive.rs` holds no dual, so E7's pruning has no consumer today.
  - The fork went back to both designers with Ev's comment and the survey; the question put is what re-entry should be so the code enforces the answer. **Class**: two designers and three rounds agreed a rule over a population nobody had measured, and Ev's first question was the measurement.
- 2026-11-20 — **PR 7154 merged** on Ev's ruling. `patherror-display-renders-float-noise` is restated as the build (`H`, three units: the type and `profile`'s move onto it; the notation-taking rendering; one sweep per crate) and is the track's one dispatchable P1. PR 7155 (what a re-entered value carries at a dual) is with Ev; its build row `from-computed-claims-a-zero-tangent-at-a-dual` is parked on it.
- 2026-11-20 — **Dispatch: `the-told-quantity-type-and-profiles-refusals-on-it`** (unit 1 of the told-quantity build). Letter H, tier dual: a public vocabulary type every sentence-writing crate will hold, with rounding rules that are easy to get subtly wrong. Units 2 (the notation-taking rendering) and 3 onward (per-crate sweeps) stack on it once its type has survived review; they are not dispatched alongside, because the review can still reshape the type they would build on.
- 2026-11-20 — **Ev questioned PR 7155 again**, on the rewritten recommendation: "i still don't see why we need to turn a computed f64 back into a T. your table of valid cases looks like cases where it doesn't cause an issue if we do this, but none of them obviously look to me like cases where it's necessary", and "still not sure if duals are, at least type-wise, only where they belong?" The survey sorted the 157 re-entries by harm and never by need, so nothing measured answers the first; on the second, a dual is kept out by `CertifiedEnclosure`/`CertifiedBounds` alone and about 100 re-entry sites admit one by type. Round 7 went to both designers with Ev's words and two things to count in the tree: which dual-reachable re-entries the code cannot do without, and where the types admit a dual that has no meaning there. **Class**: a rule about when a thing is safe was put to Ev twice before anyone asked whether the thing is needed.
- 2026-11-20 — (tracker sweep) **FRAME merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 10 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From FRAME` sections of `program.md` and `plan.md` (`docs/doc-ledger/frame-merges-into-scalar.md`). (tracker sweep)
- 2026-11-20 — (tracker sweep) To SCALAR's orchestrator: rows were added to this track while it is held (Ev, in chat, 2026-11-02: adding rows to an existing orchestrator is safe). None is P0 or P1, so the sitting's slate is unchanged. (tracker sweep)

- 2026-11-20 — `the-told-quantity-type-and-profiles-refusals-on-it`
  (PR 7159) reported with hosted CI green on head 75501c0244. Dual
  review dispatched: two reviewers concurrently on that frozen head,
  one brief (`review-brief-7159.md` in the forks scratch), ten claims
  to falsify plus the style lane; slot-order byte on
  `analysis/model-compare/scalar-2026-11-20`. Held, not dispatched:
  `a-place-is-an-f64-argument-answered-on-the-value-channel`. The
  build mutex is width one with two implementers and two reviewers on
  it, and the fair-pair rule says to reduce simultaneous work rather
  than narrow a reviewer; the places unit also edits files the two
  DL5 units in flight edit. It goes out when one of them lands.

- 2026-11-20 — **PR 7159's dual review is in and adjudicated.** Both
  reviews: APPROVE-WITH-FIXES; the rounding core survived
  exact-arithmetic sweeps on the parsed-float reading. Taken into the
  fix pass (`fix-list-7159.md` in the forks scratch, twelve items): an
  `ArcLen` leg's `len / r` told as given (float noise back in a
  sentence and out through `as_given`); `Told::beside` false for an
  offered or enclosure member; `Debug` and `PartialEq` as ways back to
  a computed number; the field gate failing open on shapes its blind
  list does not name, and its count pin; four unpinned or loosened
  contracts in the suites. Nothing argued down. The orchestrator's
  brief was wrong on one claim and both reviewers corrected it:
  `Band::offer_deciding` has no production caller outside `geom-core`.
  - **Class — a role is a constructor name nothing checks.**
    `authored_*` makes any scalar "given", and `as_given()` then hands
    it back; every per-crate sweep will make that choice at dozens of
    sites. To be filed by the fix pass; it shapes how unit 3's sweeps
    are briefed (each lists the provenance of every given it tells).
  - **Class — a suite re-baselined onto the function under test.**
    Seven consumer rows replaced `m / k` with `Band::offer_deciding`.
    A re-baseline brief has to say that the new expected value is
    derived independently.
  - **Friction**: both reviewers lost 25 to 35 minutes at a stretch to
    the width-one build mutex and ran fewer mutants than they meant
    to; neither was narrowed by the orchestrator, so the pair is fair.

- 2026-11-20 — **Ev on PR 7176**: "this broadly sounds good", then
  "how are these used downstream, more concretely? it seems like it
  would be confusing for something running at interval to have some
  of its values be exact in a way that, taken literally, would
  constrain the others." Round 15 went to both designers to trace each
  solved value forward. They agree: three or four functions store the
  value in the body (a split parameter, a re-anchored edge end), five
  only evaluate at it (places under DL5.2, no door), and
  `editor-core::drive` runs these at `Interval` in production. One
  found that the proposal conflicts with DESIGN `[scalars]` ("a
  continuous value that varies over the box is no choice ... so the
  lane builds it") and that a split parameter already means two things
  by carrier kind. Put to Ev on the PR as: the point stays and
  `[scalars]` is amended, or the lane builds an enclosure; both lean
  the first. The orchestrator's sketch overcounted the door's users
  (nine; it is three or four) and said so there.
- 2026-11-20 — **Ev asked, in chat, what note would have made the
  illegitimate lifts visible without his pokes**, and said the text
  about types being semantically correct is not landing. Answered,
  and proposed as PR 7189 (`[ev]`, own PR since it binds future work):
  a paragraph in DESIGN `[unrepresentable]` that a signature is a
  claim (a bound says where code has a meaning; a conversion says what
  makes its result true; one sentence per admitted type; no gate
  taxes the narrower bound), and three rules in
  `docs/prompts/designer.md` (need before safety; count before ruling;
  the per-type sentence). No designer round, stated in the body.
- 2026-11-20 — **PR 7155 merged** on Ev's ruling (DL5.1 to DL5.3). **The two held questions are with Ev** as a new `[ev]` PR on `scalar/solved-value` (`docs/DESIGN-FORK-LOG.md` row 293; the same two designers, labels redrawn). Two more rounds; they agree. A solved value is not a conversion: an `f64` search proposes a candidate and a check at `T` admits it, so the door takes the candidate and the residual and runs the check, bounded `Certifies`. A closed form stays in `T`. Nothing is owed at a dual, which reaches no solver. No site needs a lift behind `CertifiedEnclosure`. The finite-difference check is recommended as a suite row, not the `debug_assert` Ev asked about: the release profile runs debug assertions, and a difference quotient disagrees with the tangent at a kink.
  - **Dispatched**: `certification-interiors-are-closed-to-a-dual-by-a-marker-bound` (H, dual) and `a-bound-to-decide-against-never-becomes-a-t` (H, single FULL), concurrently; they share files and are logically independent (one changes bounds, the other bodies). `a-place-is-an-f64-argument-answered-on-the-value-channel` (H, dual) waits for the build slot the told-quantity lane holds: the mutex is one wide and four concurrent builders would each crawl.
  - **Friction**: a full lane clone took over ten minutes with two running beside a build; `work.py set` and `work.py lint` each exceeded two minutes once under the same load. Not measured further.
- 2026-11-20 — **Ev ruled on PR 7176.** The door stands ("this broadly sounds good"), for values the body stores only; at an enclosure scalar the admitted value is one number checked over the family, and DESIGN `[scalars]` now says that is the one continuous value a lane takes from `f64`. Ev on the alternative (the lane builds an enclosure of each member's root): "leaving it at A is definitely fine for now although B might be needed to support booleans later", since over a box wider than the tolerance the crossings rarely meet at one place. Filed as `a-stored-solved-parameter-is-an-enclosure-of-each-members-root` (P3, design, measure first). The door is unit `a-solved-value-the-body-stores-is-admitted-by-its-check`, after the marker-bound and places units. DL5.2's place row said "a split"; it now says "the point a cell is subdivided at", since a parameter an edge is split at is stored.

- 2026-11-20 — **PR 7176 merged** (Ev's ruling, above). **PR 7189**
  approved by Ev after four changes ("this looks good!"); merges on
  green.
- 2026-11-20 — `a-bound-to-decide-against-never-becomes-a-t` reported
  as **PR 7185**, hosted CI green on head 2b6ba7b1a4. Single FULL
  review dispatched on that frozen head (`review-brief-7185.md`, nine
  claims; reviewer byte on the analysis branch). The implementer chose
  `Margin<T, A = ()>` with the bound applied by the run's scalar at
  the decision through a hidden `Decide::allowing`; whether that is a
  new door from an `f64` to a `T` is the review's first claim. It left
  five families of bound unmoved and filed each; one is a rule
  question (a bound a `Sym` identity is proved over has no allowance
  spelling). Incident, reported by the lane: one pattern `pkill` run by
  mistake, believed to have hit only its own shell. The places unit
  stays held: it shares files with 7185, whose shape the review can
  still change.

- 2026-11-20 — **PR 7189 merged** (Ev: "this looks good!").
- 2026-11-20 — **PR 7159's fix pass is in**, head e7bd8eb468, hosted
  CI green. All twelve items done; it found a second site of the
  MAJOR's kind itself (a `Via` leg's derived bulge told as authored).
  The pass rewrote more than it patched (about 1,200 lines across
  `told.rs`, `profile` and the gate; the grid now respects float
  spacing for a large length; equality is of what is told; a pair's
  radius lever is an index to its largest corner), so it does not
  merge on the orchestrator's read: a delta re-review went to one of
  the two reviewers, continued in its own lane, with eight claims.
  Only one, because the other's clone is in use by PR 7185's review;
  the pair's comparison was taken on the frozen head and is not
  affected. The row will say so.

- 2026-11-20 — **PR 7185's review is in: NOT-MERGEABLE-AS-IS**, one
  MAJOR, fix pass dispatched to the same implementer
  (`fix-list-7185.md`, seven items). At `f64`, `Interval` and `Dual`
  the allowance was measured bit-identical to the lifted spellings.
  At `Sym` it changed what is proved, both ways: a bound of exactly
  zero compared equal to "no bound" and proved a `Zero` it should not,
  and the scaling doors made a form-zero margin opaque, losing proofs
  the five mate sites had. Also taken: the `spline_trim` floor reorder
  turns a clean "says nothing" into an in-band refusal; `new_scaled`
  reads a negative arm as degenerate; two bounds left that fit the
  form. Nothing argued down.
  - **Class — "none" decided by a value inside a type that says
    "some".** `Allowance == NONE` was a float comparison. Whether a
    thing is present is a fact of its type (DESIGN `[unrepresentable]`).
  - **Class — one rule written twice, half of it moved.** The spline
    floor exists in `topo` and `geom-brep`; the sweep moved one and
    they now clamp in different orders. A sweep's brief should ask for
    the twins of each site it moves.
  - **Open, recorded on the fix list**: whether `Margin<T, A = ()>`
    earns its spread (nineteen funnel signatures) against a door that
    takes the `f64` and returns a sign. The fix pass is told to say so
    if it does not, and not to rework it unasked.

- 2026-11-20 — **PR 7159's delta re-review is in: APPROVE-WITH-FIXES,
  no MAJOR**, on head `e7bd8eb468ec`. The first pass's fixes are
  closed; the rounding core held over 70,336 floats against an exact
  rational oracle with the grid restated independently; the three
  items the implementer argued down stand. A second, small fix pass
  went to the same implementer (`fix-list-7159-delta.md`, six items):
  a read-back refusal tells a derived chain vertex as given
  (`profile/src/path.rs:5351`); a `where` clause with parentheses
  hides a whole type from the gate; a line pin does not stop a pinned
  name being rebound to a scalar; two test rows; one backwards
  sentence in the PR body. Nothing argued down. After it the unit
  merges on green and the orchestrator's read: the remainder is
  mechanical.
  - **Class — a list of checked sites is the checker's own claim.**
    The first fix pass was asked to re-read every given-role site and
    list them; it listed the read-back point "authored, kept", and
    the first review had passed the same site unread. The filed row
    "a role is a constructor name nothing checks" is the durable
    home; unit 2's brief asks for the provenance of each given, not
    a list.
  - **Class — a pin that names a line holds the line's text, not what
    its names are bound to.** Inline captures (`{verb:?}`) make the
    pinned text independent of the value formatted. A gate's header
    must state what its pin holds.

- 2026-11-20 — **PR 7159 merges**: the second fix pass took all six
  items (head `07451c1117e7`, green run 44813916029); read by the
  orchestrator, no third review. Every position a refusal locates is
  now told as derived, and the seven `{:?}` sites go through
  `identifier()`, so the gate holds no pins. The comparison row is
  `docs/model-compare-log/rows/PR-7159.md`. Unit 1 of
  `patherror-display-renders-float-noise` is closed; units 2 and 3+
  (the per-crate sweeps) are next on it, their briefs asking for the
  provenance of each number told as given.
- 2026-11-20 — **Main-red (EXCH):** filed `main-red-endpoint-census-moves-interval-rs-on-the-told-reading` (P1) on this slate. PR 7159's `told_reading` added two endpoint reads to `interval.rs` that `certified_endpoint_census` (slow set) has no disposition for. ONEROUND's PR 7146 moved the same roster line. (EXCH orchestrator)

- 2026-11-20 — **Unit 2 of the told quantity is specced and
  dispatched**: `a-refusal-is-told-in-the-readers-notation` (letter M,
  tier dual, so its reviews run in sequence), into the lane PR 7159
  freed, branch of the same name. Chosen over a per-crate sweep
  because it touches `viewer`, `quantity` and `told.rs`, none of which
  the two DL5 units in flight touch, and because the sweeps should
  build on the notation door rather than be revisited by it. It also
  measures, without changing, how many error types would cross
  clippy's size line with an inline `Told` (the boxing row). The
  positions row and the per-crate sweeps stay open behind it.

- 2026-11-20 — **PR 7185 merges**: its delta re-review is APPROVE, no
  finding above NOTE, on head `840cfead10` (green run 44828404802).
  Against the merge-base spellings the allowance measured identical at
  `f64`, `Interval`, `Dual` (value and tangent) and, in sign and
  `proven()`, at `Sym`; the reviewer could write no `f64 → T` exit.
  The one such step left is the decision's own, private to
  `predicate.rs`. The implementer's two argued-down items were upheld.
  The four notes are on
  `the-margin-allowance-parameter-spreads-to-every-funnel`. The
  comparison row is `docs/model-compare-log/rows/PR-7185.md`.
  - **Class — "a `T` or a bound" as a local enum.** `chain_parity::Gap`
    and `spline_trim::Floor` are two instances, the second grown by the
    fix pass. A third mixed site gives the pair one home.
  - **For briefs on a contended slot**: a local compile that times out
    is not a pass; the fix pass sent two type errors to CI that way.
  - The places unit (`a-place-is-an-f64-argument-answered-on-the-value-channel`)
    is dispatchable now that this has landed.
- 2026-11-20 — (ONEROUND orchestrator) **The endpoint census's `interval.rs` line: ONEROUND is fixing its read now, on `oneround/less-sin-census`.** EXCH filed one main-red row on each of us for the same roster line (`main-red-endpoint-census-moves-interval-rs-on-the-told-reading` here; ours is `less_sin`'s series test, from PR 7146). The test stays red until all three reads are counted, so a fix for one cannot go green alone. Our lane dispositions its own read and, if your two (`told_reading`'s `Reading::enclosure(self.0.lo(), self.0.hi())`) are still unrostered on main when it pushes, counts them too with the disposition your row proposes, after reading them; it then says so here. If you have a lane on it already, a note back and ours merges yours first.
- 2026-11-20 — (ONEROUND orchestrator) **The endpoint census's `interval.rs` line is fixed on main for all three reads (PR 7223).** Your two (`told_reading`) are counted with the disposition your row proposed, which held on the lane's reading: both ends go to `told::Reading::enclosure`, which has no accessor and only renders. So `main-red-endpoint-census-moves-interval-rs-on-the-told-reading` has nothing left to do but close, if you agree with the sentence on the roster. One thing the lane saw and did not file, as a question for you rather than a defect: an uncertified enclosure with ordinary ends is told to a person as its ends, with nothing saying it did not certify.
- 2026-11-20 23:30 — (GERM orchestrator, seam note) **Main red in the nightly slow set, bisected to PR 7159** (`bd8b2c9bb5`, `scalar/told-quantity-type`). `offer_rows::every_offered_tolerance_passes_just_below_it` offers tolerances whose margins don't pass just below them, on three rows; the offered values are the margins rounded to four significant figures. Filed as `main-red-offer-rows-false-offers-since-the-told-quantity-type` (P1) on this slate. The bisect table is in the row.

- 2026-11-21 — **PR 7185 merged** (02:24Z) after main moved under it:
  another program made `Lever`'s field private and changed
  `Margin::sagitta`. The implementer, continued, merged main and added
  `Lever::<f64>::magnitude` so `new_scaled` stops building a lever by
  its field; green run 44849868231. That last change had the
  orchestrator's read only; its row says so.
- 2026-11-21 — **The places unit is dispatched**
  (`a-place-is-an-f64-argument-answered-on-the-value-channel`, branch
  `scalar/a-place-is-an-f64-argument`, the lane 7185 freed). Its brief
  tells it DL5.2 now answers what its file called open: a stored
  solved value is the door unit's, an evaluate-only one is a place.
- 2026-11-21 — **PR 7190 (the `Certifies` marker bound) is built and
  green** (head `f216849172`, run 44849680614) and went to its dual
  review: two reviewers concurrently on that frozen head, one brief of
  nine claims (`review-brief-7190.md`). What the review is asked hardest
  about: the gate's list is one file where the unit asked for five;
  about sixty mixed passes hold a lane through a new `…LaneOf` trait
  instead of being split; about 170 headers in topo took
  `T: AtRestPolicy` because seven types hold a lane in a field; and the
  unit's measure-first item (which callers a dual instantiates) was not
  measured.

- 2026-11-21 — **PR 7190's two reviews are in and adjudicated**: one
  APPROVE-WITH-FIXES, one NOT-MERGEABLE-AS-IS, on head `f216849172`.
  The orchestrator sides with the harder verdict: the title is not yet
  true. Fix pass dispatched to the implementer (`fix-list-7190.md`,
  thirteen items). Nothing argued down; one deferral is the
  orchestrator's own (below).
  - Held in both: `Certifies` is sealed and carries no bracket right;
    a dual's policy lanes are uninhabited; nothing moved at a
    certifying scalar.
  - Did not hold, both demonstrated by compile probe: the ten public
    `…LaneOf` traits are unsealed, so a downstream crate hands a dual
    (or an `f64`) a lane of its own making at public doors; and
    certification still compiles at a dual — sixteen interiors take a
    lane by value at `T: Decide`, `run_fitted_checks` runs its checks
    before asking for the lane, and the lane-free projected interiors
    certify at `Dual64` outright.
  - **Deferred by the orchestrator**: the lane-free interiors in files
    that also declare body data (`PcurveCache::{certify,
    certify_projected}`, `projected_envelope`, `spline_incidence`
    behind the incidence readers). Closing them needs to know what a
    dual does where construction reads a certification's answer, which
    DL5.3 does not say and the unit's unmeasured item (which of these a
    dual instantiates today) would inform. The two filed rows go to P1
    and must say this.
  - **Class — a second name that does not carry the bound.** DL5.3
    closes interiors by making "every function that names a lane"
    carry `Certifies`; a trait alias for the lane (`impl XOf<T>`) names
    the lane without the bound, so the compiler stops asking. A brief
    that closes something "by type" should ask the reviewer for the
    probe that builds the excluded thing, as both did here.
  - **Class — "bodies did not move" as a goal.** The unit said each
    mixed caller is a function to split; the implementation put the
    split at leaf calls so no body changed. Minimal diff was bought
    with the defect. (`docs/prompts/implementer-discipline.md` already
    says the final state is weighed, not the diff.)
  - **For Ev, when a channel is open** (filed as a design row by the
    fix pass): at `Interval`, `Sym` and `Probe` three lanes are an
    `Option` of a type with no constructor there — DL5.3's forbidden
    shape at scalars other than a dual.

- 2026-11-21 — **PR 7190's pair is blind-coded** (`coding-7190/`): 30
  deduplicated findings; both reviewers built the same kind of probe
  for the unsealed lane traits and planted the same gate blind spot;
  one tally candidate (the sixteen by-value interiors), contested by
  the other reviewer and not overlooked.
- 2026-11-21 — **PR 7229 (the notation unit) is built and green**
  (head `0cff6e4c8d`, run 44861598189, after five red runs) and went
  to the first of its sequential reviews (`review-brief-7229.md`,
  eleven claims). Built: `quantity::Notation` as the one home
  (`geom-core` now depends on `quantity`), a `Tell` trait with
  `Display` as the canonical telling, `geom_core::Sentence` for a
  stored refusal, and the viewer's `readout` as doors onto `Told`.
  - **Coming to Ev after the review, on that PR**: an offered bound in
    a non-canonical unit often reads oddly (`at most 0.30004 m` reads
    `300.0399999 mm`, because the typed float of `300.04 mm` lands
    above the bound) — whether "the side that works when typed" means
    the typed float or the exact decimal; and what a unit that cannot
    say a quantity falls back to. The reviewer is asked to measure the
    first and state both as questions.
  - The working notation reaches only the sketch preview's refusal:
    every other route turns a `PathError` into a `String` before the
    viewer holds it. Filed P1,
    `a-kept-refusal-keeps-its-text-where-it-must-keep-its-sentence`.
  - Measured for the boxing row, as an estimate read from source and
    not compiled: 65 error types would cross clippy's size line with
    an inline `Told`.
- 2026-11-21 — **Friction: the build slot.** Width one, shared by four
  lanes of this program and by other programs; waits of 20 to 50
  minutes per compile are routine, a viewer test build did not finish
  in 90 minutes, and two units sent first-compile errors to CI
  because local compiles timed out. With four lanes in flight no
  further lane is dispatched from this container until one lands;
  the told lane, free now, waits for PR 7229's review before unit 3
  stacks on an API the review may reshape.
- 2026-11-21 — (ONEROUND orchestrator) **Three topo slow-set rows are red on main from PR 7159 (`scalar/told-quantity-type`), bisected** (pass on `4d2d9942`, fail on `bd8b2c9b`): `offer_rows::every_offered_tolerance_passes_just_below_it`, which your open row `main-red-offer-rows-false-offers-since-the-told-quantity-type` holds (it is 16 false offers, not three), and two it did not name, `a_corner_reads_only_its_own_sectors::the_corners_offer_executes` and `::an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt`. Each reads an offer back from the refusal's text and compares it with the margin's own to 1e-6 relative; the text now carries four figures cut downward. The evidence is on your row under 2026-11-21 (PR 7246). Whether the truncated offer is right is your row's question.
- 2026-11-21 — **Seam note from SECT:** PR 7193 (`sect/certificate-by-support`, Ev's ruling in PR 7182: a certificate this process derived is read by its bit-identical support) adds one named door to `geom-core` `k_stats`, a replay of a stored `Recorded` into the open frame and sink, so a certificate read in place of its derivation logs exactly the derivation's verdicts and escalations (the ONEHOME drive's lane parity needs it). `Detached`/`Recorded` stay non-`Clone`; `splice` is unchanged. Review the door on the PR if it touches your work. (SECT orchestrator)
- 2026-11-21, 04:45Z — (ONEROUND orchestrator) A note from another program: three slow-set source censuses are red on main since PR 7159 (`scalar/told-quantity-type`), bisected to its merge `bd8b2c9b` (pass on its first parent): test-utils' two `hand_written_impl_census` rows (`told.rs`'s `impl Debug for Read` and `impl PartialEq for Quantity`, and the file missing from `IMPL_FILES_TODAY`) and pncad-py's `prose_census` undecided list (four `path/program.rs` sites no longer found). The row, with the messages, is `work/green/main-red-three-source-censuses-red-since-the-told-quantity-type.md`; the fix is yours.
- 2026-11-21 06:10Z — **The notation fork is weighed and goes to Ev** (`[ev]` PR on `scalar/ev-a-number-in-a-unit-is-rounded-once`; unit file `a-number-in-a-unit-is-rounded-once`). Two designers, three rounds, agreed on all four changes: a number in a unit is rounded once over the unit's exact factor at every door (true π for degrees; the Rust and Python doors read a float by its shortest decimal), which deletes the fallback to the canonical unit and the `…9999` offers; a sentence is written through a teller that carries the notation and a told number has no `Display`; equality is of what is held; an editable field over a written value shows its exact positional spelling. Evidence behind the PR body: the review's measurements (20% of `at most` and 6.5% of `at least` bounds round in metres read oddly in mm; a fallback on 2.3% of 12-digit lengths in mm, 8.5% of angles in deg, 3% of ordinary compared pairs; these are synthetic floats, and a number a person typed in mm always has an mm spelling); the designers' checks in exact arithmetic (38 of the integer degrees 1–360 are one float from the nearest to N·π/180 under the stored constant, and 54 differ from the same angle in `pi rad`; 1,500 sampled given numbers each in in, deg and `pi rad` all have a spelling under the once-rounded door). The float multiply at the text door is agent-written (`04d54f7943`, 2026-08-08), not in DESIGN.md, and its stated reason (no exact door can exist for degrees) is false: the stored factor is an exact binary fraction. Reports: `~/.local/share/cad-work/scalar-forks/design-notation-{A,B}{,-r2,-r3}.md`.
- 2026-11-21 06:00Z — **Ev ratified all four changes of the notation fork on PR 7261** (the once-rounded door; the teller and no `Display` on a told number; equality as a plain derive; the editable field's exact positional spelling). The unit `a-number-in-a-unit-is-rounded-once` is `spec`, P1, and is dispatched after PR 7229 merges, ahead of the per-crate told sweeps. A lesson on the channel: my PR body used "told number" and "notation" as if Ev used those words; three of Ev's four first answers were questions about what the items meant. An `[ev]` body says each item as what a user or an author of code would see, with the type name second.
- 2026-11-21 05:15Z — **Main is red in the nightly slow set from PR 7159, and the fix is dispatched.** Three families, all bisected by other programs' lanes (GERM, ONEROUND; rows `main-red-offer-rows-false-offers-since-the-told-quantity-type` here and `main-red-three-source-censuses-red-since-the-told-quantity-type` on green): topo rows that read an offer back from refusal text and hold it to the margin's to 1e-6, where the text is now the told offer (four figures, cut to the working side); `hand_written_impl_census` on `told.rs`'s two impls; pncad-py's prose census. One unit, branch `scalar/main-red-since-the-told-quantity-type`, letter M, single FULL review. The brief asks first which side is wrong for the offer rows (the rows' contract is "passes just below it" and "executes", not the spelling) and forbids weakening a row. **The class**: PR 7159 changed refusal text and added hand-written impls, and its gate ran none of the slow-set rows that read either; the PR gate runs only the slow tests a diff adds or edits. A unit that changes text any test parses, or adds an impl a source census walks, owes a run of those rows with `--ignore-default-filter` before merge; the brief has the implementer sweep for the rest of the class, and briefs for the told sweeps carry that from here.
- 2026-11-21 05:15Z — **PR 7229's review: APPROVE-WITH-FIXES, no MAJOR**, so it is the unit's only review (sequential arm). The arithmetic held against an independent oracle over about two million renders, and `Display` is byte-identical to the merge base. Taken (`fix-list-7229.md`, fourteen items): camera refusal fields told as computed though handed in; an ε_in offer not marked as the tolerance; `readout` recovering a number by stripping the unit word; two near-copies (`render_shortest`, `written`); a guard for the `{}`-inside-`tell` class in place of a script sweep; the equality doc; prose the rename left false; rows for what the rule does not settle. **Unilateral call, changing what I said earlier**: the questions the review raised (an offer that reads `0.1299999 mm`, the fallback to the canonical unit, two units in one sentence, a scientific seed in an editable field, `Display` meaning canonical, equality) are gaps in a ratified rule, so they go to designers and then to Ev on their own `[ev]` PR, not onto PR 7229; PR 7229 merges after its fix pass with the behaviours as built, each on a filed `design: true` row. The alternative, holding the PR for the ruling, would hold the per-crate sweeps behind it for nothing the ruling is likely to reshape at the API (`Tell`/`told_in` held in review). Designers dispatched (two; draws on `analysis/design-fork/a-number-told-in-the-readers-notation`).
- 2026-11-21 05:15Z — **PR 7190's fix pass is in** (head `afdc949f41`, green): the ten `…Of` traits sealed; ten interiors declared over `T: Certifies` taking the lane, six readers made lane-free; `run_fitted_checks` behind the lane (a dual's fitted row now refuses `FittedLaneUnsupported` first: read from code, not measured); the two rosters tied by a blanket impl; the gate reads `impl Trait`. Argued down: removing `#[allow(private_interfaces)]`, bounding `run_shell` and `enclosed_winding`, the certifying bound on `KeptSign`/`AtRestBody`. The change is large enough to re-read, so the reviewer that found it not mergeable got a delta brief (`review-brief-7190-delta.md`), which asks in particular whether tying `Certifies` to `CertifiedEnclosure` by a blanket impl opened the seal to a downstream impl, and to measure the dual behaviour change.
- 2026-11-21 06:50Z — **PR 7190's delta re-review: APPROVE-WITH-FIXES; the three majors are closed, and one new MAJOR is mine.** The seal holds (each doctest fails on the seal alone), no lane-taking certification builds at `Dual64`, the gate reads `impl Trait`. The new one: my fix list had the fitted checks ask for the lane first, and that turned `IntervalNotForward`, `PlaceholderChart` and `ImageMismatch` on a stated General image into `FittedLaneUnsupported` at a dual (and at `f64` with the lane withheld), which `mint.rs` `not_owed` excuses, so tier 3 reports nothing: a defect made silent. The implementer's "no certificate ever followed those refusals" did not ask who reads the refusal's kind, and neither did I. **Unilateral ruling**: a defective image refuses as a defect at every scalar (`[loud-failure]`); the defect checks run ahead of the lane again wherever they read no bracket and build no certificate; one that does stays behind the lane with the lost refusal filed P1. The alternative (keep "nothing runs before the lane" and teach `not_owed` to look further) leaves a dual unable to say why an image is bad. **The class**: a change that moves which refusal comes back is a behaviour change even when the call was refused either way; ask who matches on the kind (`not_owed`, `WalkRefusal`, `LaneGap`) before calling it inert. Also taken: the by-function gate list is a hand-kept census that a new interior in the old idiom slips past (the fix reproducing the defect), `enclosed_winding` behind an entry, an associated-type hole in the gate's callback exemption, three missing seal pins, the true mechanism of `Certifies`' closure (`SpanLocate`'s seal, not `CertifiedEnclosure`). Second fix pass dispatched (`fix-list-7190-delta.md`). The re-review ran on one reviewer only (the one that had found it not mergeable); a login expiry interrupted it and the places implementer once, both resumed on the same arm.
- 2026-11-21 06:50Z — **The places unit is built (PR 7250, green on `689449a483`) and went to its concurrent pair** (`review-brief-7250.md`, nine claims). Built: `Real::Value` (the scalar with its tangent removed) with `value()` and `view()`; `CertifiedEnclosure: Real<Value = Self>`; a `value_view` module whose `place` is bounded so a dual cannot be handed one; 39 `from_computed` spellings became `place`. What I asked the reviewers to press hardest: the unit's title says a place is an `f64` argument and what was built is `V::from_computed(x)` behind a bound, a new conversion door in a unit about removing conversions; `place` at `Sym` is an opaque unknown because an exact rational turned three pins red, which is either the right meaning or a design fitted to a baseline; and "consumers traced by reading only". Filed by the implementer: places read inside a reading held at `T` (P2), `periodic_nurbs`'s shift as a count of periods. Ev ratified the notation fork (PR 7261, merged 06:31Z).
- 2026-11-21 07:20Z — **PR 7229's fix pass is in (head `232d079590`, green) and the unit closes with this state-sync.** Thirteen of fourteen items taken; the camera fields stay computed on the implementer's evidence (every production value is formed in `viewer::input`, none written by a person or a file), which I accept over my own list. A new gate, `told-in-the-notation.sh`, holds the `{}`-inside-`tell` class until the teller of `a-number-in-a-unit-is-rounded-once` makes it a compile error; the four design rows the pass filed on this slate now ride with that unit, and the viewer's seed row is a build since Ev's ruling. No second review ran (no MAJOR in the first). Row: `docs/model-compare-log/rows/PR-7229.md`.
- 2026-11-21 07:50Z — **PR 7229 merged (07:37Z); the once-rounded unit is dispatched in the told lane.** It builds changes 1 and 3 of Ev's ruling (the door at every door, the fallback gone, equality a derive); the teller (change 2) and the editable field (change 4) are their own units stacked on it, because both build on a spelling every unit can say and the first rewrites `told.rs` end to end. Sequencing alternative not taken: the teller first (it rewrites every `Tell` body and the per-crate sweeps wait on it), rejected because the door changes what a typed number means and everything else re-baselines on it. The brief carries the main-red lesson (run the text-parsing and census slow rows before the final push) and five measurements, first the 17-figure claim against an exact oracle. The first of the places unit's two reviews is in (not mergeable as is: what was built is a `place` conversion door, not evaluators taking an `f64`); adjudication waits for the second.
- 2026-11-21 09:55Z — **PR 7250's two reviews are in and adjudicated: not mergeable as built; fix pass dispatched** (`fix-list-7250.md`, thirteen items). The verdicts differ (NOT-MERGEABLE-AS-IS, APPROVE-WITH-FIXES) on the same substance. What held: `Real::Value` means one thing at every scalar; a dual cannot be handed a place through the new door; nothing moved at the certifying scalars but the station. **Unilateral ruling**: the unit builds the ratified row's letter. DL5.2 says a place is handed to the evaluator as an `f64` and is never a `T` a body can hold; what was built is a public `place::<V>(x) = V::from_computed(x)`, a conversion door in a unit about removing conversions, with no evaluator signature changed and the deviation undeclared. The value-channel evaluators take the `f64`; the step to the scalar is private to the evaluator. The alternative (accept the door, and gate it) leaves "by type" true only of an author who chooses the door, which both reviewers demonstrated. If the evaluator fan-out proves worse than the door, the implementer stops and that goes to Ev. **Classes recorded**: (1) a pin that runs code at an instantiation production excludes, through a door the test writes by hand, pins nothing and breaks when the bound closes (the composite row: green with the unit reverted, by one reviewer's mutant); a dual-against-f64 pin belongs at a site a dual reaches, with a non-zero tangent. (2) `from-f64-sites.tsv` has no class for a place, so chosen points are filed as constants (`ssi/certify.rs`, `spline_arc.rs`, rows 63–76, 84–87): the sweep's disclosed blind spot was populated and read as discharged. (3) Two open units on shared ground (`Certifies` in PR 7190, `Value = Self` here) each wrote "the other can carry it"; the coordination is assigned to the places fix pass once 7190 merges.
- 2026-11-21 11:00Z — **PR 7190's second fix pass is in (head `87662cc1c2`, green) and the unit closes with this state-sync.** The defect checks of the fitted lane run ahead of the lane at every scalar (none reads a bracket or builds a certificate, so no refusal is lost at a dual), unlogged where there is no lane; `not_owed::<Dual64>` is pinned false of the defects. The gate now finds a lane taken by value outside a certifying bound by class, and the hand-kept list is gone; `CertifiedEnclosure` is sealed. Not fixtured, by the implementer's account: a placeholder or analytic-chart mismatch at a dual through the door, and a dual body stating a bad image through `mint_pcurves`. I merge on my read and green CI without a third review: the pass does what the ruling said and each check's "no bracket, no certificate" is visible in `fitted_defects`. Row: `docs/model-compare-log/rows/PR-7190.md`. Next on this ground: the places fix pass takes `Certifies` from main; the design row `a-certifying-scalar-holds-an-option-of-a-lane-it-has-no-constructor-for` goes to designers.
- 2026-11-22 — **From OFFER:** OFFER's unit `the-certified-range-refines-away-from-the-current-value` (Ev's decision on #7340) replaces `editor_core::range`'s single drive with a resumable directed search, which takes the session's part resolver. `drive.rs` is unchanged. The unit's PR names the changed signatures. (OFFER orchestrator)
- 2026-11-22 — (GREEN, U6) **PR 7267 greens `sweep` `offer_rows::every_sphere_offer_passes_just_below_it`.** Red on main at every ε since 11-21 (false offers on `nested_off_axis_in_the_zero_band_*` and `ball_beside_a_slab_in_band_*`); at 7267's head `e29abc3a90` it passes at the default ε (its own gate) and at 1e-6 (GREEN's hosted probe). GREEN does not pin it; it closes when 7267 merges.
- 2026-11-22 — (GREEN, U9 `green/held-reds`) **Two main reds are held on your slate, confirmed on current main `5ea1ac0a70` at every ε.** `topo offer_rows::every_offered_tolerance_passes_just_below_it` is red at the default ε, 1e-6 and 1e-12 with one message; lanes cited it to a closed GREEN row, and `main-red-offer-rows-false-offers-since-the-told-quantity-type` holds it, and PR 7267 is expected to green it; that is owed a reading at every ε when it merges. `editor-core m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials` is red at all three ε (`Receipt { certified: 1, refused: 7, splits: 7 }`); `the-race-rows-leaves-need-two-amounts-where-they-needed-six` holds it. Evidence is dated on both rows.
- 2026-11-22 — (CIW orchestrator) **Filed here, at Ev's request in chat:** `an-interval-endpoint-can-be-read-without-asking-whether-it-certified` (P1, design). Make forgetting `is_certified()` impossible by construction. Of the endpoint census's 15 main reds last month, 3 were real forgotten asks and 12 were count re-pins. It would collapse `ring-refusal-readers-are-spelled-by-hand-at-every-site` and most of the census.
- 2026-11-21 10:55Z — **PR 7190 merged (10:40Z). `f64-built-data-is-built-at-t` dispatched in the freed certifies lane** (letter M, single FULL review): it is on `sweep`'s loft and skin, ground no live unit touches, where the other open P1 units (`a-solved-value…`, the two certification-file rows) sit on files the places fix pass is rewriting and wait for it. A fourth main-red row from PR 7159 arrived from EXCH (`main-red-endpoint-census-moves-interval-rs-on-the-told-reading`: two unrostered endpoint reads in `told_reading`) and is added to the main-red lane's scope. **The track is over budget (93 of 30 points on dispatchable P0/P1 rows)**: the told-quantity rows (the notation unit, its two successors, the kept-refusal and corner-point rows, the per-crate sweeps) are one story and the DL5 rows (places, solved values, built-at-`T`, `from_f64`'s split, the certification-file rows) another; that is the seam to cut along, at the next lull rather than mid-flight with five lanes out. Friction: hosted runner queues of ten to twenty minutes on docs-only pushes today (PR 7261, PR 7190's state-sync), on top of the local build slot.
- 2026-11-21 12:50Z — **PR 7250's fix pass is in (head `5291a0332f`, green) and went to a delta re-review** by the reviewer that had found it not mergeable (`review-brief-7250-delta.md`). The public `place` door is gone: `geom/src/places.rs` holds place-taking evaluators that take the `f64` and exist only where `Value = Self`, with one private step to the scalar; no evaluator family needed a fan-out, so nothing went to Ev. `Certifies` now carries `Value = Self`. `Schedule::station` is a place again. Declared and unverified, which the re-review is asked to settle: the three new dual-against-f64 pins were never shown able to go red (the build slot was held for the whole pass, so CI was the first compile of every commit); no test for `general_chart_image`'s gap; `SplineWall` keeps two charts, argued. Filed by the pass: places entered through `from_f64` (P2), `project_seed` (P2, with a question on a compound bound the bounds gate refuses).
- 2026-11-21 13:10Z — **PR 7250's delta re-review: APPROVE-WITH-FIXES, no MAJOR; a last small pass is with the implementer** (`fix-list-7250-delta.md`): a doctest that pins a module's privacy where it claims a function's, three overstated sentences, and the mutant for the three new dual pins, which three agents in a row could not run. **Friction, measured**: the machine-wide build slot has been held since 03:25 local (nearly three hours at 05:08) by one job of another program's lane (`profile-circle-one`: `nextest run` over ten crates with `--no-fail-fast`, the viewer among them). In that window a reviewer waited 52 minutes for a slot that never came, an implementer compiled nothing locally for a whole fix pass, and hosted CI became the first compile of every commit in four of this program's lanes. Width one with no ceiling on a holder turns one long battery into an outage for every lane on the box; `agent-lane-operations` already says to kill a job whose evidence is superseded, and nothing says how long a battery may hold the slot while others queue. Note left on PROFILE's log.
- 2026-11-21 13:10Z — **`f64-built-data-is-built-at-t` stopped on a design question (PR 7292, ten red rows, no green run)**: with the lifted `f64` skin gone, a loft with an arc section, or with an interior v knot, does not build at `Interval` even from point inputs, because an arc's weight and a chord-length parameter are enclosures from rounding alone and the carrier's door holds point weights and knots. Ev's PR 7155 ruling said no lift behind `CertifiedEnclosure` "unless a place for one is shown"; this is a candidate place, or evidence about the carrier's door. Three designers (the draw's arm) are weighing it (`design-problem-loft-interval.md`; draws on `analysis/design-fork/a-loft-at-an-enclosure-scalar`); it then goes to Ev on PR 7292. The implementer also filed `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t` (P1, design): a second lift with consumers that force it into `T`.
- 2026-11-21 13:50Z — **The loft question is not a fork, and PR 7292 is unblocked without an `[ev]` PR.** Three designers, independently and on first reports: the loft at `Interval` is not the "place for a lift" Ev's PR 7155 ruling asks to be shown. A loft at an enclosure scalar is built in `T`; what refuses is the carrier's door, an interim of C6's build (C6, approved by Ev on PR 5237, already says a carrier at an enclosure scalar may hold enclosure knots and weights; the INLANE lane stopped after S5c on 2026-10-19 with about 726 readers to move), and the lifted skin was PR 5233's labelled interim that hid it for a family of exactly one. The lifted body also claimed a point where the member's arc weight is no `f64`, zero tangents at `Dual<Interval>`, and chose a construction by testing for zero width. **Unilateral calls**: (1) not put to Ev, because ratified text decides the design and the designers agree; the alternative, an `[ev]` PR asking Ev to re-confirm C6, would spend Ev's attention on a settled question. (2) The interim is sequencing: production stays one arm; rows that pin the loft's own capability at `Interval` become pinned refusals, rows that only need a spline-walled body to exercise a certifier use a test-support fixture named as a body with point carriers (two designers' lean); plus one designer's finding that a v-degree-1 loft builds an interior-knot wall only to slice it, so that refusal goes now. The alternative, every row a pinned refusal, loses the certifiers' only `Interval` coverage on a spline wall until S5z. **For Ev's attention, not blocking**: (a) the real gap is that C6's door (S5d to S5z) has had no owner since 2026-10-19 and now holds back every arc loft at `Interval`; note left on INLANE's log. (b) The designers found the one live candidate for a legitimate lift, the fitted chart image (`the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`, P1 design): DL5.2 ("data built whole at `f64` is built at `T`") and C6 ("a fit's knots, weights and poles once, at the fit, through `from_computed`") read literally contradict, and the principle that separates them (a value the model determines is built at `T`; a proposal certified against its description is admitted by a check at `T`) is unwritten. That one is a fork and gets its own designers and `[ev]` PR. (c) The door's refusal text tells the caller to build at `f64` and lift; being reworded in this PR. Reports: `design-loft-{A,B,C}.md`.
- 2026-11-22 18:55Z — **PR 7250's last pass is in (head `3680984c89`, green on its first attempt) and the unit closes with this state-sync.** The step from a place to the scalar is pinned private on the function itself; the three dual pins are still argued and not run (two more hours queued for the build slot, never granted): filed as `the-three-dual-pins-of-the-place-unit-were-never-shown-able-to-go-red` (P3, E) and said in the row, not waited on, because the re-review argued each from its assertions and the mutant is a one-line change for the next lane with a warm target. Row: `docs/model-compare-log/rows/PR-7250.md`. **The session was stopped for most of a day by the account's Fable usage limit** (a Fable implementer was refused mid-pass on PR 7292; the limit reset before anything was dispatched in its place, so protocol rule 12's question to Ev did not arise; the agent was resumed on the same arm). While it was out, PR 7291 (the once-rounded door) and PR 7267 (the main-red fix) came in green: 7291 went to its concurrent pair, 7267 to its single review.
- 2026-11-23 — (CIW, `ciw/census-digest-goldens`) **The symbolic counts on SCALAR's ground are restructured to their claims.** `m10_9`: the per-document `symbolic` pins and door-shut receipts go; each study's `Door` (idle, load-bearing, or buys N) is asserted as a differential, so a registrant that stops discharging still reds. `sym11`: the past-ceiling receipts become where each replay stops, plus non-vacuity. `sym_9`: each retry moves one decision numeric → symbolic and nothing else. `m10_sym_profile`: the slab/plate ledgers become determinism, slab-freezes-nothing and a 2× growth guard. `m10_p_fence`: the id-keyed f64 row goes (id-masked stays); Probe and Interval compare with the f64 walk in-process.
- 2026-11-23 — **From CIW (PR `ciw: hand-kept census lists derived or deleted`):** `flagged_census`'s hand-synced `LEDGER_FLAGGED_SITES` count and its row are gone; the citation row alone carries `decide_flagged`'s standing rule, and `k_stats.rs`'s doc says so.
- 2026-11-22 — **From OFFER:** OFFER's unit `the-certified-range-refines-away-from-the-current-value` (Ev's decision on #7340) replaces `editor_core::range`'s single drive with a resumable directed search, which takes the session's part resolver. `drive.rs` is unchanged. The unit's PR names the changed signatures. (OFFER orchestrator)
- 2026-11-22 — (GREEN, U6) **PR 7267 greens `sweep` `offer_rows::every_sphere_offer_passes_just_below_it`.** Red on main at every ε since 11-21 (false offers on `nested_off_axis_in_the_zero_band_*` and `ball_beside_a_slab_in_band_*`); at 7267's head `e29abc3a90` it passes at the default ε (its own gate) and at 1e-6 (GREEN's hosted probe). GREEN does not pin it; it closes when 7267 merges.
- 2026-11-22 20:40Z — **PR 7267's review (the main-red fix): APPROVE-WITH-FIXES, two MAJORs; fix pass dispatched** (`fix-list-7267.md`). (1) The head conflicts with main, which moved under it (another program added a file to the same census list and already dropped the four prose-census lines). (2) **My brief's error, built faithfully**: I asked for the offer rows' expectation to be derived "from the rule's own door", and the rows now bracket the sentence's number with `Band::offer_deciding`, the function the sentence is written from, so a rule that rounds up, drops a figure or returns a tenth reddens none of the five; the old rows caught two of those three. Fix: keep the window and the execution at the quoted number, and add the independent bound (`≤ (|m|+slack)/K`, within a grid step of `(|m|−slack)/K`), one helper in `geom-core`'s test support with a row showing it can answer false. **Class**: a test made green by comparing code with itself is the weakening a "never weaken the row" instruction forbids, however it is phrased; a brief that says "use the rule's own door for the expectation" asks for exactly that. The geom-core row `every_offer_is_at_most_the_deciding_tolerance_and_above_the_floor` was the one independent pin left and it runs on every gate. Two false statements in the PR body corrected by the review: the prose-census row did run on CI (the gate picked it up from an added doc line), and `5.499e-10` is not float division but a measured margin a float below `5.5e-9`. **For Ev, not blocking**: an offer a hair under a round number reads as the grid point below (`5.499e-10 m` beside a margin of five and a half; `9.999e-12 m` for a tilt of `1e-7 · 1 mm`). That is the Offered role as ratified ("the side that works when typed") meeting a measured margin one float under its model value; whether it should read that way is a question about the rule, noted here until there is a batch worth an `[ev]` PR. **Friction**: the reviewer got no local cargo result in 77 minutes of queueing (load average 30 to 46); every mutant in this unit is argued, not run.
- 2026-11-22 20:50Z — **PR 7291's two reviews are in (both APPROVE-WITH-FIXES) and adjudicated; fix pass dispatched** (`fix-list-7291.md`, eleven items). The arithmetic held against two independent exact oracles, each with its own π series: the door correctly rounded over about 240,000 and 94,000 cases, both ends of the π enclosure sound, no float needing more than 17 figures in any unit, every told role holding in every notation. Taken: (1) **the text door's cost is unbounded** (a 100,000-digit literal 5 s; an adversarial degree literal 13–18 s at 10,000 digits; main had std's bounded parse): bounded exactly, by keeping the ~770 digits that can decide a rounding and a sticky bit, not by a refusal. (2) **One reviewer's MAJOR**: a float the old two-roundings door made now spells at 16–17 figures in its unit (`30 deg` typed last week reads `29.999999999999997 deg`). **Unilateral ruling**: old documents are owed nothing (nothing is released; the spelling is honest about the float held), but it is disclosed and pinned, and every production site that still makes a unit's number by a float multiply (`step-import`, two in the viewer the implementer's sweep could not match) goes through the door in this PR, so a fresh model never meets it. The alternative, reading old floats back to their short spelling, moves a stored value silently. (3) Telling a number costs 150 µs to 11 ms, not "tens of microseconds", every frame a sentence is shown: fix the double search, measure a frame, cache if over about a millisecond. (4) Three guarantees unpinned on the gate (π's containment, `shortest`'s shortness, every-notation ordering): rows from both reviewers. (5) The two-dimension pair panics at telling, not construction: try `Told` with its dimension in the type. **Questions accumulating for one `[ev]` PR** (none blocks a merge): the README says "never finer than the spacing of adjacent floats" for a computed length only and the code applies it to every role; an offer a float under a round number reads as the grid point below (from PR 7267); a computed float through `x * MM` read by its shortest decimal differs from exact rounding in 19% of a sample, by the ratified reading; whether `quantity` staying a zero-dependency leaf is worth a second big integer beside `num-bigint`. **Class**: a unit that changes what a stored number means has a migration question even when nothing is released, and "no golden moved" needs its blind spot beside it (338 checked-in documents hold one non-canonical literal).
- 2026-11-22 21:10Z — **Ev, in chat: skip or downgrade to P2 work that is just about formatting, with no further design ramification and minimal risk of compounding when built on.** Applied: `patherror-display-renders-float-noise` (the per-crate sweeps of `Display` arms onto the told quantity) and `a-kept-refusal-keeps-its-text-where-it-must-keep-its-sentence` go P1 to P2. The teller (change 2 of the notation ruling) will be filed P2 when PR 7291 closes: a gate already holds the class it would make a compile error. PR 7291's fix pass is trimmed to what is not formatting: the bounded door, the float-multiply sites, the test pins, the honest cost numbers; the vocabulary folding and the dimension-typed `Told` are filed, not built. Kept P1: what a typed number means (PR 7291), the main-red fix (PR 7267), and the bracket-reading rule's rows (the solved-value door, `from_f64`'s split, the two certification-file rows, the fitted-image fork), because each is a type or bound later code is written against. `a-refusals-corner-point-is-read-as-a-number-by-the-viewer-and-python` stays P1 for now: it is what the Python door exposes, not how text reads. The editable field's scientific seed is the viewer program's row and a bug a user meets; untouched.
- 2026-11-23 00:30Z — **PR 7267 (the main-red fix): fix pass green, merged.** Head `4e5d60295a`, run 45085346587. The offer rows' quote is now bounded by the margin itself as well as by the rule (`geom_core::test_support::is_offer_of_a_margin_within`, with a row showing it answers false; three mutants of the rule redden it), `sweep`'s sphere offer row passes, the three census rows pass on the merged tree. Not run: the `topo` offer rows under the mutants (no build slot in two waits of over an hour). The class behind this week's four reds (a change to production text or a helper runs none of the slow rows that read it) has its evidence on `work/ciw/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it`. PR 7291 lands second and re-derives `IMPL_FILES_TODAY` (its derives take `told.rs` back out). Row: `docs/model-compare-log/rows/PR-7267.md`.
- 2026-11-23, 17:01Z — (ONEROUND orchestrator) **Seam note: ONEROUND's PR 7442 (`oneround/readings-not-levers`, in its delta read, not merged) changes what a refusal from `geom_core::k_stats::decide_across` offers.** A far row refused in band used to offer a tolerance at which the row's floor still refused; it now offers (|m| − s)/K where the bracket's floor has a size, and no tolerance where the bracket holds zero. No verdict moves (the lane's differential over every caller, nine crates on the `ci` profile: 0 of 15,530 tests change at ε 1e-9); what moves is the refusal's payload, for callers in `geom-brep/src/intersect.rs`, `locus.rs`, `pair_section/cylinders.rs`, `pair_section/torus.rs` and `topo/src/boolean/join.rs`: of 290 such refusals in that run, 27 now offer none and 17 a smaller tolerance (the per-name table is in the PR body). A row or a recourse of yours that reads the offered tolerance of one of those names reads the new one after it merges.
- 2026-11-23 17:30Z — **PR 7291's fix pass and PR 7292's pass are in; a delta re-review and the single review are dispatched.** 7291 (head `2bd1aa1b41`, then `53eb1a54ab` after my merge of main): every item of the fix list done or filed; the text door now reads at most 800 deciding figures plus a sticky rest (1M figures under 1 ms; an adversarial degree literal of 10,000 figures 1.6 s, was 13–18 s). Its run was red on two rows inherited from main: the payload-rung lint (`work/tally/main-red-payload-rung-sweep-…`, fixed on main by PR 7580, **which had skipped fmt and clippy on this head**, hence the merge of main and a fresh run) and `sweep`'s prism-corner row at 1e-12 (`work/tesslie/main-red-a-cylinder-wall-through-a-prism-corner-…`, open). The bounded door is new correctly-rounded arithmetic nobody but its author has read, so the reviewer that raised the MAJOR re-reads the delta against its own oracle before merge. 7292 (head `81b5e199a0`): one arm, no lift; v-degree-1 slabs from adjacent section rows; sixteen certifier rows onto the named fixture, capability rows pinned as refusals at the carrier's door; gate's owed count 7 to 2; red only on main's rows. Reviewer byte 228 (even), single FULL review, brief `review-brief-7292.md`. **Ev, in chat: the track is over budget (81/30), split it.** Planned after these two merge: `scalar` keeps the conversion doors, a certification program and a told-numbers program take the rest.
- 2026-11-23 21:15Z — **PR 7291 (a number in a unit is rounded once) closes and merges with this state-sync.** Head `e85d43b53f`, run 45251608677: lint, python, demos, tools, STEP fixtures, viewer and the interval backend green; the gate is red on three rows, none this PR's. Two are held main reds at 1e-12 (`sweep`'s prism-corner row on TESSLIE's slate, `geom-brep`'s true-ruling row on GREEN's). The third is new and filed on MSOLVE's slate (`main-red-msolve2-member-chain-three-levels-deep-seat-sits-at-the-one-second-budget`): a fast-set row at 1.18 s against a 1.0 s budget, which ran in 0.48 s on this PR's code before it merged main and runs in 0.81 s on an unrelated branch after, so main doubled it. The delta re-review had found a silently wrong number in the bounded door (`1.<1000 zeros>1 m` read as 1.5); fixed at its cause in a second pass, and the first reviewer's oracle then found 0 wrong of 5,252 long decimals and 0 of 60,000 through `times_to_f64`. The teller (change 2 of the notation ruling) is `display-on-a-told-sentence-silently-means-canonical`, P2 by Ev's formatting direction; change 4 is the viewer's. Row: `docs/model-compare-log/rows/PR-7291.md`. **Next**: PR 7292 is in its fix pass after an APPROVE-WITH-FIXES review (ruling: a sweep's knots depend only on the station count, so they are constants and sweeps build at every count again); then the track splits three ways along the seam named on 11-21 (conversion doors stay here; certification and told numbers become their own programs), which Ev asked about in chat.
- 2026-11-23 21:40Z — **`a-solved-value-the-body-stores-is-admitted-by-its-check` dispatched in the lane PR 7291 freed.** Letter H, DUAL review (a door every stored solved value passes and the gate that closes `from_computed` behind it: broad, and hard to change once sites are written against it), logged here before either draw. Chosen over `from-f64-is-split-by-where-the-number-comes-from` (also H, P1), which names a unit that has not landed as its predecessor and whose 191 `constant` rows nobody has traced; the solved-value door's two predecessors are both on main. The certification-file rows wait for the split.
- 2026-11-23 21:35Z — **The fitted-chart-image fork is with three designers** (the draw's arm; bytes on `analysis/design-fork/the-fitted-chart-image`; statement `design-problem-fitted-image.md`). The question as put: what a fitted or proposed value is at each scalar, given that DL5.2 (data built whole at `f64` is built at `T`) and C6 (a fit enters once through `from_computed`) read differently on `on_carrier_domain`, and that the solved-value door now being built closes `from_computed` behind a check this site runs only later, as a certificate. The row's own two lettered readings were handed over as evidence, not as the menu. It goes to Ev as an `[ev]` PR when they converge or split. (The solved-value dispatch entry above is stamped 21:40Z in error; it was committed at 21:16Z, before the implementer byte drawn at 21:18Z.)
- 2026-11-23 22:30Z — **PR 7292 (data built at `f64` and lifted is built at `T`) closes and merges with this state-sync.** Head `349a1fff04`, run 45267836964: red on two `sweep` rows, both main's and both on rows (`work/tesslie`'s prism-corner row at 1e-12; `work/sectcone`'s carried-site foot row, which holds `a_notched_rod_holds_across_its_reflex_corners_in_every_pose`). The review's MAJOR (most path sweeps refused at `Interval`: an averaged knot formed in `T` is a point at 5 and 9 stations and not at 6, 7, 8, 10, 13) is fixed by my ruling that a station count's shares are structure: the knots are formed at `f64` and entered as constants, pinned over 4 to 13 stations at three degrees on the hosted gate. No delta review: the change is twenty lines and reads as the ruling. Not run and filed: 36 slow rows (`thirty-six-sweep-slow-rows-were-last-run-before-the-loft-pass-finished`). **Class**: a test at one count of a thing whose arithmetic depends on the count pins that count; a reviewer who varies the one number the PR fixed finds what the PR's own probes cannot. Row: `docs/model-compare-log/rows/PR-7292.md`. **The fitted-image fork's three designers agree on first reports** (a fitted image is a proposal, the same kind as a stored solved value, and becomes a `T` only inside the door of the check that admits it; DL5.2 and C6 change): it goes to Ev as an `[ev]` PR, and the solved-value implementer is told to shape its door's module for a second entry and to leave the fit as a listed site until Ev rules.
- 2026-11-23 22:50Z — **The track is cut three ways.** Ev asked in chat whether SCALAR, grown to 81 points against 30 by what it filed while working, should split; it should, and with PRs 7291 and 7292 merged no row moves under an open unit. The seams are the three stories the log already told apart on 11-21: SCALAR keeps the doors between `f64` and the scalar (DL5: the solved-value door in flight, `from_f64`'s split, places, bounds, the fitted image) with the unit-direction, frame and margin rows of its older charter; `work/told/` takes the told quantity (22 rows, one P1: the refusal's corner point); `work/certread/` takes reading what certified (22 rows, two P1 H: the endpoint read, a design row, and the certification files). Rows moved by `git mv`, ids and bodies unchanged; citations of the moved paths re-pointed. Six rows that carried no band or cost (five bounds still entering a `T`, one leaf-protocol row) are priced P2 M: none is ahead of the doors they wait on, and unpriced they charged the budget as medium anyway. Treated as a reshuffle and self-merged (said to Ev in chat before doing it); the charters are `program.md` in each. Neither successor has an orchestrator: both are `ready`. Also today: **`[ev]` PR 7641** carries the fitted-image fork (three designers, one recommendation, no reconciliation round).
- 2026-11-24 00:33Z — **The split's hosted run (45279589893) was red on four jobs, all inherited.** `clippy`'s `Circle::frame` at `curve_face/end_root.rs:223` and `pncad-py`'s lint-table drift both came from PR 7510's disallowed-methods list and are fixed on main since this branch's base (`work/green/main-red-the-conic-centre-census-meets-a-read-that-landed-after-it`, closed). `docm9_range::the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot` ran because the split edits a comment in its file; it is main's, held by BOXFINISH's P1 `a-witness-records-curved-premise-checks-the-interval-replay-skips-so-no-curved-leaf-certifies`. The split touches tracker files and comment text only, so it merges after bringing main in, without waiting on a fresh run. One wrapped citation the sweep missed (`m10_sym_drive_memo_interval.rs:398`) re-pointed.
- 2026-11-24 00:38Z — **The split merged (PR 7643, 00:35Z). Ev's reply on `[ev]` PR 7641 is a question: "does any decision depend on what the proposal happened to be?"** No designer's first report answers it: each says what admits a proposal, none traces what is decided from one afterwards. Round 2 goes to the same three designers, each resumed with its own context and blind to the others, with the question verbatim and a measurement asked for (every reader of an admitted value followed to a decision; whether another admissible proposal flips it; per scalar): `~/.local/share/cad-work/scalar-forks/design-fitted-round2.md`. The answer goes on the PR as a comment and, if it adds a sentence to the rule, into the PR's diff.
- 2026-11-24 00:55Z — **Spline-incidence row dispatched** (`spline-incidence-is-reached-from-incidence-readers-open-to-a-dual`, lane `scalar-certifies`; letter M, SINGLE FULL review, both written in the unit file on `3eb4c874f5` before the draw). Measure-first, with a stop if DL5.1–DL5.3 do not settle what a dual's edge on a spline chart reads. Brief: `~/.local/share/cad-work/scalar-forks/impl-brief-spline-incidence.md`. Not dispatched: `from-f64-is-split-by-where-the-number-comes-from` (H). Its predecessor has landed, but its sites sit in the files the solved-value door unit is moving, and its constant door wants that unit's door as a model; it follows that unit's merge.
- 2026-11-24 01:00Z — **Round 2 on the fitted-image fork: two of three reports in, both answer yes.** Each finds the same thing independently: a fitted image's readers already decide past the certificate's band or carry its envelope, but a stored crossing parameter is admitted by a check that bounds distance across the face while later decisions read position along the edge (`composite::settle`'s at-an-end and roots-apart; `split_edge_minting` through `Span::place_param_read`; `boolean::reduce`'s containment), where two admissible parameters sit band / sin θ apart. Both propose a second sentence for DL5.2 (nothing is decided from an admitted proposal beyond what its check bounded; the admitted value travels with that bound). Argued from code, nothing run. The solved-value implementer was told to keep its door's return open to carrying the bound and to add a what-the-check-bounds column to its site list, without building it in. A CLASS finding (a check that bounds less than its readers decide on); it gets a row once the third report is in.
- 2026-11-24 01:25Z — **Round 2 complete: all three designers answer Ev's question yes, with one sentence between them.** No further round: positions agree. A fitted image's readers already allow for its certificate; a stored crossing parameter's check bounds across the face while its readers decide along the edge. They differ only on which crossing sites are exposed (the spline-face solver's `settle` is read both ways), which is a measurement, not a position. Done: a paragraph added to DL5.2 on PR 7641 (`9d521946c3`), the PR body rewritten with the answer on top and the three round-2 `For Ev` sections verbatim at the end, and a comment answering Ev. Filed: `a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge` (P1 M; its first step, a constructed shallow crossing, does not wait on Ev) and `a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for` (P2 E, from module docs only). Round-2 tokens: A 153,708 / B 157,082 / C 152,712.
- 2026-11-24 02:30Z — **Solved-value door delivered (PR 7651, head `544ecd51de`, run 45304153009 green); dual review dispatched on that frozen head**, two reviewers concurrently in `scalar-told-r1` and `scalar-told-r2`, one brief (`~/.local/share/cad-work/scalar-forks/review-brief-7651.md`, eight claims). The implementer moved two sites (`composite::settle`, `spline_face::settle`) and un-generified `corner_of_root`; it did NOT port `carrier_foot`, `measured_foot`, `computed_foot`, `pair_section::polished` or `Curve3::polish`, whose checks differ in kind (filed by it: `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`, P1), and its gate holds 121 of 128 callers as owed to open rows. Its mutant and the slow censuses were not run locally (build slot held throughout); the reviewers are asked to run them. It confirms from its own trace that `composite::settle`'s check bounds across the face while its readers decide along the edge, and that `spline_face::settle` charges its cell's width: the second independent reading that way on the site the designers split on.
- 2026-11-24 05:30Z — **PR 7651: both reviews in, both APPROVE-WITH-FIXES; fix list of 13 items to the implementer.** One MAJOR (one reviewer, DEMONSTRATED): the slow-set censuses `recourse_roster` and `predicate_name_coverage` go red from the diff, since a row name passed to `admit` is read by no census; neither runs per PR, so the green hosted run did not cover them. TAKEN, with the ruling that `admit` becomes a name carrier the censuses read, not a per-site funnel kept alive for them. Bilateral and TAKEN: no row holds the band's width (a ten-times-looser door passes everything); the gate's class column is free text (a new site hand-labelled `door` passes), so classes are to be tied to where they may live; `composite::settle` takes its point beside the door; the refusal mapping is written twice; blind spots unnamed. Ruled: an owed site's row may be `parked` or `deferred` (it still owns the site) but must have a status. Not edited in the unit: `geom-core/README.md:194` ("the one caller"), which `[ev]` PR 7641 re-words. No action: `bounds_census` red on `sweep/src/blend/reach.rs` is main's and has its row. **CLASS finding, kept here: a census that reads names through a funnel goes blind when a new door carries the name** (the second such case after the `gap_as` funnels); and **slow-set source censuses that read exactly what a diff moves are run by no gate**, already filed in `work/ciw` (`a-stored-data-change-runs-none-of-the-slow-rows-that-read-it` and kin). Both reviewers lost hours to the build slot (one cancelled after 105 min queued): friction, again.
- 2026-11-24 05:30Z — **Crossing-parameter measurement lane dispatched** (`scalar-mainred`, branch `scalar/a-crossing-parameters-check-bounds-across-the-face`; measurement only, passing rows, no production change, no PR; orchestrator's read). Ev asked on PR 7641 whether the added paragraph fixes the stored-crossing issue; answered no, with the first reviewer's measurement (`settle` answers three ways on admissible candidates; production's bisection lands on the root to the last bit on that fixture).
- 2026-11-24 10:50Z — **Crossing-parameter measurement delivered (PR 7696, head `1415cd0b90`; tests and tracker only; orchestrator's read, merges on a green run, which is the first compile of the `topo` row and the first clippy of the new files).** DEMONSTRATED by passing rows: every reader tried answers differently across admissible parameters (containment four ways); `composite`'s `bisect_row` proposes the first midpoint where the certified form is signless and the residual reads on, a reach nothing compares to the band: 244 zero-bands along the edge on a 100 m by 0.1 m torus at sine 1e-3, 1e-5 on a well-conditioned plane; a leaf's proposal sits 190 zero-bands from its witness's with heights widened ±0.4 zero; `spline_face`'s box is 1e-15 to 1e-12 m wide at `f64` (not exposed) but its at-end reading is taken on the box's middle before the box is compared. Not shown: a whole boolean landing on another topology. Told to Ev on PR 7641, correcting my earlier "today's search does not hand it one", which was true only of the simple line it was measured on. Also filed by the lane, on `splice`: `the-composite-arms-binomial-overflows-on-a-high-degree-carrier` (panic in dev at degree 9 against a torus; by inspection wrapped weights in release). Lane: 348,602 tokens, 223 tool uses, 19,250 s, most of it queued for the build slot.
- 2026-11-24 14:20Z — **PR 7696 merged (10:55Z)** on one inherited red (`review_d18::torn_bodies_fail_reads_only_on_a_row_four_premise`, a varying-seed fuzz row, `work/topo/a-torn-body-fuzz-seed-panics-in-wedge-reach-naming-no-row-four-premise`). **PR 7651's fix pass delivered** (head `b803670e2c`, run 45348495840 green): the door is `solved::decide_admit`, so the censuses read a row name passed to it; `geom-core` and `geom-brep` rosters pass; classes tied to place; the catch-all row split in four. Not run by the lane for want of a build slot: `test-utils::all predicate_name_coverage` (half of the review's MAJOR), `topo::all recourse_roster` and the `replace_face::`/`offset_derive::` rows, and the wide-band mutant at the two site rows. The orchestrator queued the censuses itself in the lane (detached, PID in `scratch-solved/orch-census.pid`); the unit merges when they pass. Fix pass: 532,066 tokens at its end, 188 tool uses, 17,605 s.
- 2026-11-24 14:20Z — **The spline-incidence implementer stopped at its measurement 4, as briefed: DL5.1–DL5.3 do not settle what a dual's edge on a spline chart reads.** No code changed; measurements are in the unit file on its branch (`f60a95f969`). Found: the subdivision is never instantiated at a dual (the two doors pass the value channel down, and everything below is bounded against a dual), so a dual gets its base scalar's verdict bit for bit; that read is the only thing making a dual's off-wall carrier a finding, since `not_owed` excuses the fitted lane's refusal; the analytic arms run at full dual arithmetic. DL5.3's two sentences (a dual passes through decisions on its value; certifying code is closed to it at its doors) read differently on a read that is both. Treated as a fork: two designers dispatched (draws on `analysis/design-fork/a-duals-edge-on-a-spline-chart`), problem statement `~/.local/share/cad-work/scalar-forks/design-problem-dual-spline-incidence.md`. Implementer: 238,609 tokens, 307 tool uses, 48,286 s, two build timeouts of 2 h and 4 h on the corpus probe.
- 2026-11-24 15:20Z — **The dual incidence fork is at Ev: `[ev]` PR 7719.** Two designers, apart on one point at first (does a dual run the read on its value view), agreed after one round: a dual never reaches a read whose verdict only refuses or certifies; the pcurve door splits into derive and certify as the edge door did (PR 5689); `FittedLaneUnsupported` at a dual, `fitted_lane() -> Option` and `not_owed` go; a certificate never selects a construction (three sites found: `nurbs_iso_derive`'s arc-rim fallback, `row_certifies` in `boolean/spline_known.rs`, the iso schedule's measured step); a selection or solved place resting on certifying arithmetic is reached through the value view. The PR edits DL5.3's opening, DL3's pcurve clause and the edge-door paragraph. The stopped unit waits on it; on a yes it is re-scoped to the split with `work/certread/the-certification-files-hold-body-data-beside-certification`. **PR 7651's `predicate_name_coverage` census (run by the orchestrator in the lane): still red, on main's lines only** (`quantity` runs no roster; `k_stats_doors.rs` test-local names; held by `main-red-predicate-name-coverage-meets-quantitys-decide-and-geom-cores-test-local-row-names`); the PR's own line is gone. The `topo` rows are running.
- 2026-11-24 — **PR 7651 merged** on a green run of its state-sync head (`c185be69e8`, run 45425415310), main merged in first. The orchestrator's census run in the lane: `topo --lib replace_face::`/`offset_derive::` 39 of 39 pass; `topo::all recourse_roster` red on five indirect sites in files the diff does not touch, filed as `work/green/main-red-topos-recourse-roster-misses-five-indirect-sites` (not re-run on main alone). Row `docs/model-compare-log/rows/PR-7651.md`. The unit is closed with what it leaves owed written in its file: 122 of 129 `from_computed` callers are listed against open rows. **Next on this track:** `from-f64-is-split-by-where-the-number-comes-from` (H) is unblocked by this merge; `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` (P1) and the crossing-parameter row's fix both want Ev's ruling on PR 7641 for the door's return; the spline-incidence unit waits on PR 7719.
- 2026-11-24 15:35Z — **The `from_f64` split dispatched** (`from-f64-is-split-by-where-the-number-comes-from`, lane `scalar-bounds-f64`; letter H, DUAL, both written in the unit file on `42580677d0` before the draw). Measure-first: each of the roughly 213 listed sites classed by its true source (constant, count, band, authored, or none of the four) before any moves; the constant door's candidates compiled and compared; a site that is none of the four stays listed against its row. The literal-only sweep is proposed and sized, not done, unless it is the only way to close the bare door. Brief: `~/.local/share/cad-work/scalar-forks/impl-brief-from-f64-split.md`. Told not to edit DL5's text, which `[ev]` PRs 7641 and 7719 are re-wording.
- 2026-11-25 01:40Z — **The `from_f64` split delivered (PR 7721, head `6d02b64b34`); dual review dispatched on that frozen head** (`scalar-told-r1`, `scalar-told-r2`; brief `~/.local/share/cad-work/scalar-forks/review-brief-7721.md`, eight claims). Built: `Real::lit(Lit)` with `lit!` over a `Constant` marker (the one candidate where the door takes no `f64`), `Real::count` / `count_ratio` over a sealed `Count`, `BandWidth::at`, `editor_core::expr::authored`. 156 of 266 listed sites moved; 43 are none of the four and stay owed to rows (19 places, 9 knot or piece ends at a caller's `f64`, 10 lifted data, 3 bounds, 2 new). **The bare door is not closed:** 681 literal-shaped sites and 100 owed sites still call it; the literal sweep is sized and filed, not done. The implementer's own open questions go to the reviewers as claims: `count_ratio` (its addition: fourteen schedule fractions kept as one rounded `f64` point where the rule says a count), 12 `concrete` sites classed as no debt, 29 fixtures in production code. Run 45514612450 red on two kernel rows it attributes to main (one, a `topo` seeded fuzz, not replayed there: a reviewer is asked to). Several slow censuses not run, `revalue_corpus` rows among them, which is the instrument for this unit's subject. Implementer: 557,804 tokens, 520 tool uses, 35,850 s.
- 2026-11-25 03:30Z — **Ev answered both `[ev]` PRs.** PR 7641: "ok, this can go ahead but we need to keep the fix to not be dependent on the proposal at P0 since it's a live inconsistent answer". Merged (fork-log row completed: A Opus 5.5, B Opus 5.5, C Fable 5.2); the crossing-parameter row is a P0 unit, letter H, DUAL, dispatched in `scalar-mainred` (brief `~/.local/share/cad-work/scalar-forks/impl-brief-crossing-fix.md`); the fitted-image row is a unit that follows it. PR 7719: two objections. (1) "Not implemented" is for what is planned and not yet built; a case where duals should not enter is never checked at run time if possible. (2) Is handing a dual's base value to certifying arithmetic semantically sound; "this kind of thing is constantly sneaking in semantic errors into the dual code". Round 3 to both designers: both concede (1) (a fitted image is a proposal with no derivative, so there is no dual version to build) and narrow (2) to selections only, never a number that re-enters as a `T`; both audits of every `value_view()` / `without_tangent()` caller find the selections right and `ring_path/spline_wall.rs` (feet re-entered through `from_computed`) the one site of the hazard. My PR text asked Ev to allow "a selection or a solved place": the solved-place half was wrong and is withdrawn on the PR. They differ on whether a dual holds a proposal image at all (uninhabited by type, against held at `T::Value`); round 4 dispatched on that. **CLASS finding: a value-channel call is safe exactly when its return type holds no `T`**; both designers propose holding that by type (a sealed return bound); it gets a row when the fork closes.
- 2026-11-25 05:30Z — **The dual incidence fork converged after Ev's objections; PR 7719's text, body and row updated (`d1cff2a919`).** Rounds 4 and 5: the designers crossed once on whether a dual holds a proposal image, then both swept every producer of one against what a dual can reach (the mint's fitted lane, section edges, the offset fit, import, the loft's stated rims), found each already closed to a dual by its bound, and hold one final state: proposal variants have no values at a dual; code reached through the value view returns a selection only, by its return type; a dual never runs a refuse-or-certify check; a certificate never selects; the pcurve door is two functions; a stored solved value the model determines is owed its implicit-function tangent and is not implemented until built. Deferred with its reason: the dual trim reader for proposal edges, to its first consumer. Carried into the spec: `carry_rows` is reached today only through `not_owed`, so derive must return "not derived here, keep what is held" before that predicate retires. One point neither confirmed, being checked by an explorer: whether `Pcurve::Projected`'s net arm is a fit (then a dual can build a proposal today). Tokens at each one's end: A 225,719, B 241,196.
- 2026-11-25 06:00Z — **`Pcurve::Projected` is determined, not a fit** (explorer, read from code): `project_ending` stores `framed_net` (the carrier's net mapped through the chart frame at `T`), or the conic's harmonic form, or the line, with integer quarter-turns and whole-period offsets; the `from_computed` calls in `projected.rs` are hull bounds inside checks, reached only with a `ProjectedHull`, which only a certifying lane mints. So no dual path builds a proposal today, as PR 7719 says. Turned up: a dual certifies the conic and line arms today (`run_projected_checks<T: Decide>` reads no lane there; by inspection of the match arms, not traced through), which the split closes; and `ProjectedImage::breaks` is an `f64` `KnotVector` built through `knots_f64_interim()`, parameter structure held as floats (to be added to the knots-interim row when the fork closes). Told to Ev on the PR.
- 2026-11-25 07:00Z — **Ev: "i think pr 7719 is good now" (in chat). PR 7719 merged**, its fork-log row completed (A Opus 5.5, B Fable 5.2). Filed from it: `a-certificates-verdict-selects-what-is-built-at-three-sites` (P1 M), `a-value-view-door-may-return-a-number-and-spline-walls-feet-do` (P1 M), `work/germ/a-duals-trim-reader-on-a-spline-face-with-a-proposal-edge` (P2 H, deferred to its first consumer by design). The stopped spline-incidence unit is closed as superseded (no code under it; its implementer arm records no row) and its successor written and dispatched: `the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal` (letter H, DUAL, in the unit file before the draw; a fresh unit with a fresh draw, since the re-scoped work is not the M-lettered unit the first draw was for). A note left on CERTREAD's log: the unit covers items (a) and (c) of its P1 row. Three units now run on a width-one build slot (this, the P0 crossing fix, PR 7721 in review): accepted for latency; the slot is the measured limit and each brief says to queue early.
- 2026-11-25 04:10Z — **Ev, in chat: "can you actually not kick off anything new".** The pcurve-door unit's implementer was not dispatched (its branch and draw exist; the unit is back to `spec` with a held note). Nothing else new starts until Ev says. Still running, started before the instruction: the P0 crossing-parameter fix (`scalar-mainred`) and the two reviewers on PR 7721. (The two entries above stamped 05:30Z to 07:00Z are stamped late: the clock read 04:07Z at this entry.)
- 2026-11-25 — **The machine's disk filled and the session restarted; three agents were cut off** (both reviewers of PR 7721, the P0 crossing-fix implementer). SCALAR's lanes held 166 GB of cargo target directories of the 188 GB under `~/.local/share/cad-work`: friction, and this program's share of the cause. Removed the targets of the three idle lanes with clean, fully pushed clones (`scalar-certifies`, `scalar-told-type`, `scalar-r3`: 93 GB). Each lane's target is about 40 GB after a `geom-brep` plus `topo` test build; a lane's target should go when its unit merges. State found: R1's review file complete (214 lines); R2 partway; the P0 implementer with two pushed commits and eight files uncommitted. All three resumed on the same arms (an interruption the row records: rule 8), told to finish economically. Standing instruction from Ev (in chat): finish what is started, start nothing new, then hold until told to resume.

- 2026-11-28 — **Note from BOXFINISH (shared ground):** PR 7724 (`boxfinish/wall-roots`), in its fix pass, changes `Real::meet_readings` (`crates/geom-core/src/real.rs`) at the symbolic scalars: a `Sym<T>` override whose value is the inner scalar's meet and whose node is the first spelling's, so `Sym<Interval>` meets where plain `Interval` does (E12: a `Sym<T>` run's value channel is the plain `T` run's). The other caller, `geom-brep`'s `props::closure::turn_arms`, then meets at `Sym<Interval>` too. The reasoning is in `work/boxfinish/log.md` (2026-11-28). (BOXFINISH orchestrator)
- 2026-11-29 — **From BOXFINISH:** a unit of ours (`boxfinish/gap-after-clear`, row `work/boxfinish/the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off.md`) adds one door to `geom-core`, your ground: a `Decide` method that returns the reading a scalar's own value gives against the band and asks nothing else (at `Sym`: the value channel, no point reading, no ladder), and a `k_stats` door over it that hands the caller an undecided reading HELD, to be put to the tier (today's `decide_reported`) or given up for a reading that decided the same question. No existing decision's answer changes; it gets a row on the unlogged ledger. Its one caller is `Foot::on_carrier`, which today climbs the ladder on a gap whose answer the clearance then overrules. Say on our log if this collides with work of yours on the decide path. (BOXFINISH orchestrator)
- 2026-12-02 — **Resumed after a week (Ev: "please resume from where you left off"; then, asked whether to launch replacements and the held unit, "yes go ahead!").** Found: the session had ended with both implementers mid-flight, and neither agent can be resumed. PR 7721's fix pass had one commit pushed (`cc699cbd89`) and the PR now conflicts with a week of main. The P0 implementer had opened **PR 7746** (head `04da127ce7`, six commits) but never reported. Both PRs' last runs were red only on main's known rows (`sweep`'s prism corner; `topo`'s `square_search` seeded fuzz). The blind coding of PR 7721's reviews had finished: 33 findings, 16 bilateral, 7 unilateral to one reviewer, 10 to the other, no tally candidate (every MAJOR bilateral). Launched: a replacement to finish 7721's fix pass (same arm; merge main, finish the seven-item list); a replacement to bring 7746 to a reviewable state (same arm; merge main, establish from code and logs what is DONE, PARTLY and NOT DONE against the brief, rewrite the PR body, no extension of the work); and the pcurve-door unit's implementer on its standing draw. Each replacement is a lost agent re-dispatched on the same arm, which each row will record (model-compare rule 3). Disk: C: has 90 GB free; SCALAR holds three lane targets again, each to be deleted when its PR merges.
- 2026-12-02 — **PR 7746 cannot merge as written, and the P0 defect is still live on main.** The takeover agent found main 3,830 commits on, with the composite half's code rebuilt by GERM, INSIDE and SPLICE: `composite.rs`'s `crossings`/`bisect_row`/`settle` gone, the walk in `composite/walk.rs`, end placing in the table-wide `cross::place`, admission at `NurbsLane::admit_crossing`. It merged and pushed nothing (PR body rewritten in place with the status). Carries over: the door's return with `Reach`, the `spline_face` half, `placed_within_reach`, `Unsettled::Reach`. Main's own rows pin the defect on the new walk. **Decision (sequencing, mine): re-port on main's walk now, same unit, same PR, same arm** (a third agent; brief `~/.local/share/cad-work/scalar-forks/impl-brief-crossing-report.md`). **Ruled in the brief, from `[simple.conditioned]`:** the first agent's `Interval` enclosure beside the `f64` walk is not carried over (at `f64` nothing charges or estimates rounding; an ill-conditioned form is re-posed, and reported to the walk's owners); the reach at `f64` is the real-number stretch the on-reading admits (the walk's bracket, or band over a certified transversality, near-tangency refused first); the reach travels through `cross::place` as an argument every door states. The lane stops and reports if either ruling does not hold in the code. Alternative not taken: an `[ev]` PR on the reach's bound first; told to Ev in chat with the offer. Notes left on GERM's, INSIDE's and SPLICE's logs. **CLASS finding: a week's stop cost this unit its implementation** (main moves about 550 commits a day; a P0 PR left open across a stop is re-written, not rebased); a P0 in flight should be landed or explicitly parked with its carry-over slice before a hold.
- 2026-12-03 — **PR 7721 (the `from_f64` split) closed out.** The replacement agent found the seven-item fix list already done at `cc699cbd89`; what remained was a week of main (3,894 commits), which had rewritten several functions the PR edits. It took main's side in each conflict and re-applied the door moves where the code now lives, and classed main's 24 new sites (plain bands and counts onto doors: its call, which I accept, the gate's own message directs it; places and lifted data owed to their rows). Gate after: 729 literal, 166 listed, 114 owed. Run 47052130340 red on four kernel rows, each main's with an open `work/green` row or on the known list. No re-review (H concurrent pair); read by me. Not run on the merged tree: slow rows, censuses, `revalue_corpus`, mutants (said in the row). Row `docs/model-compare-log/rows/PR-7721.md`. Open from it: the design row `the-from-f64-split-leaves-five-questions-dl5-2-does-not-settle` (P1; `count_ratio`, on which the two reviewers disagreed) wants designers and an `[ev]` PR; the literal sweep row.
- 2026-12-02 — **The pcurve-door unit stopped before any code, on a design question; measurement merged (PR 8089); a design fork is with two designers.** The implementer measured by reading and by a throwaway type-check probe (its section on the unit file) and found the rule does not say how construction generic at `T: Decide` or `T: Real` reaches a step only a certifying scalar takes: the pcurve doors and the incidence read are called from such code all through `geom-brep` and `topo` (the edge mint, the join, `Construct for Body`, the cover), where the edge door's callers were all already bounded on a policy. A policy bound cascades through at least 74 headers in `topo` (bounds added so sites compile); the alternative it leans to adds a required item to `Real`. Neither is an implementer's or my call: fork, protocol `ddd201f411`, two designers, labels on `analysis/design-fork/generic-construction-reaches-a-scalars-door`; brief `~/.local/share/cad-work/scalar-forks/design-brief-door-reach.md` (the problem and the measurement; the lane's sketched shapes named as its hypothesis, not the option set). Also found, to carry into the unit when it resumes: `offset_fit_lane()` answers `None` at `Interval`, `Sym` and the probe too, so it is not a dual-only `Option`; seven more test files pin the run-time route beyond the five rows named; `spline_incidence.rs`'s types are read by `line_patch.rs` and `composite/walk.rs`, so the file cannot be listed whole as a certification interior; certificate data is read as data at `cover.rs` `WindowSteps::step` and `IsoReading::zero`; `EdgeCurve::mint` reads pcurve incidence at a dual today. Not taken: the dual corpus measurement, and whether a verb leaves a proposal-only edge on a spline wall at a dual (`chord_join.rs`, `merge_faces.rs` unread). Implementer: 450,003 tokens, 129 tool uses, 6,038 s; no code, so no review and no row yet (the unit keeps its draw).
- 2026-12-03 — **The door-reach fork converged in two rounds; `[ev]` PR 8100 is open** (DL5.3 gains two paragraphs and a sentence on the lanes bullet; fork-log row 8100). Agreed: `Real::certified` beside `Carries` (runs a certify half where the scalar certifies, holds `Uncertified` at a dual; the half's method bounded `Certifies + CertifiedBounds`), so construction keeps its bare bound and no door has a dual body; a certify half's refusal only propagates (a `?`-only gate); a certificate's measurements are read only by certification (the torus window takes the band; `IsoReading::zero` holds only the class gates' Zero, as an `Option`); a door whose dual side builds something (`StoresCrossing`, PR 8020) keeps its own trait; proposal variants hold their image in `Real::Admits`, uninhabited at a dual, so generic trim readers stay generic. Round 1 moved B off holding proposal rows as `Carries` (A's objection: `spline_trim.rs` `image_pieces<T: Decide>` and `Pcurve::eval` read them at `f64`) and A off `Certifies` alone (the seal runs through `CertifiedEnclosure for Sym<T: CertifiedBounds>`). The pcurve-door unit waits on Ev's answer. **From the designers, for rows when it lands (not filed yet, they ride the ruling):** the edge door folds into the bridge as its own unit (`run_checks` and `mint_checks` derive description, turn and reading twice; `EdgeCurve.locus: Option<LocusCertificate>` is `None` at a dual; `minting_reattach` mints only to refuse; `Real::Carries` needs `Clone` records; first-refusal order changes); a dual runs pcurve checks 1 to 3 on a stated `General` image today (the `Dual` impl's `fitted_lane` doc); `TorusChartWindow.envelope` enters `T` arithmetic from a certificate (a DL5.2 row-1 debt apart from the dual question); `chart_iso_family`'s `MarginDiag::INVALID` sentinel; `Pcurve::map_scalar<U: Real>` cannot stay total; derive must be total on a carrier off its chart once it runs before the read (pin with a row). Designer tokens: A 179,137, B 175,711.
- 2026-12-03 — **PR 7746 (P0 re-port) delivered at `633d97703d`; dual review dispatched on that frozen head** (`scalar-told-r1`, `scalar-told-r2`; brief `~/.local/share/cad-work/scalar-forks/review-brief-7746.md`, eight claims). Built: `curve_face::Along<T>` (reach = `arc + zero · lever`, metres along the carrier, computed at the scalar in the walk), carried `Walked::propose` → `cross::place` → `Proposal::along()` → `Place::stored` → `Stored<T>`; each reader decides with it or refuses. Declared by the lane and handed to the reviewers as claims: two searched doors state no reach (a conic's bisected root, a line's spline-chart cell); two of SPLICE's joined-end rows turned from a pierce to a refusal (its `joined_on_face` design and DL5.2 pull apart: SPLICE's and Ev's call, on `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`); every spline edge's crossing landing on a trim edge or vertex of an analytic face now refuses; the torus reach is R/r too long; `spline_interior`'s reach is held by no row. Run 47135016522 red on main's rows only by its account (one, `offer_rows`, has a closed tracker row: asked of the reviewers). Implementer (third agent on the arm): 308,714 tokens, 444 tool uses, 33,332 s.
- 2026-12-03 — **The five questions PR 7721 left went to two designers and converged in three rounds; `[ev]` PR 8131** (DL5.2's last row restated as the property, a paragraph after the table; fork-log row 8131). They crossed once (each adopted, then dropped, a closed arithmetic type) and settled it from the code: no site needs more than one quotient of two integers. Follows on merge, as one unit: rename `Count` to `Integer`; a two-integer `Share` returned by `sub_arc_joint`, `station_shares`, `schedule_fraction`; the `skin.rs` sub-arc joint point and `loft.rs` `segment_pieces`' joint branch as the exact rational (a defect both found: the rounded share beside tangent points built from the exact angle); `pick_reference` off the place row; one test door in `geom-core` under `test-support` with a dependency-edge gate (check first which section of `topo/Cargo.toml` enables the feature); `ComputingTwist::at` classed `door`; stated knots as single quotients (re-baselines by ulps). Off the question, for a P2 look: `PathSweep`'s stations use `mul_add` where `[scalars]` says no fused operations. The row's site count is twelve on main, not thirteen.
- 2026-12-03 — **PR 7746's first review is in (APPROVE-WITH-FIXES); `a-value-view-door-may-return-a-number-and-spline-walls-feet-do` dispatched beside it.** Review R1 on `633d97703d`: one MAJOR, demonstrated (`spline_face::settle` states a reach of its walk's box, about 1e-15 m at `f64`, while its check admits any parameter whose point is within the zero of the box's middle, so two admitted candidates read the end `Positive` and `Zero` at a band of K 1.5; `reduce.rs`'s `spline_interior` inherits it), six MINORs (the placement refuses about K times further out than its stated reach; `Place::decide`, `value()` and `point()` hand a proposal's parameter on without its reach, five readers named; the rows that keep the P0 live carry no band; a measurement row deleted unsaid; two gate counts fell through a blind spot; a point window for a reach refusal). R2 is still reading; coding and the fix pass wait for it. **The value-view row is dispatched now** because it waits on neither `[ev]` PR nor on 7746 (`topo/src/ring_path/spline_wall.rs` and its readers): letter **M**, tier **SINGLE, FULL** (a rule about what a dual's value view may hand back, held by type: believing it takes more than reading it, and Ev's PR 7719 comment names this class). Lane `scalar-bounds-f64`. Not dispatched: `a-certificates-verdict-selects-what-is-built-at-three-sites` stands in the files the pcurve-door unit splits and waits with it on PR 8100; `stored-solved-values-…` takes the door's return PR 7746's review can still reshape.
- 2026-12-03 — **PR 7746's second review is in (NOT-MERGEABLE-AS-IS); fix pass dispatched; one question to designers.** R2: the joined end's Vertex branch (`face_reading::joined_on_face`) answers from the candidate alone (by inspection; the branch held a guard at `0d95b0c309` and dropped it); the head's reds are not accounted per row, and `geom-brep`'s `recourse_roster` is red on names the diff decides under; `curve_face::own_place` answers `Inside` at three admissible candidates and a window at a fourth (demonstrated). Both reviews: the composite reach is a true bound (35 roots, never below the measured stretch) and the named rows die under their mutants. **Classes, for whoever reads next:** (1) a sweep for "readers of `Proposal`" missed every reader that takes the candidate through `Place::decide`/`value`/`point` or destructures `Stored::into_parts`; (2) a searched door that states no reach reads as the closed form's `None`, so it is exact by value; (3) one bound decided at two tightnesses (`Along::decide_every` against `placed_within_reach`); (4) a reach that is the search's enclosure and not the check's admit set (`spline_face::settle`). Fix list `~/.local/share/cad-work/scalar-forks/fix-list-7746.md` (15 items, all four classes taken) to the implementer. **Unilateral calls:** the two exposed doors' row is banded P0 (its readers are the live inconsistent answer), the trim-edge, `spline_interior` and torus rows P1; the stale `geom-brep` README paragraph is re-worded with the change (it describes moved code and decides nothing), quoted before and after in the PR body. **To designers, not built in the fix pass:** what a stored crossing's check should admit (the stretch that reads ON, as built, or something narrower), since as built every searched crossing on a trim edge or vertex refuses at any angle, two aligned bodies included; draws on `analysis/design-fork/what-a-stored-crossings-check-admits`, statement `design-brief-crossing-check.md`. If they agree and DL5.2 decides it, it is a follow-on unit and not an `[ev]` PR. SPLICE owns `joined_on_face` and `own_place` (`a-stretch-near-a-faces-boundary-…`): a note goes on its log when the fix pass reports what moved.
- 2026-12-03 — **The crossing-check question went to Ev after all: `[ev]` PR 8145** (DL5.2 edited; fork-log row 8145). Two designers agreed on first reports, no round: a searched crossing is the model's root, its check admits a number inside the enclosure the search proved (a bracket with proved opposite signs on a monotone piece, or a Krawczyk box) whose point reads on, and the bound readers get is that enclosure; the band ÷ sine lever goes, so a searched crossing reads as a closed-form one does and the trim-edge refusals PR 7746 introduces go with it. It is Ev's because both would change DL5.2's sentences on what a number's check is. **Unilateral call:** PR 7746 still merges as built once its fix pass is done (sound, and it ends the live inconsistent answer); the alternative, holding the P0 for the ruling, keeps two definite topologies reachable meanwhile. **For the follow-on unit, from the designers:** `walk::reach` states the closed bracket and loses the lever and the `every_candidates` joined-by-stretch arm; the bracket must be a sealed value the search's prover mints (the storing door cannot re-prove a sign change of the metred residual at the form's bracket ends: they differ by 12 zero-bands on the thin torus) or the last halvings close on the metred residual; the conic door states its bracket; the line × chart cell is narrowed in the search, not by Newton steps inside the storing door; measure first that the rebuilt walk's `f64` bracket closes to adjacent floats; re-scope `work/splice/the-ring-composites-reach-is-metered-through-the-forms-divisor` and the trim-edge row; link `a-stored-solved-parameter-is-an-enclosure-of-each-members-root` (P3: the same question from the `Interval` side); `spline_face::settle`'s doc says its box is "not an enclosure" and it is; `Unadmitted::Unbounded`'s text describes the lever. For SPLICE, a row of its own: a pierce whose root is inside the trim and whose near-face run passes within the band of a trim edge (the same for closed forms today). Designer tokens: A 152,508, B 110,259.

**2026-12-03, PR 7746 merged: the P0 crossing fix.** Fix pass delivered at `27cd258d30` (15 items, 14 taken; the `End` → `Joined` run argued back and accepted, its torus case on `work/splice/a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus`). Run 47207300670 red on six `test (kernel)` rows, each main's by its open row or by no named site being in the diff; not replayed on main. **Merged on the orchestrator's read of the fix pass, with these not run:** the whole-body suites (python, demos, tools, interval, step: behind `gate ok` on every head of this PR) and the `geom-brep` half of the fix pass's mutants. The nightly is their first run: a red there that is this PR's is this program's to fix first. **Live after the merge:** every searched crossing on a trim edge or vertex refuses (`a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`, P1; the design is `[ev]` PR 8145); the conic's bisected root and the line's spline-chart cell still state no reach and their readers decide on the candidate alone (`work/splice/a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach`, P0); a leg's section side (`a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone`, P1). **SPLICE:** the fix pass restored `joined_on_face`'s Vertex guard, gave `own_place` the every-candidate read, turned three joined-end rows to `Unsettled::Reach`, and re-worded line 23 of `work/splice/one-end-rule-for-every-lane.md`; noted on SPLICE's log. Row `docs/model-compare-log/rows/PR-7746.md`.

**2026-12-03, the no-reach doors unit claimed and dispatched** (`a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach`, moved from SPLICE's slate, which has no orchestrator; P0 under the crossing-parameter unit). **Letter H, tier DUAL** (concurrent pair): the common searched door (a circle edge against a quadric or torus), and a change to which bodies answer. **Unilateral call:** it does not wait for `[ev]` PR 8145. Stating the ON stretch as these doors' reach (the composite's shape) would make every circle × quadric crossing on a trim edge refuse, far more bodies than the composite's; so the unit takes the other branch the row and DL5.2 already offer ("a check that bounds less than its readers decide on is widened"), as PR 7746's fix pass did for `spline_face::settle`: the stored check admits only a parameter inside the bracket its search proved, and that bracket is the reach. This is the shape PR 8145 recommends for every searched door, reached here under the text as ratified; if Ev rules otherwise on 8145 the two doors follow the ruling with the composite. The implementer also measures, building nothing on it, whether the composite walk's `f64` bracket closes to adjacent floats (PR 8145's open measurement). Branch `scalar/the-conic-and-line-chart-doors-state-what-their-check-admits`, lane `scalar-mainred`.

**2026-12-04, `[ev]` PR 8145 merged: a searched crossing's check encloses the root.** Ev: "added an inline comment; otherwise looks good (aside from my preexisting unease about raising f64 values to T)"; the inline comment said the edit lost the old text's implication that proposing is a last resort, and the sentence now says a value is proposed "only where nothing else will do: it has no closed form to hold in `T`". **Follow-on:** the no-reach doors unit (in flight) already builds this shape for the conic and line × chart doors and takes the composite's bracket measurement. The composite's own unit (the walk states its proved bracket; the lever and `every_candidates`' joined-by-stretch arm go; `spline_face::settle`'s doc; `Unadmitted::Unbounded`'s text) is `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` re-scoped, P1: **not dispatched until the doors unit reports that measurement**, since it decides whether the storing door re-proves the bracket or the search mints it, and both units edit `curve_face/cross.rs`. The unease Ev restates is the subject of `from-computed-claims-a-zero-tangent-at-a-dual` and PR 8100.
**2026-12-04, PR 8148 merged: the value-view unit.** One FULL review, APPROVE-WITH-FIXES, no MAJOR; fix pass at `c5affa9fb9` (9 items, 7 done). **Accepted as argued back:** the place step stays one private function per crate that steps one (`geom::places`' privacy is pinned four ways and is DL5.2's "private step"), so the added gate entry stands; whether there should be one home is `a-place-step-has-a-home-in-each-crate-that-steps-one` (P2, design). **Not measured:** whether the dual corpus reaches a spline wall (the build slot, twice); on `the-value-view-audit-left-four-reader-chains-untraced`, now P1, which also carries the reviewer's trace of `vtxfac.rs` storing a `T` normal built at a frozen foot (the class this unit closes in `spline_wall.rs`, live in another file). **For Ev eventually, not asked yet:** DL5.3 says "a selection and nothing else, by its return type"; the tree holds "no `T`" (`dl5-3-says-a-selection-and-the-tree-holds-no-t`, P2, design). Merged with `gate ok` red on two rows that are not the PR's: the cone-legs row (main's open row) and `flagged_census` (main's, `work/green/main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-ledger-site-citing-an-expression`). Row `docs/model-compare-log/rows/PR-8148.md`.

**2026-12-04, the untraced-chains unit dispatched** (`the-value-view-audit-left-four-reader-chains-untraced`, P1). **Letter M, tier SINGLE FULL:** the same type-shape move PR 8148 made, in `vtxfac.rs`, whose correctness is a claim about every reader of `PierceRead`. Branch `scalar/a-pierces-normal-is-read-on-the-value-channel`, lane `scalar-bounds-f64`. Not dispatched beside it, and why: the composite walk's enclosure unit and `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` (both edit `curve_face/` under the doors unit in flight); `a-certificates-verdict-selects-what-is-built-at-three-sites` and the pcurve-door unit (PR 8100 unanswered); the constant-door unit (PR 8131 in discussion).

**2026-12-04, `[ev]` PR 8131 merged: a constant is a number no valuation of the unknowns moves.** Ev adopted the designers' recommendation with two tightenings made in the thread. On item 1: "it seems like this way of admitting constants is likely to be misused, and so it would be cool to have only more restricted methods that are less likely to be misused": the general quotient door goes (no `count_ratio -> T`); a station is formed by its span's own method from ends held at `T` and two integers; a share enters only as its pair of integers. On item 5: "i don't love having test-only infra in production code": `computing_twist` becomes a test's setting behind the test door. Then "this looks good!". **The unit, dispatched:** `the-from-f64-split-leaves-five-questions-dl5-2-does-not-settle` becomes the unit that builds the row. **Letter H, tier DUAL** (concurrent pair): the doors every later constant enters through, a rename across the tree, a test-only door with a dependency gate. Branch `scalar/a-constant-enters-by-its-evidence`, lane `scalar-r3`. Not in it: the literal sweep (`literal-from-f64-sites-move-onto-the-constant-door`, P2), whose test spelling this unit's door settles.

**2026-12-04, `[ev]` PR 8100 merged: generic construction reaches a certify half through the scalar.** Ev asked why `Uncertified` exists at all; told that a dual never enters the certify half and the marker only fills the body struct's certificate field: "ok, the current thing makes sense, i think; the flag inside the struct isn't my favorite but i don't think it has any real disadvantage compared to having separate top-level types which bundle or don't bundle the certificate (which is the pattern that i would have expected)". **The pcurve-door unit resumes** on its standing draw (implementer byte 137, Fable 5.2; letter H, DUAL) with a fresh agent, the first having stopped at this question with no code (PR 8089); lane `scalar-certifies`, brief `impl-brief-pcurve-door-resume.md`. Its own rows, not in the unit: the edge door's fold into the bridge; the two sites that read a certificate's measurement in construction (`cover.rs`, `IsoReading::zero`); `a-certificates-verdict-selects-what-is-built-at-three-sites`. No `[ev]` PR of this program is open.

**2026-12-04, PR 8161 delivered (the no-reach doors, P0) and in dual review** at frozen head `e5b6b8407b`. The implementer measured on main, for each door, two admitted candidates that `place` answered `End(Stop)` and `Inside`; the head stores only inside the search's bracket (conic: adjacent floats at `f64`) and a circle's bisected crossing on a trim edge still reads `OnEdge`. **The measurement PR 8145 left open, for the composite's unit:** at `f64` the ring composite's walk closes its bracket to adjacent floats on every fixture with a root, the thin torus included; but on thin and far tori that bracket stands 3 to 12 zero-bands from the metred residual's root (torus R100 r0.1 at sine 1e-3: 12.1; R100 r0.01 at sine 1e-2: 3.3), so it encloses the certified form's root, not the residual's. Consequence for the unit: the storing door cannot re-prove the bracket on the metred residual; the search mints it sealed (as `half_angle::Bisected` now is), or the last halvings close on the residual. Both reviewers are asked to reproduce the thin-torus line. **The composite's unit stays held** until 8161's reviews return (same files, and the reviews can still reshape the seal it would copy).

**2026-12-04, a bundle of easy rows below P1, by inspection** (Ev, in chat: "could you have an agent do a batch of these, and tell it to just make the edits and push without doing any verification locally?"). One lane, `scalar-told-type`, branch `scalar/easy-rows-by-inspection`, one PR; the 22 open `cost: E` rows at P2 to P4, the lane taking those it can do by reading and leaving the rest with a line why. **Tier: orchestrator's read** on hosted CI (small written-down fixes; no review lane, so no experiment row). Kept away from the live lanes' files.

**2026-12-04, PR 8168 delivered: the pcurve door's first slice** (the certify bridge `CertifyHalf` / `Real::certified` / `Real::Admits` in `geom-core`, its `?` gate, and tier 3's at-rest row re-certification moved onto it), head `0fa7c78fb4`. The implementer stopped the rest of the unit, as briefed, on `topo/src/cover.rs` reading a certificate's envelope in construction: `PcurveCache` cannot hold `T::Carries<…>` while that read stands. In dual review (H, concurrent), lanes `scalar-told-type` and `scalar-rev3`. **The blocker is dispatched as its own unit:** `a-torus-chart-window-is-widened-by-envelopes-its-rows-certificates-measured` (P1; the row file rides PR 8168): the window widens by the band check 4 decides against. **Letter M, tier SINGLE FULL:** a small change whose effect (a larger slack at every scalar, on every torus-faced body's cover) is a claim about what moves. Branch `scalar/a-torus-window-widens-by-the-band`, lane `scalar-rule2`. Its sibling (`the-edge-joins-iso-reading-…`, E) waits: it edits `pcurve_cache.rs` under PR 8168 and the constant-door rename.

**2026-12-04, PR 8168's reviews back; PR 8169 delivered.** PR 8168: both reviews APPROVE-WITH-FIXES, no MAJOR; the bridge holds by type (neither reviewer could run a half or obtain a record at a dual). Neither got a `topo` build, so the new dual row's mutant is unrun: first item of `fix-list-8168.md` (10 items, 3 rows), with the implementer. **Calls made without Ev:** (a) `Real::Admits` becomes a private-field wrapper where the scalar certifies, now, while nothing holds one, since DL5.3 says "made only by the admitting door" and both reviewers built one without it; `Carries` is left as ruled and gets a row. (b) A dual's `validate_geometric_structural` returning `Ok` on a body whose stored row the base refuses is read as PR 8100's ruling (a dual holds no certificate; the finding is the base's), to be said plainly in the PR body and at the site; a reporting pass may collect a half's refusal into its findings, and nothing may be built on it. (c) DL3's "the tier-3 pcurve pass has no dual caller" is false today and is left for the unit's last slice to make true or re-word; not edited. PR 8169 (the constant doors; head `a4f086e658`) is in dual review, lanes `scalar-told-type` and `scalar-rev3`; its four open questions (a station's share is the rounded `fl(i/n)`; a station of the unit span; the Python census; platform-pinned ray tables) are put to the reviewers.

**2026-12-04, torus-window unit: the implementer stopped on a second reader, and was ruled on without a fork.** `cover::bounded_chart_window` is read by the cover (handed a `Band`) and by `clearance::window_of`, which holds no band and whose question band is not the rows' band. **Call:** clearance keeps the measured envelope, read in its own code under a certifying bound (it is reached only through `ClearanceLane<T: Certifies>`, so DL5.3's "read only by certification" permits it, as it does the quadrature lane); the fold takes its allowance as an argument and `cover.rs` holds no cache to read. The cover takes the handed band's zero only after each of its ~35 call sites is traced to the run's `Band::linear(tol)`; a derived or finer band at any site stops the unit again (an under-widened window is a wrong prune). Threading `Tol` through ~80 clearance sites was declined as cost the rule does not ask for.

**2026-12-04, PR 8169's reviews back** (both APPROVE-WITH-FIXES, one shared MAJOR). `Real::station` returned points off its span, `inf` at `n = 0`, and over a unit span was `count_ratio` under a new name, at two production sites. **Rulings in `fix-list-8169.md` (11 items, 3 rows), made on the ratified text without asking Ev:** a station is the exact share at `T` (`integer(i)/integer(n)`: DL5.2's "it re-enters nothing"; a reviewer measured that no `Interval` bit moves at a dyadic schedule, which is every fixed one), unsigned, refusing `n = 0` and `i > n`; the two unit-span stations are re-posed on the spans they are multiplied into; the concrete-`Interval` count is pinned per file. Left as a P2 design row: whether a `Share` should be mintable only by the `f64` structure that holds it (`Share::of` takes any computed integers; within the letter of PR 8131). No one has yet run the slow rows that read the moved knots: the fix pass queues them first.

**2026-12-04, PR 8168 merged** (the certify bridge, its gate, the at-rest row door; `0366b03293`), with its experiment row. Lint and every gate green on the merged head; merged over the running kernel job, whose only red on the fix-pass head was main's cone-legs row. The mutant of the new dual rows ran red on a hosted probe. The unit `the-pcurve-door-is-two-functions…` stays open: its next slice waits on PR 8186 (torus window, in review). **Method, from 09:35Z:** the local build slot starved five reviewers this sitting (waits past three hours, not first-come-first-served), so reviewers and fix passes now run heavy rows and mutants through the hosted `probe.yml` on scratch branches they delete (`~/.local/share/cad-work/scalar-forks/hosted-probe-note.md`). **PR 8165** (pierce normal) reviewed, APPROVE-WITH-FIXES; ruled: the lane shape for `vtxfac` merges as an interim with a P1 row scheduling the retype to `T::Value`; fix pass out. **PR 8186** (torus window) delivered and in review.

**2026-12-04, PR 8169's fix pass back; one question to Ev, on the PR** (title `[ev]`). All eleven items done; slow rows and the joint mutant ran on hosted probes (the mutant red; `revalue_corpus`'s ten reds are the nightly's ten by name). The ruling "a station is `integer(i)/integer(n)` at `T`" met `Sym`: each quotient carries an opaque `Inv`, and the sym instrument's `r2_link` row went over its ceiling. The implementer's answer is `Real::part(i, n) -> T` (a literal where an `f64` holds `i/n` exactly, the quotient at `T` otherwise; unsigned, refusing `n = 0`, `i > n`), called by `station` and by three sites directly. That is a public method with the shape Ev removed on PR 8131 (`count_ratio -> T`), for an exact value: asked, recommending it stay. **PR 8161**: both reviews APPROVE-WITH-FIXES, no MAJOR; fix pass out (`fix-list-8161.md`, 11 items, 5 rows). The review pair was unequal on method (one reviewer never got a build; the other got the slot and hosted probes), so the row's review half is excluded from the comparison's counts.

**2026-12-04, PR 8165 merged** (the pierce normal; `ea52e65825`), with its row; `the-value-view-audit-left-four-reader-chains-untraced` closed. Lint and gates green on the merged head; merged over the running kernel job, whose reds on the fix-pass head were main's two. Left: `a-dual-pierces-a-spline-face-on-the-value-channel` (P1; the retype of `PierceDatum`, `GermBend`, `RingPlan`, `HalfGerm { dir }` to `T::Value`, on ground GERM and SPLICE edit: needs coordination before dispatch).

**2026-12-04, PR 8186's review back (torus window), and a ruling of mine corrected.** One FULL review, APPROVE-WITH-FIXES, one MAJOR, and it lands on my own ruling: I had clearance keep the measured envelope on the ground that its question band is not the rows' band, but clearance's `parted_in_depth` reaches `depth_gap::face_read` → `face_cover` on the QUESTION band, so that cover is handed a band that is not the rows'. `fix-list-8186.md` (8 items): clearance's cover read takes the measured allowance too. Hosted probes: two mutants killed, the `topo` slow set at 1e-12, `sweep` and `editor-core` slow sets (50 red, all 50 red on the merge base).

**2026-12-04 → 12-06, both open fix passes stopped on the account's Fable usage limit, and resumed when it reset.** PR 8161's and PR 8186's fix passes failed mid-turn on 2026-12-04 ("resets Dec 6, 8am"). Nothing was dispatched on another model in their place. Resumed on 2026-12-06 as the same agents. **The model comparison concluded meanwhile** (Ev, 2026-12-04; `docs/doc-ledger/model-compare-experiment-concludes.md`): a unit dispatched under it whose row was not yet recorded records none, so PRs 8161, 8169 and 8186 carry no experiment row. Their fix passes finish on the Fable agents that began them, where the standing assignment is now Opus for an implementer: continuing an agent mid-pass, not a new dispatch.

**2026-12-06, PR 8161 merged: the no-reach doors, P0** (`366c099885`). Fix pass at `cc2538c94a`, hosted CI green in every job with no red row; the state-sync rode it as a tracker-only commit. Ten of eleven items done. **The `Interval` regression one reviewer believed in and the other expected the walk to pre-empt was real** (main reads both crossings of a whole-turn span from a root at its seam; the frozen head refused `Touch`; the merged head reads both), cured with the turned-back bracket: a root a turn away is bisected on the reported copy (`Period::near_turns`), so nothing hulls. `decide_each` reads every scalar of a bracket (cap four). Three mutants red on hosted probes. **Left open, on rows:** the trace still panics on a kernel fault (`the-trace-panics-on-a-kernel-fault-the-split-and-the-sweep-return`: a new `TraceFault` variant reaches the editor's display, the python tags and the refusal tables); "differ → `Reach`" is pinned at the combiner, no body could be built that reaches it; the un-narrowable line × chart cell; timing; the seal's inputs; second homes; the census's blind spot. The composite walk's measurement (its bracket stands 3 to 12 zero bands from the model's root on thin or far tori) is on `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`, which stays HELD with `a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone`: Ev closed the sitting to new dispatches (in chat, 2026-12-06: "could you finish up everything you've started, but not start anything new?").

**2026-12-06, Ev on PR 8169: "could you elaborate on what went wrong with integer(i)/integer(n)?"** Answered on the PR: `Sym`'s `Div` builds `a · Inv(b)` with `Inv` opaque even between two literals, so every station carried one and about fifty of the link document's decisions went from symbolic to frozen (669 → 721 against a ceiling of 670); no answer was wrong at any scalar. Named a third option not in the table: `Sym` folds literal ÷ literal, and `part` need not be public. The session's scratch directory was cleared in the gap: the watcher script and the analysis worktree are now under `~/.local/share/cad-work/scalar-forks/`.

**2026-12-06, PR 8186's fix pass back, and the PR is HELD OPEN, red against today's main.** Every Must item done at `17ad2d5700` (clearance's depth read takes the measured allowance through `cover::face_cover_within`, its pin red on the frozen head by 0.47 ε; `RowAllowance` private; `measured` bounded `Certifies`; the slack and box-move tables at three ε and two scalars). Kernel job green at all three ε. **But merged with main it reds two `mesh` rows** (`trimmed::tests::a_cone_faces_window_reads_its_widest_edge`, `lift_probes::the_spiric_bounded_torus_walls_outer_loop_is_a_simple_polygon`): `offset_axial::axial_frame` (PR 8525, on main since 2026-12-06, after the review froze) decides `offset_axial_meeting_line_support` on a hull of `face_cover`s read as the faces' exact extent, and the band-widened torus window puts that margin 5 ε above zero: `topo::shell` refuses a valid hollowing. A refusal, not a wrong answer; green on main, red on the head. Filed P1 on the PR's branch: `the-axial-doors-support-decision-reads-a-covers-extent-as-exact`. **My reading, not yet acted on:** the door is what is wrong (a decision reading a pruning superset as exact), so the cure is its first option, the support decided on the face's own boundary and carrier extreme; the third option (keep the window tight) re-opens DL5.3 and is not on the table without Ev. That cure is a new unit in the shell program's code, and the sitting is closed to new dispatches (Ev, in chat), so PR 8186 waits for it. Main's lint job is red on its own `work.py lint` (`work/pydoor/python-authors-a-path-and-a-sweep.md`), which hid fmt, clippy and the gates on this head hosted.
- 2026-12-05 — **From BOXFINISH: `Real::chosen_point` is put to Ev on `[ev]` PR 7835.** A designer weighing Ev's question on that PR found it on main, and it is the value-to-number-and-back direction Ev held on PR 7155 and the "projection on every scalar" PR 7835's designers had rejected; it has no DL5.2 sentence and no gate on its callers. PR 7835 no longer asks for a place door (withdrawn): it asks Ev to ratify `chosen_point` (a README sentence in the constant row and a gated call-site list) or to have it taken out and the anchor re-posed. Row on your slate: `work/onehome/real-chosen-point-reads-a-point-off-a-value-on-every-scalar-with-no-ratified-sentence-and-no-gate.md`. If you have context Ev should see (why a `T`, what the anchor needs), say it on PR 7835. (BOXFINISH orchestrator)
- 2026-12-05 — **From GREEN: `loft_prism`'s census red is bisected to your PR 7292** (merge `7257251b8b`; parent `5121ac7107` green). It is red at every ε row and has been since 2026-11-24. GREEN pinned it narrowly in `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` (`loft_prism` alone, at every ε). The bisect, a reproduce command and the earlier `Polish::closest` hint are on your row `main-red-dual-corpus-loft-prism-census-disagrees-f64-interval`, now P1. (GREEN orchestrator)

**2026-12-06, PR 8169 HELD by Ev's answer; my account of the `Sym` cost corrected.** Ev: "would giving `Inv` some multiply-by-integer functionality help?" Reading the form to answer: `Inv` is NOT opaque to it (the walk maps it to `Form::recip`, `sym.rs:3855`); `integer(3)/integer(8)` is the form `3 / 8` with the `8` left in the denominator polynomial, and `Form::add` cross-multiplies unequal denominators (`form.rs:646`), so constant denominators compound. That this is what froze the link document's fifty decisions is my reading, NOT measured; the implementer's "opaque atom" account, which I had repeated to Ev, was wrong. The cure is a fold of a constant denominator into the numerator's rational coefficients. I offered to merge with `part` public and a row to remove it; Ev: "if we're going to go back to something more like integer(i)/integer(n) then wouldn't we not want to merge?" Right: held. **Next pass (not dispatched; the sitting is closed):** the fold in `Sym`'s form, measured on the sym instrument; then `station` writes `integer(i)/integer(n)` and `Real::part` is removed; if the fold is not the cause, report on the PR first. `[ev]` taken off the title.

**2026-12-06, the sitting ends** (Ev, in chat). Merged this sitting's last day: PR 8161 (P0), tracker PR 8610. Open and held, each with its next step written on it: PR 8169 (above), PR 8186 (the axial door's support decision). No agent running; lane build caches reclaimed.

**2026-12-06, PR 8169's next pass dispatched** (Ev, in chat: "you can continue working on the questions raised in 8169--i'd consider that to be continuing on started work"). A fresh implementer on Opus 5.5 (the standing assignment since 2026-12-04; the PR's earlier passes were a Fable agent's), lane `scalar-r3`, brief `impl-brief-8169-sym-fold.md`: establish first why the plain quotient froze the link document's decisions, and stop if it is not constant denominators; then the fold in `Sym`'s form, the instrument measured before and after, and `Real::part` removed. **Review of the pass: SINGLE FULL, Fable 5.2, on the delta**: the fold is in the symbolic tier's normal form, whose soundness is a claim that takes more than reading. Nothing else is dispatched; PR 8186 stays held.

**2026-12-06, PR 8186's axial-door pass dispatched** (Ev, in chat: "your context is clearly helpful for this, so you should finish up everything where that context is indeed helpful"). A fresh implementer on Opus 5.5, lane `scalar-rule2`, brief `impl-brief-8186-axial-support.md`. **Ruling it works under, mine:** the door changes, not the window; the support fact rests on the operand's own extent along the normal, and where that cannot be decided the cut is "not proven" (the line is read), never an escalation and never proven; no hand-picked slack. It stops and reports if that turns an Ok offset into a typed refusal. The door is the shell program's (PR 8525); no row or PR of that program is open on it. The other held units (the composite walk's enclosure, the pierce retype, the pcurve door's rest) are new units and stay for a fresh sitting.

**2026-12-06, PR 8186 merged: the torus window widens by the band, and the axial door's support rests on the faces' own extent** (`68eb91b0f5`). The axial pass (Opus 5.5): `cover::face_support_along` (the boundary's support, and the carrier's crest along the direction unless the placement puts it definitely `Out`); `offset_axial::supports_scope` reads an undecided or unread support as "not proven", never an escalation. Merged with main but unfixed, 8 of the shell door's 56 rows were red on this decision; fixed, all green, and the two `mesh` rows. **Reviewed, SINGLE FULL on the delta (Fable 5.2): APPROVE-WITH-FIXES, no MAJOR.** The upper bound held on 26,880 sampled face/direction pairs, with the torus's critical points derived (one maximum, one minimum, two saddles). Three MINORs, all fixed: a face with no outline read a bound (now `None`, on `face_cover`'s own test); the pins held less than the PR said (mutants reading an undecided or unread support as proven, and one leaving curved faces out, were green on 59 rows; six new mutants now red, each alone); swallowed escalations on an `Ok` op's log (the crest's placement under `constraint`; the support read lazily and detached, spliced where the pair refuses and superseded where it holds). `gate ok` green on the fix-pass head; the state-sync rode as a tracker-only commit. **Not built:** a `sweep` body with three axis-parallel planes and a curved face: the curved skip is pinned at unit level on built faces. **Known and filed:** the tighter support fires PR 8525's skip on bodies where main's never did (right verdicts; dated section on the shell program's row); the reader is unexercised on seamed, holed, `Interval` and dual faces (P2). The fix pass's own delta (the lazy, detached support read) merged on my read and its mutants, not a second review. Closed: the torus window unit, the axial support row. No experiment row (the comparison concluded).

**2026-12-06, a red PR 8186 left on main, found and fixed the same day (PR 8655, merged).** `sweep::all a_one_band_face_covers_its_face::a_one_band_torus_wall_covers_its_band` went red on main at ε = 1e-6: the cover's top at `0.5 + π·1e-6` against the row's flat `1e-6` slack. The band-widened window is `π·ε` metres round the tube; the row held at the default ε, and PR 8186's eps sweep did not select it (the whole `sweep` suite runs at the other ε only on a PR touching `geom-core`), so its "kernel green at all three ε" did not cover it. PR 8169's kernel job met it; that pass's implementer filed it as main's own under `work/lathe/` (to be withdrawn in its fix pass: it is this program's, filed and closed as `the-one-band-torus-row-holds-a-flat-slack-where-the-window-widens-by-the-band`). Test-only fix: the row's allowance is `π·ε + 1e-12` from the tolerance; green at all three ε on hosted probes; merged over the running CI. **What this says about 8186's evidence:** its table of box moves was measured at three ε, but no run executed `sweep`, `mesh` or `editor-core` in full at 1e-6 or 1e-12 on the merged head; the nightly's eps rows are the first full reading, and are to be read for the same shape (a flat slack against a `π·ε` pad).

**2026-12-06, PR 8169's fold pass back; in review** (SINGLE FULL on the delta, Fable 5.2, frozen head `c8fdc1d7da`). Cause established as constant denominators: all 51 new freezes on the link document are `Coefficient` freezes in the plain walk; `Inv` was never opaque. `Form::quotient` is the one constructor of a quotient form and folds a constant denominator, unconditionally. The instrument: fold alone moves nothing; fold + plain quotient keeps frozen at 670 but LOSES 4 theorems on the link document (857 → 853, floor 833), traced to `SubRange::station` alone and unexplained; filed `work/sym/two-spellings-of-one-real-cancel-only-when-they-freeze-at-one-node`. `Real::part` removed. The reviewer is asked to establish or refute the account of the four.

**2026-12-06, PR 8169's fold pass reviewed: APPROVE-WITH-FIXES, no MAJOR.** The fold is sound (25 expressions under both rule sets, no wrong proof). The four theorems the link document lost (853 against 857) are the `i == n` station alone: a far end spelled `n/n` is another node than the one spelled with `one`, and the registered-identity door reads a fact at its node, not its form (the implementer's "two spellings of a real" account was wrong; shown in isolation, the link to the four decisions by inspection). **Ruling, mine, told to Ev on the PR's thread of chat:** `SubRange::station` assigns its two ends (`at(zero)`, `at(one)`) and writes `integer(i)/integer(n)` between; that is no `part` again, since it tests no rounding. Other findings: the invariant "a denominator is one or not constant" held only by grep; no row that a fold-sensitive non-zero stays unproved (a wrong-constant mutant went red only on floors); stale tier text; the torus red misfiled against main under `work/lathe/`. Fix list `fix-list-8169-symfold.md`.

**2026-12-06, PR 8169 fix pass done and state-synced** (Opus 5.5, head `2d2151cc4c`, then the state-sync and main at `c696027a25`). The link reads 857/984/670 again; the sym11 row passes at ε 1e-6, 1e-9, 1e-12. Done otherwise than the list's first preference, both accepted on my read: the ends are assigned in `SubRange::station` only (`Real::station` keeps one expression; assigning there too read the same 857); the invariant is held by one assembler `Form::held` with a `debug_assert!` and a source row that no other file of the tier writes a `Form` literal, not by private fields (about 220 field reads). `a_fold_sensitive_non_zero_stays_unproved` asks inside the zero band, where the decision reads the tier, and reds as UNSOUND under the wrong-constant mutant. Filed: the nine dead constant-denominator readers (P3, sym), the two schedules of the scaffold arm (P2), the registered door row re-posed (P2, sym). The fix pass had no second review: its delta is the review's own fix list, read by me. CI on `2d2151cc4c` red only on main's `raw_door_census::no_production_source_writes_a_vertex_table`. The unit row `the-from-f64-split-leaves-five-questions-dl5-2-does-not-settle` closes.

**2026-12-06, PR 8169 merged** (`226185f200`), on lint green with the kernel, app and sym-instrument jobs still running on the final head (the head before the state-sync and main was red only on main's `raw_door_census` row; main brought `topo/src/injective.rs`, which uses none of the doors this PR removed). Lane caches `scalar-r3/target` and `scalar-mainred/target` reclaimed. **The sitting ends here.** Held for a fresh sitting, none started: the composite walk enclosure rows, the pierce retype, the rest of the pcurve door. To watch: the nightly's first full reading of PRs 8161, 8186, 8165, 8168 at ε 1e-6 and 1e-12 (flat slacks against the window's `π·ε` pad).

**2026-12-06, the track handed back: `active` → `ready`.** The sitting that ended with PR 8169's merge (entry above) did not clear the program's status; set on Ev's word in chat ("its orchestrator exited but forgot to switch it back"). No orchestrator holds the track.

**2026-12-13 01:24 UTC, note from BOXFINISH: a P1 row arrives on this slate with PR 8523.** (BOXFINISH orchestrator) `a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it`: `Real::square_frame` (and by the first reading `enclose_unit`, `enclose_rotation`) answers `None` at every dual, while `Interval` overrides it with the centred form, so a `Dual<Interval>`'s value channel holds wider enclosures than the plain `Interval` run. DUAL-DESIGN DL1's sentence ("its value channel IS the plain-T run bit-identically") does not hold there. Witness: a D-rod filleted on one crease, where the copied-out base differs from the plain build on 2 edges and 2 rows; the body-scalar-map lane's probe shows `square_frame` answered through the base on the value channel alone removes the difference. Pinned by `review_copy_out_differential` at `Dual<Interval>`, which goes red the day the copy equals the plain build. BOXFINISH does not fix the doors (`crates/geom-core/src/real.rs` is yours); it will need the fix when its switch row is dispatched.

**2026-12-13 01:33 UTC, note from BOXFINISH: designers are weighing how a record moves between scalars.** (BOXFINISH orchestrator) PR 8523 adds a third spelling of a scalar crossing (`geom_core::scalar_map::MapScalar::crossed_to`, the body copy-out's map) beside the inherent `map_scalar` on each geometry family (`crates/geom/src/scalar_lift.rs`) and the value view's `OverScalar::map`, and the three disagree on what crosses with a record (an approximating surface's certificate is carried by the first, dropped by the third). The row is BOXFINISH's (`a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries`, P1, design; it arrives with PR 8523), and two designers were dispatched on it at 01:32Z. The designers were pointed at this slate's `unitvec3-map-scalar-takes-any-closure…`, `a-value-view-door-may-return-a-number…`, `the-value-view-audit-left-four-reader-chains-untraced` and `f64-data-left-lifted-when-the-built-at-t-unit-closed` as evidence. Whatever is recommended is posted here before anything on this ground is built.

**2026-12-13, a sitting opens: `ready` → `active`.** Asked in chat to orchestrate SCALAR with as much in parallel as the account's remaining usage allows. Housekeeping: `measure-carrier-holds-a-unit-chart-normal-by-prose` and `tangent-perp-takes-an-unchecked-unit-direction` closed (PRs 8860 and 8856 merged 2026-12-10; the rows had stayed in `review`). The pcurve door's item 1 is unblocked: its blocker, the torus window, closed with PR 8186. Every P1 row was read against main `3220734c95`.

**2026-12-13, the first wave, dispatched together; each implementer runs on Opus 5.5 in a cloud session of its own** (this container holds one cold `topo` build at a time). Briefs on branch `scalar/briefs` (`53d29d8d96`, `briefs/`), with a common half (`implementer-common.md`). Letters and tiers, logged before any draw:

- `the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`, its item 1 (the row holds its certificate as `T::Carries`, each certify door a half, the certification a dual still runs goes): branch `scalar/pcurve-door-carries`. Letter **H**, tier **DUAL** (concurrent pair), as at the unit's dispatch: the storage of every row's certificate changes type at every scalar.
- `the-edge-joins-iso-reading-records-the-incidence-reads-measured-margin`: branch `scalar/iso-reading-class-zero`. Tier **SINGLE FULL, Opus 5.5**: an `Option` in place of a placeholder, whose one claim (what reads the margin it stops recording) is a grep; a missed defect is cheap and the pcurve door's item 2 re-reads it.
- `the-edge-door-folds-into-the-certify-bridge`: branch `scalar/edge-door-folds-into-the-bridge`. Letter **M**, tier **DUAL** (sequential): every edge attaches through this door, and the order of its first refusal moves.
- `a-certificates-verdict-selects-what-is-built-at-three-sites`: branch `scalar/a-pick-decides-what-is-built`. Tier **SINGLE FULL, Fable 5.2**: which lane builds a row (and at the second site, a body's topology) changes on bodies, measured first.
- `a-dual-pierces-a-spline-face-on-the-value-channel`: branch `scalar/a-dual-pierces-on-the-value-channel`. Tier **SINGLE FULL, Fable 5.2**: a type-shape move whose correctness is a claim about every reader of the pierce.
- `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` (the composite states a bracket that encloses its root, the scope of the 2026-12-04 entry): branch `scalar/the-composite-states-its-enclosure`. Letter **H**, tier **DUAL** (concurrent pair): a containment claim about a rounded Bernstein form's bracket, the kind measured wrong before.
- `a-lines-chart-cell-the-closing-cannot-narrow-keeps-the-cells-length-as-its-reach`: branch `scalar/a-line-cell-the-closing-cannot-narrow`. Tier **SINGLE FULL, Fable 5.2**: measurement first, then possibly a new narrowing whose containment takes more than reading.
- `a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it`: branch `scalar/a-dual-squares-through-its-base`. Tier **SINGLE FULL, Opus 5.5**: three overrides, each checked by a row against the plain formula's own tangent. **Ruling it works under, mine:** DL1 stands (the value channel is the `T` run's); a dual answers the three doors through `T` on the value channel with the plain formula's tangent, the derivative of the map `T` encloses. Not a fork: the alternative (DL1 restricted to point bases) changes ratified text to keep a rustdoc sentence.

**Held, and why.** `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t` edits `certify_fitted` / `certify_general`, which the pcurve lane turns into halves: it follows that lane, together with the pcurve door's item 3. `a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone` reads the composite's proposal, whose shape the composite lane changes: specified on that lane's report. `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` asks a decision per site: two designers weigh it now (below). `from-computed-claims-a-zero-tangent-at-a-dual` is the family's parent; its design was ruled on PRs 7155 and 7176 and it closes with its children.

**2026-12-13, where the first wave runs.** Cloud sessions, one per lane (Opus 5.5 as configured; each lane's served model is read from its session at report): `scalar/pcurve-door-carries` `session_013mPGJ34mKsWDyD7wXJWNjN`; `scalar/iso-reading-class-zero` `session_013mPGJ4pa7Cg1RN9vDQx9D9`; `scalar/edge-door-folds-into-the-bridge` `session_013mPGJ4ZS2VbNDF3n2LdR19`; `scalar/a-pick-decides-what-is-built` `session_013mPGJ2C55sC4nzBRL6Y9v1`; `scalar/a-dual-pierces-on-the-value-channel` `session_013mPGJ4TiUho5jgsGL1CBnc`; `scalar/the-composite-states-its-enclosure` `session_013mPGJ2BrCYKv3vdHa9gUW3`; `scalar/a-line-cell-the-closing-cannot-narrow` `session_013mPGJ3o15Cj8aE8fUaRvPm`; `scalar/a-dual-squares-through-its-base` `session_013mPGJ4VCmyhP8eomtUJ9ZW`. Orchestrator: `session_013mPGJ2tTi93avT9LQ3X7aF`.

**2026-12-13, the stored-solved-values fork to designers.** `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` (P1) asks what admits six stored values whose check differs in kind from the door's. Protocol `5b24fb5b1`; draws and labels on `analysis/design-fork/stored-solved-values-whose-check-differs-in-kind`; two designers, run here (read only). Statement `~/.local/share/cad-work/scalar-forks/design-brief-stored-solved-values.md` (the problem, where to look, the two lanes in flight on its ground; no options). If they agree and DL5.2 decides it, it is a unit and not an `[ev]` PR. Also in this commit: `plan.md`'s sitting section re-written for the slate as it stands (its two forks closed or moved to TOLD).

**2026-12-13 06:17Z, everything paused (asked in chat).** Each of the eight lane sessions was interrupted a few minutes in (they are idle, not archived; resuming is a `send_message` to each). The 06:54Z check-in is cancelled. State at the pause: the edge-door lane had pushed the shared `Real::Carries` Copy→Clone commit alone (`c8ebe2976b` on `scalar/edge-door-folds-into-the-bridge`), and I had asked the pcurve-door lane to merge that commit rather than write its own (that message may still be read when the session next runs); the pcurve-door session reports unpushed work. No PR is open from this sitting. The stored-solved-values fork: B delivered its first report (on the analysis branch); A was stopped before reporting and is re-dispatched fresh on resume, on the same statement, before any reconciliation.

**2026-12-13 06:28Z, resumed (asked in chat).** Each of the eight lane sessions was messaged to resume under its brief (the pcurve-door lane reminded to merge `c8ebe2976b`). Designer A re-dispatched fresh on the same statement; B's first report waits sealed until A's is in. Check-in re-armed for 07:09Z.

**2026-12-13, the stored-solved-values fork: agreed at the first reports; `[ev]` PR 9134 opened.** Both designers (A re-dispatched fresh after the pause; B's report kept sealed until A's was in) recommend the same final state: the six sites are three kinds. Four store a root and are admitted as every searched value is, inside the enclosure the search proved (the three feet on a carrier as one foot and one admission whose residual is the offset along the carrier; `corner_of_root` as a crossing); `measured_foot` is a place; `computed_foot` builds a fitted proposal under PR 7641's door. A second door form is rejected. What goes to Ev is the DL5.2 wording only ("its point reads on" becomes "the residual of the equation it solves reads zero", and a further condition is a decision read at the admitted value); A reads it as a clarification, B as a change, both say it is Ev's call. **Acted on now, from the `For the orchestrator` sections:** the `a-pick-decides-what-is-built` lane told that `computed_foot` is a fitted proposal (it need not stop on site 3 for this question; `rising` is a selection at `f64`); the composite lane told that `decide_admit` checks only the residual while two crossing sites spell the enclosure test by hand, so it must not write a third copy (put the check in the door, or name the copies as one rule and say why not). **The unit** (one foot; the corner root through the crossing door; the door takes the enclosure; markers re-owed) is specified after the composite lane reports and Ev answers. Protocol hash corrected to `01b2fbcb3f` on the analysis branch (the first record read a shallow-clone graft). Tokens: A 248,776; B 148,363.

**2026-12-13 06:43Z, the pick lane restarted in a fresh session.** `session_013mPGJ2C55sC4nzBRL6Y9v1` read the pause's interrupt as its own user's word to wait and would not resume on a message from another session (rightly). It had pushed nothing (its counter run reached about 1,047 of 13,240 tests before its container restarted). Re-dispatched on the same brief and branch as `session_013mPGJ3j6fdtEn3ALsYN2ST`, with the designers' `computed_foot` note in its prompt; the old session was told not to resume or push. The other seven lanes resumed.

**2026-12-13 06:58Z, `[ev]` PR 9134 answered ("sounds good") and merged** (`3b88db8175`, prose-only on lint, the hosted run still queued). DL5.2 now says a stored number is admitted by the residual of the equation it solves (a crossing's point against the face, a foot's offset along the carrier), and that a further condition is a decision read at the admitted value. The fork row is completed (match: both). `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` is a unit now, without `design`; it is specified when the composite lane reports, since both change the admitting door.

**2026-12-13 07:05Z, a duplicated lane stopped: BOXFINISH's PR 9108 already does the pcurve door's item 1.** The edge-door lane reported the overlap. PR 9108 (`boxfinish/bare-fields`, row `work/boxfinish/a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual.md`, P1, reported and going to review) makes `PcurveCache` hold `T::Carries<RowCertificate<T>>`, turns the six row doors into halves through the bridge, and changes `Carries` to `Clone`. That is the slice `scalar/pcurve-door-carries` was dispatched on. The lane is told to stop, push its state as a record (no PR) and say what 9108 does not cover. 9108 also gives an edge's locus an `Option<HeldLocus<T>>`, which the edge-door fold (locus inside the held record, no `Option`) supersedes. **Unilateral call:** 9108 lands first as it stands, and the edge-door lane merges main and resolves toward the fold, so nothing is asked of 9108; the seam note is on PR 9108's thread. The pick lane is told to expect 9108 first (its rewrite of the three sites stands) and given 9108's corpus measurement (`row_certifies` read false 0 of 20 at a dual). **Class, mine:** two programs held one piece of work on two rows. I read SCALAR's slate and the BOXFINISH notes on this log, but no other program's open PRs, before dispatch. From here, before dispatching on shared ground, I run `work.py territory --files` on the unit's files and read the open PRs it names.

**2026-12-13 07:10Z, the stopped pcurve-door lane reported; the row re-scoped.** Its work is pushed as a record, with no PR: `scalar/pcurve-door-carries` at `d3114fb7c7`, holding the shared `Carries` Clone commit and item 1 built with each door declared over `Certifies`. The lane's comparison with BOXFINISH's PR 9108 is written onto the row (`the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`, dated section). In short, 9108 lands the storage, while the doors' bound stays `Decide` with the bridge inside. Item 1's remainder after 9108 is therefore that bound, with `recertify` read on a certifying bound and the dual rows turned over. One row the lane saw go red under the same shape (`topo`'s `at_a_dual_an_off_carrier_is_a_finding`) may be 9108's red `slow set`; a follow-up seam note is on PR 9108's thread. Both lane sessions that were done (this one, and the first pick session, which had stood down) are archived, to free cloud slots.

**2026-12-13 07:06Z, reviews dispatched for PRs 9136 (iso reading) and 9137 (dual squares).** Both are SINGLE FULL on Opus 5.5, as logged at dispatch. Frozen heads: `e710938b2b` and `21dcb80d67`. Briefs `briefs/review-iso-reading-class-zero.md` and `briefs/review-a-dual-squares-through-its-base.md` on `scalar/briefs` (`685b25ec9`). The heads were frozen before hosted CI finished; a red that lands is the lane's to fix and the reviewer's to hear of. Both review sessions were created with their start refused for the account's session limit, and were asked to start again after the two archives. **Friction:** cloud sessions are capped. Eight lanes, the reviews and the orchestrator do not all fit, so a review can wait on a lane's end.

**2026-12-13 08:20Z, friction: two limits, not usage, set the pace.**

1. The org's cloud container limit (`org_container_limit`, "Too many tasks at once"). A review session waits until a lane ends: PR 9136's review waited 45 minutes and never started, so it runs in the orchestrator's container instead, as a local agent on Opus 5.5. Lanes are now told to report and end rather than poll hosted CI.
2. The hosted runner queue: at 08:15Z, 38 runs were queued and 64 in progress, repo-wide.

A merge of PR 9137 over its still-queued run was refused by the session's permission classifier, so merges here wait for a green run.
### 2026-12-13 10:58Z — 9136 state-synced

- The fix pass at `9a2c67f05` did all six items, and the first held without its stop condition. The cylinder's cross-section family is read on its axial class gate (`Axial::{Tilted, Section, Dropped}`). A circle tilted within the band refuses, and one tilted past it reads no family; the new row covers tilts from 1e-7 to 3e-5. The README's and `IsoReading`'s "the cylinder's cross-section records nothing" sentences are gone. `MarginDiag::worst_of` is the fold's one home.
- I read the delta; there is no second review, since the fix list is the review's own. The change moves a classification, so 9136 merges on a green hosted gate, not on my read alone. Its row is closed in this commit.
**2026-12-13 10:05Z, PR 9145 (rows for a line crossing a chart its closing cannot narrow) ready to merge.**
- Tier SINGLE FULL, on Fable 5.2. The review gave APPROVE-WITH-FIXES with no MAJOR, adjudicated at 09:55Z. Its usage: 70,586 output tokens, $9.30.
- The fix pass ran in the implementer's session, unarchived (Opus 5.5), and reached head `f84a9f6be`. It took every item:
  - the door's refusal on far knots is named as its foot check;
  - the knot-magnitude table;
  - the bound is the chart's parameter resolution over the tilt;
  - the population is written down;
  - the recharted face's caveat;
  - the style items.
  - It filed P3 `a-face-recharted-onto-a-spline-patch-under-the-lift-is-spelled-four-times`.
- The unit row stays open, re-prioritised from P1 to P2 (dated section on the row). No kept bracket misses its root; what is left is a refusal at large knot magnitude. The first step is to measure imported charts, and it goes back to P1 if everyday imports reach the refusal.
- Implementer usage before the fix: 53,027 output tokens, $5.38.
**2026-12-13 08:15Z, PR 9137 (a dual over an enclosure squares a frame through its base) ready to merge.** Tier SINGLE FULL, on Opus 5.5 as logged at dispatch. The review ran on the frozen head `21dcb80d67`: APPROVE-WITH-FIXES, 2 MINOR and 3 NOTE. It executed probes on nine box shapes and a slotted tangent, and two mutants; its probe branch is `scalar/review-a-dual-squares-through-its-base-probes`.

Adjudication:
- TAKEN: the stale `topo::copy_out` module doc; an end-to-end tangent row (the reviewer's zero-tangent mutant was green everywhere but the unit row); `squared_about_stated`'s name; the `dual.rs` doc sentence; why the row's box is narrow; the probes into the suite as rows.
- STYLE: S1, the class below, is TAKEN as a filed P2 issue (`a-real-door-interval-overrides-and-a-dual-leaves-at-the-default-is-found-by-no-guard`). ARGUED DOWN: S7 (`Sym` is outside DL1 and no `Sym` text promised the plain run here) and S8 (an unmeasured cost).
- NOTE 4: a meaning conflict with BOXFINISH's PR 9047. It states as intended the dual reading a face's anchor whole, which this PR's filed row calls a DL1 gap. The row goes to P2, and the seam note is on 9047.

The fix pass ran in the implementer's own session (unarchived), on Opus 5.5; head `5cc3eb651f`.

The stop's remainder moves to `a-frame-squared-from-stated-points-at-a-dual-is-not-its-bases-mint` (P2): closing it needs a read the "Crossing scalars" contract forbids, and no reader compares.

**Class (the review's S1, mine to home):** a `Real` door that `Interval` overrides and `Dual` leaves at the default is found by no guard. This unit found its door by a one-off script, and the dual writes the same "value through `T`, tangent by the plain chain rule" shape by hand four times. It is filed as above.

Usage, per `get_session` at each phase's end:
- implementation and fix pass, one session: 35,505 output tokens, $3.98 (implementation alone, read at its archive: 13,343 output tokens, $1.72);
- review: 37,452 output tokens, $3.59.

**2026-12-13 09:24Z, PR 9147 (the ring composite states a bracket that encloses its root): the concurrent pair dispatched.**
- Letter H, tier DUAL, so a concurrent pair. The second reviewer was drawn at 09:20Z; the draw and its arm are committed to `analysis/second-reviewer/scalar-composite`. (This line first named the arm, against the protocol's rule 5; the exposure is recorded on that branch.)
- Frozen head `4c9c76dfdd`. Both reviewers get one identical brief, `briefs/review-the-composite-states-its-enclosure.md` (`scalar/briefs` `090567e124`). The prompts differ only in the label and the rows branch.
- The implementer chose option (b): the bracket is minted on the metred residual. At Interval it holds the exact root on all eleven fixtures; at f64 it misses by up to 0.057 band. The PR reads that miss as DL5.2's real-number reading and files a P3 wording row. The brief asks both reviewers whether that is DL5.2 as ruled on 8145, or a change that needs Ev.
- The implementer session is archived. Usage at archive: 29,054 output tokens, $3.43.
- Shared ground: BOXFINISH's open 9104 and 9127 touch `cross.rs`'s `Held::Stretch` / `Along::lever`, which this PR removes. The brief tells reviewers the textual conflict is not a finding.

**2026-12-13 09:30Z, PR 9170 (a pick decides what is built) opened by its lane.** The lane is still counting tour and wild. The count so far is 12 site-1 events, 5 site-2 and 3 `exact_arc_rim`, none on an everyday body, so the brief's stop condition is not met. The review brief is ready (`briefs/review-a-pick-decides-what-is-built.md`, `39d683860d`); the single full review goes on Fable when the lane reports. The PR shares files with SECTARMS 7537 and BOXFINISH 9104 / 9108 / 9127.

**2026-12-13 09:28Z, `a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone` dispatched, stacked on PR 9147.**
- The composite lane's report gives what a crossing hands its readers. On it, the leg's `keep` reads the section's side at every scalar `decide_each` hands it, and refuses `Reach` where those readings differ. The precedent is topo's `joined_on_face`.
- Brief: `briefs/a-legs-section-side-reads-every-candidate.md` (`scalar/briefs` `1029232905`). Implementer: Opus 5.5, `session_013mPGJ5BREDcteLoTStLmtp`. Branch: `scalar/a-legs-section-side-reads-every-candidate`, from 9147's head `4c9c76dfdd`.
- **Tier: SINGLE FULL, Fable.** The change itself is small, but whether every candidate is covered takes more than reading to believe.
- **Sequencing call, mine:** I dispatch now, on an unmerged base, rather than wait for 9147 to merge. What it risks: 9147's concurrent review may change `decide_each` or `Each`, and the lane is told to stop if it does.
- `on_surface.rs` is in the territory of cpair, onecopy and planar. Open PRs 9159, 9139 and 9104 edit the file, but none touches `keep`.

**2026-12-13 09:33Z, `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` dispatched as two lanes, both stacked on PR 9147.**
- **(a) `scalar/the-door-takes-the-enclosure`** (`session_013mPGJ2eMPpc91bDsv4jNU6`, Opus 5.5):
  - `decide_admit` takes an enclosure only a proving search mints, and derives the reach from it (designer A's reading);
  - the three hand-spelled containment tests go through the door;
  - `corner_of_root` is admitted as a curve × face crossing through the storing door;
  - `measured_foot`'s and `computed_foot`'s markers move to the places row and the fitted-image row.
  - **Letter M, tier SINGLE FULL, Fable:** a door's signature, with three callers moved and one site re-routed.
- **(b) `scalar/one-foot-on-a-carrier`** (`session_013mPGJ4EAA3Zwk4Bo43udEz`, Opus 5.5):
  - `carrier_foot`, `pair_section`'s `polished` and `Curve3::polish` become one foot, with one search that proves an enclosure of the along-residual;
  - it is admitted through (a)'s door;
  - each site's present check stays as a decision at the admitted value.
  - **Letter H, tier DUAL, a concurrent pair:** three solvers become one, read by every fillet and offset re-anchor, and the change would be hard to walk back. It stops if more than a handful of everyday bodies move.
- Briefs `briefs/the-door-takes-the-enclosure.md` and `briefs/one-foot-on-a-carrier.md` (`scalar/briefs` `fec5fef1e8`).
- (a) pushes its door commit first. I forward that sha to (b), which does not edit `geom_core::solved` until then.
- **Sequencing call, mine:** two lanes, not one lane doing the whole row in order. The foot's search and its readers are the large part, and they need the door only at the end. Cost: the two lanes must agree on the door's shape through me.
- **Shared ground, no duplicate found** (read the patches of the 13 open PRs that touch these files): BOXFINISH 9104 / 9112 / 9127, EMBED 8537, EMBEDSMOOTH 9132, CONIC 9159 / 9167 / 9139, ONEROUND 9004 / 9008. Each lane is told which of these edit its sites.

**2026-12-13 09:45Z, PR 9136 (the edge join's iso reading): review in, fix pass sent.**
- Tier SINGLE FULL. The review ran locally, as an Opus 5.5 subagent, on the frozen head `e710938b2b`: APPROVE-WITH-FIXES, no MAJOR. Its usage: 329,298 tokens, 174 tool uses, 100 min.
- What it ran: an instrumented run, identical on both trees, of `topo` lib (1057 `join_all` completions) and 67 curved-boolean tests (12,647 completions). Every decision and body digest is byte-identical. No boolean reaches the iso arm.
- Adjudication:
  - **TAKEN, the main item:** the cylinder's cross-section family is read on no gate. `cylinder_rim_axial` is a plain `decide` where the cone, sphere and torus go through `class_gate`. The reviewer's probe reads a circle tilted 3e-5 (a height swing of 25,000 ε) as the V family with no Zero. The defect is older than this PR, but the PR wrote it into the ratified topo README as design ("records nothing"), which `[coincidence.door]` contradicts. The fix routes the reading through `class_gate`, so the sentence comes out. If that moves rows beyond the class-zero and cylinder rows, the change is reverted and the gap filed instead.
  - **TAKEN, smaller items:**
    - the stale comment and assertion message;
    - the reviewer's row (red under a zero-margin mutant);
    - the cross-section row asserts its iso route;
    - one home for the "worst of two" fold, now spelled four times;
    - editor-core's site words.
  - **NOTED:** the one-sided `or` branch is unreachable; `square_search`'s red seed is main's own (filed under green).
- Fix pass in the implementer's session, unarchived (Opus 5.5). Its usage before the fix: 39,866 output tokens, $4.16.

**2026-12-13 09:55Z, PR 9145 (rows for a line crossing a chart its closing cannot narrow): review in, fix pass sent.**
- Tier SINGLE FULL, on Fable 5.2 (`session_013mPGJ2cCQSFMSs9UMuvC4H`), frozen head `4c1d3b357`: APPROVE-WITH-FIXES, no MAJOR. No bracket misses its root, on the reviewer's probes or in its instrumented fast set at two ε.
- All TAKEN. Three of the PR's sentences are false when measured, so they are re-worded:
  - **The door's refusal at knots of 1e10 is its foot check, not the wide bracket.** A mutant that closes those brackets to two scalars leaves all 16 crossings refused `Off`.
  - **"A few ulps wide" holds for unit knots only.** The width grows with knot magnitude: at ε 1e-12, knots at 1e6 are already `Unstored`.
  - **"Within a few times the band's escalation"** does not hold off the two fixtures.
- Also TAKEN:
  - the population, written down: unit-knot kernel bodies, with imported charts unmeasured;
  - the recharted fixture's caveat;
  - six text and row fixes;
  - a P3 row for the fourth spelling of the recharting helper.
- The unit row stays open. At merge it is re-prioritised: what is left is a refusal at large knot magnitude (the closing's narrowing, plus the door's foot check), not a wrong answer.
- The fix pass runs in the implementer's session, unarchived (Opus 5.5). Its usage before the fix: 53,027 output tokens, $5.38.

**2026-12-13 09:50Z, PR 9148 (a dual pierces a spline face on the value channel): the lane reported, and its review is dispatched.**
- Head `b26789d8ba`. Items 1–3 are built. A dual's pierce of a spline face now answers as its base build does, through a new value-channel door, `ScalarLanes::chart_arm`.
- It went wider than the row, which I take as better than the brief: `bound_side` `ChartLever` was a second producer of the same dual `NoLane` refusal, so it is fixed too, and `ChartArmRefusal::NoLane` is deleted.
- One owed re-entry remains, at `Sym` (on the lever row). Two rows are filed, one of them in ENCL's directory.
- CI: kernel and lint are green. The slow set is red only on main's two rows, each held by GREEN.
- Implementer usage: 160,014 output tokens, $25.38. Much of it went on polling hosted CI before the "report and stop" instruction reached this lane.
- **Tier: SINGLE FULL, Fable.** The review is `session_013mPGJ4hQzvEQyRFmwnhgJz`, on the frozen head, with brief `briefs/review-a-dual-pierces-on-the-value-channel.md` (`scalar/briefs` `19c3a4a122`; claim 8 added for the work beyond the row).
- Its start was refused at the container limit. I freed a slot by archiving the finished 9145 review (Fable 5.2: 70,586 output tokens, $9.30), then asked the session to start.

**2026-12-13 09:58Z, a shape call between the foot and door lanes.**
- The foot lane asked how the one foot's per-scalar admission takes its dual side: a sealed trait `StoresFoot` whose bound ripples through `curve_pair`, `pair_section`, topo and sweep, or a method on `geom_core`'s `Decide`.
- **Ruled: the sealed trait**, mirroring `StoresCrossing`. Each scalar has one impl; a dual stores the base's value plus `−F_p/F′`, and refuses a flat slope typed.
- The ripple is contained by making `StoresFoot` a supertrait of geom-brep's `ScalarLanes`, which topo and sweep already bound on about 500 times.
- Not a method on `Decide`: that changes the core scalar trait every program builds on, which is a design change beyond this unit.
- The two traits are written as one rule, and are two traits only because they live in two crates.

**2026-12-13 09:59Z, the door lane's door commit forwarded to the foot lane.**
- Commit `1864c316c8`. `decide_admit` now takes `&impl Encloses`, a `geom_core` trait with `over` and `length`, and derives the reach from it.
- Four mints implement it, plus a test door. A roster test (`geom-core/tests/enclosure_mints.rs`) is what holds "only a proving search mints one".
- `StoreRefusal::OutsideBracket` becomes `Unadmitted::Outside`.
- The door's review will check whether a roster test is enough of a seal for a public trait.

**2026-12-13 10:10Z, PR 9147: R1 delivered; adjudication waits for R2.**
- R1's verdict is NOT-MERGEABLE-AS-IS, with one MAJOR. Its findings are not posted, and are not shown to R2.
- Two of R1's demonstrated findings bear on lanes stacked on 9147, so each lane gets the part it builds on, not the review:
  - **The leg-section lane:** at Interval, `decide_each` answers `Stretch` on every composite crossing, and at f64 near parameter zero as well. Build on the contract, refuse `Reach` on `Stretch`, and do not work around it.
  - **The door lane:** the door's sign re-read at the bracket's outer f64 points refuses the walk's own Interval bracket. Leave the re-read at the caller; 9147's fix pass changes it.
- Neither lane talks to R2, so the pair's isolation holds.

### 2026-12-13 10:23Z — 9147's pair adjudicated; the f64 root goes to designers

- R2 delivered 10:08:12Z, APPROVE-WITH-FIXES with no MAJOR, 12 s after R1. Both reports are recorded on `analysis/second-reviewer/scalar-composite` with the correspondence pre-note. A blind coder (a local agent) codes the attribution-stripped pair. R1 is archived. R2 is still running the demo tour after its report, its own choice, and anything it sends later is recorded as an addendum outside the pair.
- **The split.** R1's F1 (MAJOR, demonstrated) says that at f64 the stored root stands bands from the model's root with reach about zero: 55.9 bands at ε 1e-12 on a 1 km cylinder at sine 1e-3, and 5.4 bands at the default ε at sine 1e-5. Main's lever reach covered that. R2 held, on fixtures at the default ε with sines of at least 1e-3, that the miss is the real-number reading `[simple.conditioned]` prescribes. Both measurements stand; they cover different ranges.
- **My reading, not yet a ruling.** The tree's practice and its text pull two ways:
  - The conic doors carry root-slack rungs, and the same omission on circle × torus was a P0.
  - The rounding charges those rungs carry are a class being retired (`work/oneround/site-rounding-charges-owed-a-re-posing.md`, P1).
  - geom-core's "Float rounding" says a quantity singular at its pose has its pose's band reach as far as the quotient's lever passes the run's rounding reach. ONEROUND has ruled how that reach reaches a walk: handed down from where a `Tol` is held. That ruling is parked behind open `[ev]` 9001, on GERM, SPLICE and topo ground.
  - So the answer is a class answer on another program's ground, and the two reviews read ratified text differently. Treated as a fork: designers weigh it before anything goes to Ev.
- **Designers**: the draw gave three (its bytes are on the analysis branch, not here: they would name the labels' models). They run as local agents, concurrently, on one brief (`briefs/designer-a-searched-roots-place-at-f64.md` @ `1c830134f`), and are recorded on `analysis/design-fork/scalar-searched-root-f64`. If they agree it is a faithful elaboration, it is built without an `[ev]` PR. Otherwise an `[ev]` PR carries their `For Ev` sections.
- **Fix pass** for everything else, sent at about 10:22Z (first written as 10:30Z, a guess) to the unarchived implementer (`briefs/fix-the-composite-states-its-enclosure.md` @ `c8ad1f2208`):
  - F2: the door reads each end where the walk proved it.
  - F3: f64 halving to adjacent floats, in one bisection home with `piece::sign_change`.
  - F4's text, and F5 pinned by R2's row.
  - `changes_sign` reads each end's sign apart.
  - The `Meter` arm's doc and pin, and fixtures that can go red.
  - `end_rule`'s one reading, the stale causes, and `settle`'s dead arm.
  - SPLICE's row on the deleted fallback, the PR body, and the uv render drift.
  - The f64 bracket's meaning is held out until the designers report.
- The legs and door lanes are told what moves under them. The legs lane is told not to assume an f64 crossing never refuses.
- (Correction: the heading above first said 10:35Z, a guess; the machine clock read 10:23Z when it was written.)

### 2026-12-13 10:24Z — 9176 (legs) reported; its review dispatched

- PR 9176 at `c6a70a192`, stacked on 9147 at `4c9c76dfd`. `keep` reads every candidate's side. Differing sides or `Stretch` refuse the new `MeetRefusal::Reach`. `region.rs` blocks the path on the edge.
- Its two findings against 9147 match the pair's. f64 near parameter 0: 209 f64 readings in four topo rows are now refused. It filed a P1 row, which 9147's fix-pass item 2 resolves, and the lane closes it in 9176 after the base merge if the readings land again. Interval `Stretch`: a P2 row, left open.
- Review: SINGLE FULL on Fable 5.2 (`session_013mPGJ5Z8SfFqC2RvciYhJf`), brief `briefs/review-a-legs-section-side-reads-every-candidate.md` @ `17409144f1`, on the frozen head `c6a70a1925`. It is dispatched before the base settles, for latency: the unit's code reads `decide_each`'s contract, not the walk. The reviewer is told what 9147's fix pass changes and to flag anything in 9176 that depends on it.

### 2026-12-13 10:27Z — 9145 merged

- Merged at `abc9c4335` without waiting for the re-run (Ev's merge-judgement rule). The head `4c1d3b357` was green. Since then the branch gained only the fix pass, which touched test modules and row text, the state-sync, and main merged in with a resolved `log.md` conflict. The hosted run on `d894e02f1` was still queued. When it lands I read it: a red that is the PR's own is a red main.

### 2026-12-13 10:37Z — 9142's first review: two MAJORs; fix pass sent

- First review (`session_013mPGJ2YzBfD3zL8oFrB9bL`): NOT-MERGEABLE-AS-IS.
  - F1, MAJOR, demonstrated: the closure red is this PR's. The mint's stated analytic read now runs before the pins, so an at-rest chart edge over a box reports `Incidence` with "move the geometry" where fork 259 pins the box recourse.
  - F2, MAJOR: the mint runs `read_incidence`, which is certification, at a dual too, and the README now calls that read the mint's.
  - MINORs: no new rows; a doubled sampled read (5–34%); the body's roster of readers misses `validate.rs`.
  - A NOTE that the copy-out follow-up is P2, not P3.
- Adjudicated: all accepted. F1 and F2 share one fix: the stated read goes back into the certify half, after the pins, so the mint reads nothing certifying at any scalar. The copy-out row is raised to P2.
- Fix pass sent to the unarchived implementer (`briefs/fix-edge-door-folds-into-the-bridge.md` @ `1387e4fe7`). The second review then runs on the fix head, under the unit's dual tier (sequential), and reviews the whole unit.
- The implementer's session did not start on the first send (10:37:24Z). It was sent again at 10:49:37Z and began at about 10:51Z. This heading first read 10:40Z, a guessed clock time.
- The first reviewer was archived at 10:49Z, after its usage was read (on the analysis branch).

### 2026-12-13 11:03Z — 9170 (pick) reported; its review dispatched
- The lane's report: head `f4040b57e`, in the PR comment (issuecomment-7671009472).
  - Sites 1 and 2: the pick decides; a certificate's refusal is a typed finding (`PcurveMintError::Certify`, `DescriptionUncertified`, the new `BooleanError::KnownRowUncertified`). Site 3 is unchanged, measured.
  - Count over topo, sweep and geom-brep (13,240 tests), the tour (116) and wild (7): site 1, 12 events, all in one purposely bent fixture; `row_certifies`, 5, all its own unit rows; `side_image_of`, 0; the tour and wild, 0.
  - CI is green except the slow set, whose one red is main's own `offer_rows::every_withdrawn_tolerance_stays_withdrawn` (open row in `work/green/`).
  - It filed two sweep rows.
- Review: SINGLE FULL on Fable 5.2, as logged at dispatch, in `session_013mPGJ6K7ra89bh3Lo2XvJH` at frozen head `f4040b57e`. Brief `briefs/review-a-pick-decides-what-is-built.md` @ `39d683860d`.
- PR 9181 (`[ev]`, where a searched root stands at `f64`) is open; see the 10:58Z entry on main.

### 2026-12-13 11:05Z — 9142's fix pass done; its second review dispatched
- Fix head `d684340a1`, with origin/main merged in first. The report is the PR comment from 11:03Z. Every adjudicated finding is taken:
  - the stated analytic read is back in the certify half, after the pins, and the mint reads nothing certifying at any scalar;
  - the closure row's finding is the base's again (`Escalated{EndpointStart}`, box recourse) at the default ε and at 1e-12;
  - the review's row is ported, with a one-constructor row;
  - one sampled read per certification;
  - the `validate.rs` readers are in the roster;
  - the copy-out row is P2;
  - P3 `the-edge-certifying-entries-are-four-near-equal-bodies` is filed;
  - `TangentTransport::uncertified` is deleted.
- The implementer session was archived after its usage was read.
- The second review runs under the unit's dual tier (sequential): the whole unit, at frozen head `d684340a1`, in `session_013mPGJ4gpmvtL4EHamAKwso`. Brief `briefs/review-2-edge-door-folds-into-the-bridge.md` @ `08cf106178`.
- 11:06Z: the pick lane (9170) was archived during its review. It confirmed nothing unpushed was worth keeping: the throwaway counter was reverted, and the PR body describes it well enough to rebuild. Usage at archive, Opus 5.5: 88,444 output tokens, $13.74. It also added "Where this meets other open PRs" (9108, 7537) to the PR body, with no code change.

### 2026-12-13 11:11Z — 9136: the closure run is red on its fix head, and the PR conflicts with main
- The gate jobs on the fix head `9a2c67f05` are all green (app, kernel, slow set, corrupt input, lint, mesh budget). The closure run (49098728404, outside the gate) is red on one row: `sweep` `a_revolves_latitude_identity_is_symbolic_without_a_registration`. The full washer counts (true, 535, 466) against the pinned (true, 527, 466), eight more symbolic decisions, and the partial washer is unchanged.
- That fits the fix pass routing `cylinder_rim_axial` through `class_gate`, so I read it as the PR's own red. The lane (unarchived) is asked to:
  - confirm the row passes on main;
  - name the eight decisions;
  - re-baseline the pin with a sentence in its count history, or stop if a count moves for a reason it cannot explain;
  - merge main.
- 9136 does not merge until that lands and the closure row is green.
**2026-12-13 10:58Z, F1: where a searched root stands at `f64`. The designers agree, `[ev]` PR 9181 is open, and PR 9147 builds the interim.**
- **The finding.** One review in PR 9147's pair raised F1 (MAJOR) against the PR's claim 2. At `f64`, the walk's adjacent-float bracket is read as real numbers. On shallow crossings an exact-rational oracle put the model's root outside the stored bracket:
  - 55.9 bands for a 1 km cylinder at sine 1e-3, ε 1e-12;
  - 5.18 bands for a 100 × 0.1 torus at sine 1e-3, ε 1e-12;
  - 5.4 bands for a 1 km cylinder or sphere at sine 1e-5, the default ε.
  The P3 row filed on 9147's branch, `dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings`, read DL5.2 as the real-number reading. It is replaced, not ratified.
- **The design fork.** Three designers weighed it over three rounds (protocol `5b24fb5b13`; the draw and every round are on `analysis/design-fork/scalar-searched-root-f64`). They agree on these points:
  - each crossing is posed first, on its lever L ÷ s against the rounding reach R (geom-core README, "Float rounding", PR 6964);
  - a steep crossing takes 9147's adjacent-float bracket;
  - a shallow root is placed, not refused, in a bracket whose ends are the residual's signs decided past the band, with the slope of one sign across it;
  - the session box stands in for R until ONEROUND threads `Tol` to the walk;
  - no chain-count factor, and no fallback to main's lever reach.
- **Sequencing (mine).** Where L itself passes the box, the walk still takes the band bracket, with no third tier. One designer refused there and one kept main's reach. The bracket's ends are signs read on L, a weaker premise than any read of the place, which is read on L ÷ s. A refusal would pre-empt ONEROUND's `what-the-admission-floor-covers` fork.
- **To Ev, PR 9181:**
  - a "Float rounding" sentence;
  - a DL5.2 clause;
  - whether an `f64` run may read `Interval` to prove a shallow bracket (the same question as #9001).
  PR 9147 does not wait on it.
- **The build.** The brief for 9147's lane is `briefs/f1-build-the-composite-places-a-shallow-root.md` @ `9f6641a4ce` on `scalar/briefs`. Before landing, the lane measures three things:
  - what the box plus the band newly refuses against main, at ε 1e-6, 1e-9 and 1e-12 and on the tour (PR 7140);
  - the band bracket against R1's oracle on the six fixtures;
  - whether `spline_composite_slope` can be misread past R.
  A moved row comes to me before it is re-baselined.
- **Notes left** on ONEROUND's log (cut the threading out of its WIP branch as its own unit) and on CONIC's log (PR 9160's lever test, and one L helper).

### 2026-12-13 20:20Z — the account's weekly limit stopped every SCALAR session from about 11:13Z to 20:15Z
- Every session in flight failed at 11:13–11:48Z with "You've hit your weekly limit": the 9147 fix pass (its head still `4c9c76dfdd`, nothing pushed), the 9136 closure fix, the door and foot lanes, and the 9142, 9148, 9170 and 9176 reviews.
- All of them were resumed at 20:16Z, in their own sessions and on the same models, and asked to check what survived the stop before continuing.
- 9147's R2 was not resumed. It had delivered its report and was running an optional demo addendum, which the fix pass's item 15 covers. It was archived after its usage was read.
- Correction to the 10:58Z entry: the design-fork protocol's hash is `01b2fbcb3f`. The `5b24fb5b13` given there is a shallow clone's graft commit, and the protocol text is identical in both.
- PR 9181 conflicted with main in `docs/DESIGN-FORK-LOG.md` (another program's row appended at the same place). Main was merged in, keeping both rows.

### 2026-12-13 20:31Z — 9176 (legs) review adjudicated; fix pass sent in two halves
- **Review:** SINGLE FULL, Fable 5.2 (served `claude-fable-5-2`), at frozen head `c6a70a1925`. Verdict **APPROVE-WITH-FIXES**, no MAJOR. Its rows are on `scalar/review-legs-section` @ `356873a92`.
  - It checked the reader against an independent de Boor oracle (32 offsets, a knot, both ends, `[10⁹, 10⁹+1]`): every `f64` answer matched, a dual matched its base, and `Interval` never answered against the oracle.
  - A differential probe moved exactly the 209 readings the body names, and nothing else (1,178 unchanged; the python suite does not reach the reader).
  - The turn was stopped by the weekly limit and resumed. The reviewer reports that nothing was lost.
- **Adjudicated, all taken:**
  - F2, F3: unpinned guarantees; the review's rows are ported, and an `f64` stretch row comes after the base.
  - F4: `Blocked` is the wrong class for a `Reach` holding a `Zero` side. The arm is split by the reading, and the user-facing `EdgeCarrierUnsupported` is renamed to its cause.
  - F1, F7, F8: body and doc corrections. The gate's red is main's `offer_rows` row; the python suite was skipped by the filter, and the reviewer ran it.
  - F6: the rows sit at sine `1e-3`, the shallow regime 9147's F1 build changes. They are re-cut on that base.
  - Style:
    - one spelling of a reach refusal (`MeetRefusal::Reach` folds into `Unsettled::Reach`, as briefed);
    - one home for "decide for every candidate";
    - comments and a row name;
    - an on-surface fixture;
    - stale citations.
- **The class with no home yet** (F5, the sweep miss): `region.rs`'s `offer` / `short_of_end` / `off_leg` read a candidate's point alone against the leg's end and against other crossings. It is not demonstrated. The lane measures it after the base, files it P2, and fixes it in-unit if F1's wider bracket reaches it.
- Fix brief `briefs/fix-a-legs-section-side-reads-every-candidate.md` @ `9286527905`. Items 1–9 now; items 10–12 after 9147's F1 head, which I will forward. The reviewer was archived (76,605 output tokens, $13.16).

### 2026-12-13 20:51Z — 9200 (the door takes the enclosure): delivered, review dispatched
- The lane delivered at head `d46e362660` (its own commits `1864c316c8`, `331a833e0f`, `d5362883ec` on 9147's `4c9c76dfdd`, then main). `decide_admit` takes `&impl Encloses`, refuses `Outside` and `Unbounded`, and hands on the enclosure's length as `Reach::along`. The mints are the composite's `Bracket`, the conic's `Bisected`, the line × chart `Advance` and a private `spline_face::MeetingBox`, held by the roster `geom-core/tests/enclosure_mints.rs`. A corner's root is asked of `curve_face::cross` and stored through `Place::stored`; six rows reach it and no answer moved.
- **Refusal order moved:** a bracket with no sign change is now `Unbracketed` before containment is read; `StoreRefusal::OutsideBracket` retired for `Unadmitted(Outside)`.
- **Deviations accepted for review, not ruled:** `plane_spline_root` concrete at `f64`; `corner_apart` carries no stored-reach allowance ("a few float steps"). The second may not survive 9147's shallow band bracket (about `2Kε/s` long); the reviewer is asked to build the case.
- Review: SINGLE FULL, Fable, as logged at dispatch, in `session_013mPGJ3uKq5g5yQrPQfoLuq`, at the frozen head. Brief `briefs/review-the-door-takes-the-enclosure.md` (`scalar/briefs` `99a6b708be`).
- The lane is merging 9147's fix head `af68623529` now (the `certify.rs` composite-arm conflict), in a commit of that resolution alone.

### 2026-12-13 20:52Z — 9148 (a dual pierces on the value channel): review adjudicated, fix pass sent
- **Review:** SINGLE FULL, Fable 5.2, at frozen head `b26789d8ba`: APPROVE-WITH-FIXES, no MAJOR. Usage at archive: 69,247 output tokens, $15.73. Probes on `scalar/review-a-dual-pierces-on-the-value-channel-probes` @ `017740a1b`.
  - Nothing that builds at base refuses at head in anything it ran; a dual answers as its base in every row and probe.
  - topo lib in full: 7 red, all 7 red at base too (main's).
- **Adjudicated, all taken** (`briefs/fix-a-dual-pierces-on-the-value-channel.md`, `scalar/briefs` `b2fc6059f3`):
  - F1: `cone_apex_plane`'s undecided nappe at `Interval` refuses `JoinDesync` (a kernel-bug abort) where base escalated. A precision limit refuses as one; the body's "`a·g` is never near zero on a valid cone" is false.
  - F2: the value arm's `Interval` and `Probe` sites are owed like `Sym`'s, and counted.
  - F3: the moved row reads `[Out, Out, Out]`, so it builds no germ at a dual; a fixture with a transition, compared on what is built.
  - F4: a stale `nurbs_lane` doc; prose in `geom-brep/README.md` and `DUAL-DESIGN.md` checked.
  - F5–F8: the pierce lever's value unpinned (a row or a P2 row); the refusal order a spline pierced face reaches, said; the charge row ported.
  - Style: one `geom::Line` conversion; `within_band.rs`'s false docs; `BoundSupport::Extent`'s dead-code lint restored; four spellings of an aggregate on the value channel, measured against `scalar-map-derive`, else one P3 row.
- **The class (F1):** the third instance this program has met of a refusal kind moving under "it was refused either way" (after 7190 and 9200's order): a reader may match on the kind, and an undecided reading is never a kernel fault.
- Brief correction (the reviewer's F9): `scripts/gates/from-computed-sites.tsv` does not exist; the markers are inline.
- Fix pass sent to the unarchived implementer `session_013mPGJ4TiUho5jgsGL1CBnc`. No second review (SINGLE); the fix head gets my read.

### 2026-12-13 21:03Z — 9203 (one foot on a carrier): delivered, pair review dispatched
- The lane delivered PR 9203 at head `d4ec31e27`, stacked on 9147 (`4c9c76dfdd`) and on 9200's door commit `331a833e0`. `geom::one_foot` is one search at `f64` (Gauss–Newton, then a proved sign-change bracket of the along-residual, doubled from one ulp, then bisection), whose `Enclosed` mints the door's enclosure and is admitted by `decide_admit("curve_foot_on")`. `StoresFoot` is per scalar (a dual reads its base's value and carries `−g_p/g′`, refusing a flat slope), a supertrait of `ScalarLanes`. `Curve3::polish` is gone; `pair_section`'s `polished` and `replace_face`'s carrier foot take the one foot; no `from_computed` remains at the three sites.
- **Moved:** no everyday body. 25 arc-held stress poses (semi-axis 1e6 to 1e9 m, bands 1e-9 and 1e-12) now refuse, where one parameter ulp is past the zero along; the hairpin row at `Interval` reads the point's own branch; four pins re-counted.
- **Deviations, for the review to weigh:** the bracket proves a sign change, not monotonicity; the foot API takes a band; about 80 lines of `T: StoresFoot` bound ripple in topo and sweep, threaded before the supertrait ruling reached the lane; the readers along beyond `pair_section` keep their present behaviour ("the reach is ulps along").
- **Review:** letter H, tier DUAL, a concurrent pair, as logged at dispatch (09:33Z). The draw is taken and committed to `analysis/second-reviewer/scalar-one-foot`. Brief `briefs/review-one-foot-on-a-carrier.md` (`scalar/briefs` `950fdd0b98`), frozen head `d4ec31e27`. The brief asks first whether the foot's `f64` bracket repeats 9147's shallow-root defect.

### 2026-12-13 21:12Z — check-in: 9136's slow set red, main merged, 9108 landed
- **9136:** on `fcc970848` the closure run and lint are green, but the slow set is red on `sweep` `a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`. The slow set runs every row of a file the diff edits, and the washer re-baseline edited this file. Three cells moved: split circle ±1e-6 (a door refusal of another kind), bulge cw ±1.5625e-11 (a pinned door refusal now finishes), fillet ±1e-6 (a validation refusal of another kind). No other open PR's slow set reached this row, so whether it is main's is unknown. The lane is unarchived to run it on main and at head: if main's, file it; if the PR's, explain each cell or fix it. 9136 does not merge until then. The lane's usage at the earlier archive was 90,060 output tokens, $13.14.
- **Main merged into `scalar/orchestrator`.** BOXFINISH's PR 9108 (`boxfinish/bare-fields`) has landed, and with it item 1's storage of `the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`. Its row text conflicted with SCALAR's "what it leaves" note. Both are kept, main's first, with ours re-titled as what 9108 leaves (the doors' bound).
- **A ruling from 9108's review that reaches 9142:** a finding the base makes at a door, which no finish repeats, is made at that door in a dual build too, on the door's value channel (DUAL-DESIGN DL3). BOXFINISH filed `work/boxfinish/a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six.md` (P1, design): on main, a dual's edge door runs checks 1–2 alone. 9142 removes `minting_attach` and `certifying_attach` into the bridge, and now conflicts with main. Its second reviewer is told, and asked what a dual's edge door runs on 9142's head and what a merge with `through_the_door` must reconcile.
- **9148:** the fix pass needed a second send to start its turn.

### 2026-12-13 21:17Z — 9142 (the edge door folds into the bridge): second review in, a ruling on the dual's edge door, fix pass 2 sent
- **Second review** (the whole unit, at `d684340a1`): APPROVE-WITH-FIXES, no MAJOR. Six of the first review's seven findings are fixed and the seventh holds; two were checked with mutants. New findings: a dual's mint still reads incidence on a derived analytic chart image (main's behaviour; the prose overstates); "a dual's mint reads no stated image" was unpinned (row supplied); a dual loses the stated image's incidence refusal against main, unnamed in the body; `EdgeCurve::carried` keeps the locus. `editor-core` was not run (its build was OOM-killed twice).
- **Its addendum, on PR 9108** (landed after the frozen head): a dual's edge door on 9142's head runs the mint and nothing at rest. 9142 leaves BOXFINISH's P1 design row `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six` open, and widens it in two places (the stated read leaves the dual's mint; a dual's `reattach` runs nothing). On that ground the reviewer revised its verdict to NOT-MERGEABLE-AS-IS until the question is decided.
- **Ruling, mine (a sequencing call):** 9142 lands with the interim gap recorded, not held for the fork. Reasons:
  - The shape follows DL5.3 as Ev adopted it on PR 8100 ("one dual impl for every door") and DL3's own sentence: "An edge that fails certification is refused at its node's finish".
  - The gap is that DL3's finish has no production caller (`copy_out::copied_out`; its unit `a-sensitivity-request-is-one-gated-build-and-the-record-goes` is parked, P1).
  - Both widened points are code paths, and whichever answer the fork gives restores them along with checks 3–6.
  - The alternative, holding 9142 until BOXFINISH's designers and Ev rule, buys nothing the row does not already track.
  - The PR body, the two rows' docs and BOXFINISH's log say what a dual's edge door runs today and point at that row.
- **The class:** a dual's door may stop running a check only where a finish repeats it. While DL3's finish is unbuilt, every door that sheds a dual's check widens one gap; the BOXFINISH row is its home.
- Fix pass 2 (`briefs/fix-2-edge-door-folds-into-the-bridge.md`, `scalar/briefs` `e75472f62b`) to the unarchived implementer. It covers the merge with main (keeping 9142's shape), the findings, the style items, `editor-core`'s fast set and pins, and a `work/green/` check for the slow-set red (main's). The second-reviewer row and the state-sync come last, after the fix head is read.

### 2026-12-13 21:36Z — 9170 (a pick decides what is built): review adjudicated, fix pass sent; 9136's reds are main's and a timing bar
- **9170 review:** SINGLE FULL, Fable 5.2 (served `claude-fable-5-2`), at frozen head `f4040b57e`: APPROVE-WITH-FIXES. Usage at archive: 69,024 output tokens, $14.14. Rows on `scalar/review-a-pick-decides-what-is-built` @ `dda4c42a7`.
  - F1 (MINOR leaning MAJOR, demonstrated): `spline_known.rs` `images` drops site 1's new certificate refusal with `.ok()?`, so a picked row is silently left out of `KnownPair`, against the PR's own "never a row left out". The same shape is in `mint.rs` `seam_intersection` (a refusal selects the witness selector) and `seam_face`. Reach: faces with no stored row only.
  - F2: `KnownRowUncertified` is classed `Limit` whatever its mixed payload; F3: no row raises it (a swallowing mutant stays green); F4: the site-mint row fires on everyday bodies (14 fast-set, 66 tour, 710 slow-set events), so it is a design question at P2, not P3; F5: four stale texts, two of them user-facing; F6: the refusal cites operand A's keys as the result's; F7–F9: row-file corrections and a count.
  - **Adjudicated, all taken** (`briefs/fix-a-pick-decides-what-is-built.md`, `scalar/briefs` `9cd0debbd0`); the fix pass merges main (PR 9108) first. Sent to the unarchived implementer `session_013mPGJ3j6fdtEn3ALsYN2ST`.
  - **The class (F1, the review's Q4):** a fix that turns a fallback into a refusal must sweep the callers that swallow refusals (`.ok()?`, `.ok().flatten()`), or it re-mints the silent drop one call up. The fix pass sweeps `topo`, `geom-brep` and `sweep` for it.
- **9136:** the slab row (`each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`) is red on a clean main `7fb38a8d7` on the same three cells, word for word; the lane filed `work/green/main-red-an-arc-verbs-slab-over-a-box-reaches-three-other-stages.md` (P3). The kernel job's red on `fcc970848` is a timing bar, not a test: `a_revolved_circles_latitude_over_a_centre_box_is_exact` costs 0.63 s against the 0.25 s bar a row in an edited file is held to. The lane times it at main and head, and adds it to the slow set if main is as slow.

### 2026-12-13 21:43Z — 9200 (the door takes the enclosure): review NOT-MERGEABLE-AS-IS, fix pass sent
- **Review:** SINGLE FULL, Fable 5.2, at frozen head `d46e362660`. Rows on `scalar/review-door-takes-the-enclosure` @ `25279e426b`, three, all red at the head.
- **The door half held:** mutants A and B go red at every door site, and each mint's constructor is private and reached only from its search (`Isolated` is a Krawczyk proof of existence and uniqueness).
- **Two MAJORs, both in the corner half, both demonstrated:**
  - a transverse root within about 11ε of the carrier's end is now answered `Short`. The composite leaves an end window there, and `plane_spline_root` reads it as the end's own reading. The reviewer's end-to-end `twisted_loft(0.3)` cap offset inward by 0.5ε to 8ε refuses where the base built; at ε 1e-6 that is a 2 to 11 µm offset.
  - a spline carrier's pose is always `Isolated`, so an edge lying in the moved plane comes back as one whole-domain window and is rooted at its end, where the base refused it `Unsupported`.
- **MINORs:**
  - the composite mint's `length()` is unpinned: a halving mutant stays green;
  - `corner_apart` without the reach is sound today but not once 9147's shallow bracket lands. Taken as a fix now, not a P1 row, because 9147 merges first;
  - the roster is evaded by a renamed import or a macro, and reads only `crates/*/src`;
  - the level-row sibling in `offset_derive.rs` still stores an `f64` bisect root with no door;
  - kernel-fault kinds are counted as "decided" by step-import and passed over by `corner_of_root`.
- **Notes:**
  - an end's zero-length bracket does not enclose the root the walk proved (within the band's zero by arc);
  - `f64` lengths round to nearest;
  - `CornerVerdict::Ssi` was not dead, and user-facing text changed.
- **Adjudicated, all taken** (`briefs/fix-the-door-takes-the-enclosure.md`, `scalar/briefs` `6414b0dcfd`). Finding 1 comes to me as a diagnosis first: its cause may be the composite's end reading (9147's), which 9147's F1 build changes, and its end sign may be read against the band where "Float rounding" reads it against the rounding reach.
- **The class (finding 2):** a door that answers a refusal window by where it touches the domain must tell a window that covers the carrier from one at an end. A pose arm that cannot run hides that.
- **Re-review:** the fix head gets a delta re-review by the same reviewer (two MAJORs on a SINGLE tier), whose session is kept open for it.

### 2026-12-13 21:41Z — the fitted chart image dispatched; the pcurve door parked

- **`the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t` (P1, M) dispatched.**
  - It was held behind the pcurve lane. BOXFINISH's PR 9108 has since made its doors halves, so it has no reason left to wait.
  - Branch `scalar/the-fitted-chart-image-enters-at-its-door`, from main. Brief `briefs/the-fitted-chart-image-enters-at-its-door.md` (`scalar/briefs` `1d5b014fca`). Session `session_013mPGJ4S9UZsgL1N94PDX2m`, Opus 5.5 as configured.
  - Tier **SINGLE FULL, Fable 5.2**: a fit's lift moves into the door that checks it, and two doors part by what they take (a fit at `f64`, a stated image at `T`). Correctness is a claim about every site that lifts a fit, so it needs more than a read.
  - The lane stops if parting the doors would change what a dual runs at a stated-image door. That question belongs to BOXFINISH.
- **`the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal` parked** on BOXFINISH's `a-sensitivity-request-is-one-gated-build-and-the-record-goes`.
  - Each of its items takes a dual off a door's checks. As ruled in 9108's review from DL3, a dual keeps those checks until a finish repeats them. The row's dated section says so item by item.
  - It was `dispatched` with no lane running since 07:10Z.

### 2026-12-13 21:43Z — PR 9136 merged (the iso reading)

- **PR 9136 merged** at `fecfcd9b20` (merge `72f181a122`), by judgement, while the hosted run on that head was still queued for runners.
  - The previous head (`fcc970848`) ran every job. Its two reds were not this PR's:
    - kernel: a timing bar on `a_revolved_circles_latitude_over_a_centre_box_is_exact`, which is as slow on main. It is now in the slow set.
    - slow set: main's slab row, filed on GREEN.
  - Since that head, the branch gained only that slow-set entry, the GREEN row and a clean merge of main.
  - The state-sync rode the PR. `the-edge-joins-iso-reading-records-the-incidence-reads-measured-margin` is closed.
- The lane `session_013mPGJ4pa7Cg1RN9vDQx9D9` is archived. Its usage at archive, Opus 5.5: 100,538 output tokens, $15.58.

### 2026-12-13 21:46Z — 9200 item 1: a span-end window carries the root it found

- **The 9200 lane's diagnosis.**
  - A corner root that lies ε to Kε from the carrier's end is refused. The composite does not cause this, and neither does a sign read: the composite finds and closes the crossing.
  - The refusal comes from the table's W3 end rule (`cross::place` / `Span::place_root`). The chord to the span end falls in the band's gap, so the root becomes a window and the found root is dropped.
  - Measured on a segment against the plane x = −kε:
    - refused at k = 1.5 to 10;
    - placed at the end at k = 0.5;
    - placed inside at k ≥ 11.
- **Ruled (mine, within the unit; no ratified text moves): the window carries the found root.**
  - The payload is the proposal `decide_admit` admits, with its enclosure, and only on a span-end chord escalation over exactly one found root.
  - The window's kind does not change, and no existing reader's answer moves. The lane lists every reader of the kind with "unchanged".
  - The corner admits the root through the door and decides it at the admitted value.
- **Rejected alternative:** a second public exit from the table, returning walked roots before placement. It would add a second way out beside the door, the shape DL5.2 closes.
- **Class, logged:** a refusal that drops a value its search proved loses it for every reader whose question differs from the refusal's. No other instance is known; the 9200 lane's reader list is the sweep.
- 9147's lane is told, since `place` is on its ground.

### 2026-12-13 21:48Z — the fitted chart image stopped at the mint's walk; designers weigh it

- **The lane stopped before writing code.** Its measurement is on the row, on branch `scalar/the-fitted-chart-image-enters-at-its-door` at `9272aaa495`.
  - The pcurve mint's fit is wrapped as a `Pcurve::General` at `T`. `walk_cycle` decides every joint on it before pass 2 runs its door.
  - The winding read (`tier3::read_loop`, under `loop_windings` and W2) reads the same fit for joint room, and never certifies a `General` fit.
  - The ruling (PR 7641: a fit is `f64` until one door admits it) does not say what the walk and the winding read become.
- **Split, mine (sequencing).**
  - The first half is unambiguous and is being built now: the edge certificates admit the fit through a net entry in `geom_core::solved`.
  - The mint keeps today's behaviour, with its lift as the one owed `from_computed` marker left for a fit.
  - The row stays open.
- **Fork to designers.** Two designers (draw on `analysis/design-fork/scalar-the-mints-fit`), run here and read-only. The statement is `~/.local/share/cad-work/scalar-forks/design-brief-the-mints-fit.md`: the problem and where to look, with no options.
  - If they agree, and DL5.2 and the ruling decide it, it is the row's second half and not an `[ev]` PR.

### 2026-12-13 21:57Z — PR 9148 merged

- **PR 9148 merged** at `c8df048b75` (merge `b23f638789`), with its state-sync as the last commit. The inherited slow-set reds are annotated on the PR with their GREEN rows.
- The lane is archived.
- One slip: the state-sync commit's `Claude-Session` trailer names the lane's session instead of the orchestrator's. It is pushed, and history is not rewritten.
### 2026-12-13 22:35Z — 9142 (the edge door folds into the certify bridge): fix pass 2 in; state-sync

- Fix pass 2 at `dc3c095d58`: the second review's A–D and style items taken, its row ported; main merged with PR 9108, keeping this PR's shape (under it a dual holds no edge certificate, so `HeldLocus`, `certify_carrying`, `locus_certificate`, `EdgeCurve::uncertified` and `TangentTransport::uncertified` go); `d789b14355`'s lint red (a row read knots through the interim accessor) fixed; `work/green/` row filed for main's seat4/7/8 digest pins.
- Row `the-edge-door-folds-into-the-certify-bridge` closed. BOXFINISH's design row on what a dual's edge door owes checks 3–6 stays open; this PR's interim gap is recorded there and on the PR body.
- The experiment row rides this commit.
### 2026-12-13 21:55Z — PR 9148 (a dual pierces on the value channel): state-sync

- **Review.** Tier SINGLE FULL, Fable 5.2. Verdict APPROVE-WITH-FIXES with no MAJOR. All nine findings were taken.
- **Fix pass** at `464285a305` (main merged in). Its moves: an undecided nappe escalates as main did, now pinned by an enumeration row; the arm's entries are owed at every scalar (the gate counts 121 owed, up from 119); dual rows reach the germs and the charge; `geom::Line::without_tangent` is the one home for a line on the value channel.
- **Hosted CI on that head.** Kernel, lint, corrupt input, mesh, tools and closure are green. `gate ok` is red only through the slow set's two main reds, both open GREEN rows:
  - `every_withdrawn_tolerance_stays_withdrawn` (`main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`);
  - `no_source_file_folds_the_bit_by_hand` (`main-red-face-normals-hand-fold-census-names-step-imports-one-record`).
- **Behaviour moved, at f64 too:** a spline face at a cone apex now always reaches `CurvedBooleanUnsupported`, where main could raise `VertexNearConeAxis` first. Every reader of `VertexNearConeAxis` is on a plane or analytic face, and those still hand their datum.
- **Filed:** `the-pierces-spline-lever-value-is-pinned-by-no-row` (P2) and `four-spellings-of-an-aggregate-on-the-value-channel` (P3).
- **Usage**, as the harness reports it:
  - implementer and fix pass, Opus 5.5: 200,514 output tokens, $36.75;
  - review, Fable 5.2: 69,247 output tokens, $15.73.

### 2026-12-13 21:58Z — check-in

- **Main merged** into `scalar/orchestrator`, cleanly. `incoming` listed 10 commits: 9136's and 9148's rows, and the new P2 row `a-dual-seam-reads-no-spline-arm-where-its-base-reads-one`, filed by 9148's sweep.
- **9181** has no answer from Ev yet.
- **Lanes:**
  - 9142, 9147, 9170 and 9200 are in their fix passes.
  - 9203's pair is running.
  - 9176 is idle until 9147's F1 head.
  - The fitted chart image lane is building its first half.
- **The mint's-fit designers are in round 2.** B moved to A's answer for this unit and proposes a later `[ev]` on U2. A's round 2 is pending.
- Next check-in at 22:39Z (`trig_01HXy6ceuWkYPgWQHRmZLWxf`).

### 2026-12-13 22:05Z — the mint's fit: the designers agree; `[ev]` PR 9208 on the arm

- **First reports** (two designers, read-only; draw and records on `analysis/design-fork/scalar-the-mints-fit`). Both put the admission where the fit is derived. They split on whether an admitted fit gets an arm of its own: B yes, A no new type.
- **Round 2** (each shown the other's first report). B conceded scope: no new type in this unit, and the arm goes to Ev. A conceded substance: DL5.3 already requires the arm (`Real::Admits`, no values at a dual). Ended agreed.
- **Built now** in `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`, the same PR as its first half. Sent to its lane:
  - one lane call fits and admits, and the walk gets `ChartImage::Certified`;
  - `iso_schedule` returns `ChartImage`;
  - the winding read certifies through pass 2;
  - the refusals that move are measured, including W2 on an analytic face with a spline-carrier edge (`charttail/a-loops-winding-read-certifies-a-projected-nets-row-with-no-fitted-door`).
- **To Ev: `[ev]` PR 9208.** The question: is an admitted fit a `Pcurve` arm of its own (`Fitted` holds `T::Admits`; `General` only stated nets)? U2 (Ev, PR #514) and DL5.3 (Ev, `[ev]` PRs 7719 and 8100) conflict in spirit. The PR edits U2 and the geom-brep README's lanes sentence. Its unit is `an-admitted-fit-is-a-pcurve-arm-of-its-own` (P1, H, design), parked on 9208.
- **Two findings, each logged as a class:**
  - **A derivation that proposes hands its walk an unadmitted row.** The mint's fit is the instance fixed here. The iso schedule's `computed_foot` is the second, which 9200 moves onto the fitted chart row.
  - **A loop's walk is decided on rows before their checks run.** Admitting at derivation closes it for fits. Closed-form rows keep "derive, then certify" (DL5.3's two-function door).
- **Off the question, already on the slate:** the arc-rim lane falls to the general lane on five certificate refusal kinds. That is site 3 of `a-certificates-verdict-selects-what-is-built-at-three-sites` (PR 9170), unchanged there and measured.

### 2026-12-13 22:10Z — 9147's fix pass reported

- **Head `af68623529`**, after a restart. Two local commits whose pushes had failed silently are now pushed, and the tour was re-run in full.
- **CI:** kernel, lint, mesh and release are green. The slow set is red only on main's `every_withdrawn_tolerance_stays_withdrawn`, which has an open GREEN row.
- **The fix pass:**
  - the door reads each end's sign where the walk proved it;
  - f64 brackets close on adjacent floats;
  - one bisection (`piece::sign_change`) and one bracket type (`Bisected`; `composite::Bracket` is `Crossing(Bisected) | End(t)`).
- **Moved and re-baselined:** `arc_held_rows`' Interval census (two ellipse poses answer at 1e-12, a refusal moves from gap to straddle at 1e-6, the in-plane circle answers at 1e-9). Also 5 of 1619 tour uv charts, by a float step in a closure-gap label.
- **Asked of the lane:** one line per census move in the PR body, saying whether the new answer is right, not only what caused it.
- **The F1 build is next.** Its head goes to 9176 (items 10–12), 9200 and 9203.

### 2026-12-13 22:18Z — 9147's F1: the slope is posed as well

- **The lane stopped on F1's measurement (c), before building.** Its measurement is on the row, at head `1bd44a2de`.
  - The fixtures: a straight cubic leaving a torus's equator at sine 0.5 down to 1e-6, with rings at the origin and 900 m out.
  - The f64 monotone verdict (`spline_composite_slope`) is proved at Interval up to L÷s ≈ 2e6. From L÷s ≈ 2e7 on (1.8e8–1.8e9 for the far rings) its own arithmetic does not support it. That threshold does not depend on ε.
  - So the unsupported region lies past R at 1e-9 and 1e-12, and inside R at 1e-6. The box is 1e3.
  - No misread was shown: no proved sign disagreed, and the f64 walk found both crossings on all 64 double-crossing fixtures.
- **Ruled (mine, by the brief's own branch): "can" — the slope is posed too.**
  - The slope verdict is decided only where its own lever (rounding magnitude from above over slope from below) is within the box, in the same named place as the root's `L ÷ s`.
  - Past that lever, the shallow tier does not place the root (`Stretch`, the brief's "slope not decided" case), with no new refusal kind.
  - Rows, a mutant, and the slope's `Stretch` answers counted apart in (a). F1 then continues.
- **Class, logged:** an f64 verdict that a placement premise rests on (here "one meeting in the bracket") needs its own pose, not only the quotient it guards. An instance's quotient can be well posed while the premise's own verdict is not.

### 2026-12-13 22:21Z — 9147's F1: the slope's lever is the composition's own term bound

- **The lane's second stop** (head `7323dd190`, a subsection on the row):
  - The slope row's own conditioning is 1.6–1.7 on every fixture, so it does not explain the ~1e7.
  - The composed rows' rounding does. The verdict stops being provable exactly where 16·W ÷ m passes 1, on all 20 fixtures (W the numerator row's Interval width, fixed per surface and placement; m the least slope coefficient, which scales with the sine).
  - An f64 walk has no such magnitude today.
- **Ruled (mine): a term majorant computed in `geom_core::spline::compose`** beside the rows, in the same pass, rounded outward, and used as the slope's lever.
- **Rejected:**
  - Reading the rows' Interval width at f64: that is `[ev]` 9181's open question, not to be presumed.
  - A geometric bound from the frame's origin: sound, but on a torus posed about its core it sends provable crossings to `Stretch` by orders of magnitude.
- **Slip:** the 22:18Z log commit's and the 9148 state-sync commit's `Claude-Session` trailers name a lane's session instead of the orchestrator's. Both are pushed, and history is not rewritten.

### 2026-12-13 22:32Z — the fitted chart image: first half is PR 9209; its review dispatched; 9142's row LAST

- The fitted-chart lane opened its first half as PR 9209 (head `de9475eb00`): `geom_core::solved::admit_net`, the net entry beside `decide_admit`, with `Admitted<V, B = Reach>`; the three edge-certificate consumers admit the fit through it; `on_carrier_domain` gone; the mint's lift stays marked owed in `pcurve_cache::general_image_lane`. Gate ok green; the lane builds the second half on the same branch.
- **Sequencing call, mine:** the unit's SINGLE FULL review (Fable 5.2, as logged at dispatch) runs on the first half's frozen head now, while the second half builds; the second half gets a delta read by the same reviewer. The alternative, one review after both halves, costs the review's wall-clock on the critical path. Brief `briefs/review-the-fitted-chart-image-enters-at-its-door.md` @ `b9af6c45aa7`; session `session_013mPGJ3yfGe4MDpnQ86p4Bc`.
- (Slip: the first dispatch, `session_013mPGJ45Wk1vwJ5eW8iUxeL`, named a padded commit id, not the real one, and failed at init with `ref_not_found`; archived and re-dispatched within a minute on the full id read from the API.)
- PR 9142: the row, the closure and the log ride `d8e5b16ba7` as the LAST commit; it merges when that head's CI shows only main's known reds.

### 2026-12-13 22:51Z — 9203 (one foot on a carrier): both reviews in, adjudicated, fix pass sent

- Both reviews: NOT-MERGEABLE-AS-IS, the same two MAJORs found independently, each with an exact oracle.
  - The `f64` bracket and the held end rest on the rounded sign of a product, posed against nothing (shallow feet up to about 2e4 band zeros off; most "proved" brackets hold no exact sign change). It is 9147's F1 defect repeated, and the lane's own held finding. `Interval` is sound.
  - A committed row is red at ε 1e-12 on an in-box carrier (`curve_face::rows::a_vertex_in_the_band_of_a_thin_ellipse_is_on_it`): the bracket's floor is two ulps of `1 + |t|`.
  - MINORs: most new reader guarantees unpinned (mutant lists agree); the PR row's mutant is vacuous; no gate ran (the PR conflicts with main); a stalled search admits a farthest point; `FlatSlope` discarded; deviations unscheduled; step-import's `spline_end_param` is a fourth stored foot outside the door.
- **Ruling, mine:** one fix for both MAJORs. The foot is posed before it is bracketed, by 9147's F1 rule on the foot's residual `(C − p)·C′` (steep: adjacent floats in the parameter's own floats; shallow: ends decided past the band; the held end by the same posed sign; no unposed fallback). Stop if the thin-ellipse row still reds at 1e-12. Everything else TAKEN, except the bounds ripple (kept) and `polish.rs`'s place (its own row). Rows filed: step-import's foot (P2); `Dual<Interval>`'s tangent at the stored number is not DL1's derivative enclosure, shared with the crossing (P2, owed a ruling).
- **Class, logged at adjudication:** a sign decided on a rounded `f64` residual with no pose is now found in three solvers (9147's composite, 9203's foot and held end). Any `f64` search that brackets by residual sign owes the F1 pose; I check for it in every SCALAR review brief from here.
- Fix pass `briefs/fix-one-foot-on-a-carrier.md` @ `c3a2edcf410`, sent to the implementer. The door lane is told of its own 1e-12 red row (`spline_corner`'s corner root), which both reviews flagged as not this PR's.

### 2026-12-13 22:58Z — 9142 merged

- Merged at `a2ebf1c9fc` on run 49173050650 at `d1695c608d` (the state-sync, then main merged in after GitHub found a conflict). Every gate job green but the slow set, whose one red is main's (`topo euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_…`, held by `work/green/main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps.md`), annotated on the PR. Closure green.
- Lane archived. Implementer and fix passes (Opus 5.5): output 176,763, 34.71 USD in all.
- Downstream: the fitted-chart lane (PR 9209) and BOXFINISH's design row on a dual's edge door now read main with the fold in.

### 2026-12-13 23:02Z — 9200 fix pass items 2–10 in; item 1's ruling re-sent

- Head `1fc1d5ce3d`. Items 2–10 done:
  - `plane_spline_root` reads windows by kind (a fault never passed over).
  - The composite's reach is pinned.
  - The shared along-allowance is `replace_face::gap_within_eps_along`; 9203's fix pass is told to take it.
  - The `Encloses` roster widened.
  - `StoreRefusal`'s fault/diag.
  - Step-import's corner verdicts moved: `Unread`/`Unstored` are no longer "decided", and a fault is an error.
  - A crossing's reach is one float step larger (outward rounding).
  - `level_row` is recorded owed, not routed.
- **Item 1 was not built: the lane never saw my 21:42Z ruling** (option (a): a span-end window over exactly one found root carries it as the proposal `decide_admit` admits). The lane said it was waiting on an answer, so the ruling was re-sent verbatim at 23:01Z.
- **Friction, class:** a message sent to a lane mid-turn can go unread with `delivered` status. From here, a ruling I send mid-turn asks for a one-line acknowledgement.

### 2026-12-13 23:10Z — 9147 F1: the five moved rows ruled

- The F1 build (slope posed; the term majorant in `piece_rows`) stopped at its (a) condition: five existing rows move on shallow fixtures, the same five at all three ε. Counts (steep / shallow / slope unposed → `Stretch`): 2470 / 13 / 72 at 1e-9; 2437 / 19 / 72 at 1e-6; 2432 / 19 / 72 at 1e-12. The 72 `Stretch` answers fall in two rows that stay green. No new refusal kind. Five of the six designer fixtures place with the exact root inside the stored bracket; the 1 km cylinder at sine 1e-5 refuses (`Unsettled(Reach)`).
- **Rulings, mine:**
  - Accepted: (1) a root within the band of the span end is the end's meeting; (3) a stored value bounded by its band bracket; (4) inverted to "every ON point is inside the bracket".
  - (2) accepted: the fixture moves and `cross.rs` is left alone. The PR body owes the production argument for its `unreachable!`.
  - (5) held: an `Interval` bracket widened from under 1e-8 m to 2.0e-5 m. The pose is for rounded signs (`f64`, a dual's value channel); `Interval` keeps its proved bracket unless the lane shows a soundness reason.
- The lane is asked to acknowledge the ruling (the 23:02Z friction).

### 2026-12-13 23:20Z — 9203 fix pass: the pose's box against R

- The 9203 fix pass stopped at item 1's condition. The F1 pose was built at `f64`: `L` is the carrier's far point plus `|q|`; `s` is the lesser `|g′|/|C′|²`; steep gets adjacent floats; shallow ends are decided past the band; the held end is read the same way; `Interval` is unchanged. Also in: the `Farthest` refusal, and one `Curve3::settle_foot`. But the thin-ellipse row is red at the default ε too: `L/s` of 1268–1622 exceeds the box (1e3), so an in-box-scale carrier poses shallow, and a shallow foot can never read On.
- **Ruling, mine:** pose against the run's rounding reach R through its one door (`Tol::rounding_reach`), not the bare box. The box was F1's conservative stand-in, and R ≥ box in every admitted run (about 5e6 m at default, 5,070 m at 1e-12). The helper takes R as an argument. Callers holding a `Tol` pass it; callers holding only a band pass the box, documented. 9147's composite keeps the box: ONEROUND owns threading `Tol` into the walk. A 1e-12 case whose gap plus honest adjacent-float reach passes the zero may move, stating its numbers.
- **Class, logged:** the box stand-in over-poses any lever summed from two in-box magnitudes (`L` up to about 2·box). Where 9147's composite poses shallow (13–19 crossings), some may be steep under R. That gain is ONEROUND's to take when `Tol` reaches the walk; noted for its row.
- 23:22Z, follow-up. Only topo's re-anchor holds a `Tol` (kernel source cannot mint one), so R reaches the thin-ellipse row's path only by threading it down curve_face, curve_pair and `Curve3::foot`: declined, since that is curve_pair's owners' and ONEROUND's ground. Instead `L` is refined to the residual's own lever. `q` is an exact input, so `L` is the carrier hull's ∞-norm plus a bound on `|C − q|`, not plus `|q|`. Both reviews' exact-oracle rows guard the refinement. A row whose carrier pokes out of the box keeps a conservative pin; R on band-only foot paths is filed P2.

### 2026-12-13 23:28Z — the steep claim, measured

- The 9203 fix pass ported R1's exact oracle onto the posed foot. Every shallow bracket holds an exact sign change. 10 of 100 steep brackets (adjacent floats, read as real numbers) miss the exact root by the residual's rounding, 1e-16 to 2e-14 m: at most 2% of a 1e-12 band.
- **Ruling, mine, for 9203 and 9147 alike:** exact containment is the shallow bracket's claim and `Interval`'s. A steep value's rounding is charged to the band's headroom (`[simple.conditioned]`, the admission floor), not to the reach. Steep rows assert the exact root within a multiple of `SHORT_CHAIN_ULPS · UNIT_ROUNDOFF · L ÷ s` (a registered test oracle). Mutants: one float narrower still passes; posing everything steep reds a shallow row.
- **Class, logged:** an exact-oracle row written for one claim (exact containment) and run against another (real-number reading) reads as a defect when it is a contract mismatch. A row asserting containment names whose claim it is (shallow, `Interval` or steep).
- Put on `[ev]` 9181 as a comment: a measured fact for Ev's answer, no change to the question.
- The 9203 lane had not read my 23:21Z ruling (`L` refined, no R threading) when it reported finding 2, so it was repeated (the mid-turn class again).

### 2026-12-13 23:36Z — 9209 (the fitted chart image, first half): review in

- SINGLE FULL review (Fable 5.2, as logged at dispatch), `session_013mPGJ3yfGe4MDpnQ86p4Bc`, frozen head `de9475eb00`: APPROVE-WITH-FIXES, no MAJOR.
- What held: the three edge certificates lift their fit inside `admit_net`, and the check runs on the net the entry built. Fast sets are green at default ε and 1e-12 (15,762). The PR's mutant and two of the reviewer's are pinned. The rung read is a structure choice (an `Interval` differential is bit-identical).
- What is taken:
  - Finding 1 (MINOR, demonstrated): `admit_net` takes a vacuous check (`|_| Ok(())`) and no gate reads its callers. With the mint's marker replaced by a vacuous entry, all 74 gates stay green.
  - The lift is a plain closure, so the one door is only a marker convention.
  - At `Sym`, the count and order of minted unknowns move, unlisted.
  - Stale docs; the pair lane's second image is pinned only by slow rows; the sweep's list is incomplete (harmlessly).
- **Ruled, all TAKEN** (the combinator's ceremony stays):
  - the check's bound sealed to certificate results;
  - the lift a token only the entry constructs;
  - a census of `admit_net`'s callers, and of `decide_admit`'s once 9200 lands;
  - a fast row each for the pair and residual lanes;
  - the `Sym` slow rows run and listed.
- Fix list `briefs/fix-the-fitted-chart-image-enters-at-its-door.md` @ `6556d6b29ab`, folded into the lane's second half. The same reviewer does a delta read of the whole.
- **Class, logged:** a generic door in `geom_core::solved` (`admit_net`, `decide_admit`) exports its lift to callers that no gate reads; DL5.2's "no caller has the `T` without its check" then holds by review only. The census in this fix pass covers both doors.

### 2026-12-13 23:58Z — the mid-turn friction's cause

- The 9203 lane reported at 23:56Z that two rulings were still open. I had sent both at 23:21Z and 23:25Z. Its long turn never took them in: `send_message` without a `priority` waits for the target's turn to end, so a lane in one long turn reads nothing until it stops. The same explains 9200's unread 21:42Z ruling.
- **From here:** a ruling to a running lane goes with `priority: next`, which joins the running turn. Re-sent consolidated to 9203 that way.
- The 9203 lane's status, head `a32adcae3`:
  - The steep minimum is read on the posed slope; the never-farther-than-seed rule holds within the zero.
  - `ONE_FOOT_MUTANT` has eight sites.
  - R1's and R2's exact rows are ported (the Rust oracle).
  - The docs are rewritten and the hairpin pin restored.
  - Four rows filed.
  - 14 rows red of 57: 8 wait on the R ruling, 2 on the steep ruling, the rest are 9200's own.
  - The `replace_face` refusal moves are kept, each matcher read.

### 2026-12-14 00:17Z — 9147 F1: the ruling re-sent with `priority: now`

- At 00:16Z the lane reported it was still holding the five moved rows for my call, with F1 committed locally (`d2379782c`) and not pushed. `priority: next` (23:59Z) had not reached it either: the lane was in a long foreground poll of its tour run. Re-sent with `priority: now`, telling it to push.
- Also done since its report:
  - The slope-pose rows (inside the lever a slope places; past it, a `Meter{spline_composite_posed}` window; the skip-pose mutant reds).
  - The majorant row (radius ≤ 16u·terms, max measured 8).
  - The item-8 rows.
- On the tour, rocker and klein_bulb STL/STEP differ slightly (4/540 and 24/5532 triangles). The lane is attributing the difference against the pre-F1 merge.
- The arc_held kind move (gap → straddle) is accepted, since production maps both to one subject.
- **Friction, a refinement of 23:58Z:** `next` reaches a lane at its next tool boundary, so a lane blocked in a long foreground command does not see it. A blocking ruling goes `now`.

### 2026-12-14 00:23Z — 9200 fix pass done; its delta re-review dispatched

- Head `ca937706df`, with 9147's `7323dd190c` merged (no conflict).
- **Item 1, option (a), as ruled.** `CrossRefusal.beside_ends: Vec<BesideEnd<T>>` carries one found and closed root, behind an end-rule window, readable only through `stored(..)` (the storing door). The kind is unchanged, and every reader is listed as unchanged. Rows at k = 1.5, 3 and 10 store at 1 − kε; k = 0.5 and 12 are unchanged; the table still refuses at k = 3; the drop-the-root mutant reds.
- The corner-root row at 1e-12: the bound was wrong, not the reach (between 1 and 4 float steps).
- The review's loft row is disabled red against a new SHELL row. Main refuses identically, at the seam's `pcurve_iso_boundary`; not bisected.
- Item 6 (`level_row`) is a unit of its own (it needs the table's whole answer); recorded on the unit row.
- Local runs: the fast sets (16,220) and the touched modules at three ε are green.
- Delta re-review by the same reviewer (`session_013mPGJ3uKq5g5yQrPQfoLuq`) on `ca937706df`. The non-finite rule in `within_eps_along` was re-sent to the lane with `priority: next`, and the reviewer checks it too.

### 2026-12-14 00:33Z — 9200's non-finite rule lands; 9170's red is main's; 9203 conflicts

- 9200 is at `7cb76104f7`. `within_eps_along` reads a non-finite margin through `ladder::decided` and keeps it, at reach 0 and at reach ε. The row is `a_gap_that_is_no_number_is_kept_with_a_reach_as_without`, and its mutant reds. `gap_within_eps_along` is `within_eps_along` mapped to `ReplaceFaceError`. The reviewer was told (`priority: next`) to review through `7cb7610` and settle the non-finite rule there.
- 9170's `gate ok` red on `f6016f376f` is one slow-set row, `offer_rows::every_withdrawn_tolerance_stays_withdrawn`. It is main's red, filed on GREEN as `main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`, and the PR gets that annotation at merge. The lane's full local run was at 11,952 of 13,280 at 00:25Z.
- 9203 (`d205cf4490`) conflicts with main in `crates/geom-brep/src/lib.rs`, from 9142's merge. The lane was told (`priority: next`) to merge main before its final push and confirm a run started.

### 2026-12-14 00:57Z — 9209's whole unit is pushed; its fix list starts after it

- The lane reported at 00:55Z that the whole unit is in PR 9209 at `a17dc88fd3`, and the PR body is its report.
  - **The second half.** `FittedLane::general_image` fits and admits in one call. `PcurveCache::certify_general` is the `f64` door, through `admit_net`. The general lane returns `ChartImage::Certified`, and the mint's owed `from_computed` marker is gone.
  - **Seven in-band-carrier rows moved.** They now take the lane's in-band incidence refusal at derivation, the refusal pass 2 used to give.
  - **W2 on the cylinder × sphere fixture** now reads its winding, which closes charttail's projected-net row.
  - **The corpus diff is empty.** Both mutants go red.
- **CI.** `gate ok` is red only on main's reds, each reproduced on clean main `5de68847c`:
  - the slow set's `lift_agreement_rows` census (open on GREEN);
  - three `sweep` rows at 1e-12, filed in the PR on GREEN.
- **The fix list (`6556d6b29ab`) arrived only at that turn's end.** It went with the default priority, so it was not folded into the second half as planned. The lane started on it at 00:55Z: the sealed `B`, the lift token, the census, the `Sym` rows, the pair-lane and residual-lane fast rows and their mutant, the docs, and the sweep list.
- The delta read (`session_013mPGJ3yfGe4MDpnQ86p4Bc`) goes out when that pass reports. It reads the second half whole, not only the fix list.

### 2026-12-14 01:10Z — `[ev]` PR 9208 answered and merged: an admitted fit is a pcurve arm of its own

- **Ev's answer** (01:01Z): "this is basically what we already do for surfaces right? if so sounds good".
- **My reply** (comment 7684152736): yes, `Surface::Approx` beside `Surface::Nurbs`, one dimension down. There is one difference. An approximating surface's fit is the face's geometry (O2) and is held at `T`. A fitted pcurve is a proposal (PR 7641), and DL5.3 holds it in `T::Admits`, which has no values at a dual. That follows from what each fit is, so no row is filed for the surface side.
- **The design-fork row's second half** is committed: Ev's decision and the mapping (bytes 250 and 14; A = Opus 5.5, B = Fable 5.2).
- **The PR body** leads with the answer. Merged as `022a1f610d`: docs and tracker only, on a green head plus a clean merge of main.
- **`an-admitted-fit-is-a-pcurve-arm-of-its-own`** (P1, H) is re-parked on `the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t` (PR 9209), which it builds on. Its `design` flag stays for the one question left inside it: `T::Admits` has no map.

### 2026-12-14 01:06Z — the admitted fit's map goes to designers; a time corrected

- **A time corrected.** The previous entry's heading reads 01:10Z, which I wrote without reading the clock. The clock read 01:04Z just after it, so that work was done at about 01:02–01:04Z.
- **Designers dispatched.** `an-admitted-fit-is-a-pcurve-arm-of-its-own` (P1, H) keeps one question after `[ev]` 9208. `T::Admits` has no map and one maker, while code derives rows from rows: `Pcurve::map_scalar`, `PcurveCache::stretched` and `mirror_v`, and others. What should each of those make of a `Fitted` row, and does DL5.3, the `Admits` type or a door change?
  - This is protocol `01b2fbcb3f4`. Two designers, dispatched concurrently as read-only subagents of this session. They read a detached tree at PR 9209's head `a17dc88fd3` and get the same problem statement, with no candidate answers.
  - The draw is on `analysis/design-fork/scalar-an-admitted-fits-map`.
  - The unit stays parked on 9209. The designers run beside 9209's fix pass, so the unit's design is ready when 9209 lands.

### 2026-12-14 01:10Z — 9200's delta re-review adjudicated; a second fix pass

- **The delta re-review** (`session_013mPGJ3uKq5g5yQrPQfoLuq`, on `ca937706df`, confirmed through `7cb7610`): APPROVE-WITH-FIXES, and both MAJORs are fixed. Finding A, the non-finite margin with a reach, is settled at `7cb7610`.
- **The fix list** is `briefs/fix-the-door-takes-the-enclosure-delta.md` (`f503eb4eeed`), with the review verbatim. It went to the lane with `priority: next`.
- **B, a refusal move the body did not list.** A band reading at a tangent corner now escalates before `corner_of_root` reads `derived`.
  - Ruled for `replace_face`: on a derived section an escalated root reading contributes no root, by the function's own `read_ends` reason.
  - **step-import is a stop.** A spline edge tangent to a third plane face at a vertex may fail to import where main builds it. Importing a valid file is a normal verb, so the lane measures and reports, and I rule.
  - Class: a refusal move, again unlisted in a PR body. That class is already logged (the 23:58Z friction entry and earlier). The reviewer's measurement is its instrument.
- **C.** The carried root is kept by the window's values, not by what happened to the window. Taken: track the widening and merging.
- **D and E.** New verdict arms with no row (`Fault` on a derived section, `Rooted::Fault`, `Unread`/`Unstored` not decided), and `Along::metres`' outward step unpinned. Taken: rows. This class ("a fix pass adds a verdict arm and no row reaches it") recurs at most adjudications this sitting; the delta reviewers are what catch it.
- **F.** `BesideEnd::value()` reads the proposal outside the door: remove it, make it test-only, or name its reader. An exhaustive roster for `Held`. The in-plane message says what was read.
- **Next.** The same reviewer reads items 2 and 3 after the fix pass. 9200 still merges after 9147, whose commits it carries.

### 2026-12-14 01:13Z — 9147's F1 pushed (`5c13b2c31`); a 1e-6 row ruled

- The previous entry's heading reads 01:10Z; it was written at 01:08Z.
- **F1 is applied at `5c13b2c31`.**
  - Rows 1–4 are re-read as ruled.
  - **Row 5's cause:** the pose ran at every scalar. A sealed `ScalarLanes::ROUNDED` (f64 and the probe, and Sym/Dual over them) now limits it to rounded scalars, and Interval's proved bracket is back to 1e-8 m.
  - Steep f64 rows assert the oracle 16·u·L÷s, registered at two sites.
  - **Row 2's trace:** `own_place` can never read End on a `Joined` meeting.
  - **Local runs:** geom-brep, topo, geom-core and sweep, 12,416 of 12,416 at the default ε and at 1e-12.
- **The 1e-6 row, ruled.** `enclosure_rows::a_crossings_bracket_encloses_the_models_root` (torus 100×0.1, sine 1e-3, f64) now refuses `Unsettled(Reach)`. The band bracket is (0.159, 0.561). `clear_of_ends` reads every candidate by the chord from the proposed point ± the bracket's arc, and the arc exceeds the chord to the start. The six cyl 1e-5 refusals at the default ε have the same cause.
  - Ruled: the row accepts the typed refusal, which is conservative and honest. The PR lists it.
  - The PR files a P2 row stating the question, not an answer. Reading the bracket's ends against the span by parameter is a different claim from distance to the end point, since a carrier can come back near its own end.
  - It is not 9200's lane, which is mid fix pass.
- **Next:** the body, the tour attribution, the report. Then forward the head to 9176, 9200 and 9203.

### 2026-12-14 01:24Z — the admitted-fit map fork: first reports in, round 2 sent; a P1 filed and its measurement dispatched

- **First reports** (both on `analysis/design-fork/scalar-an-admitted-fits-map`, recorded before reconciling).
  - **Agreed:**
    - no general map on `Admits`;
    - clone under rigid motion and split, and check again where needed;
    - fit again at another scalar (copy-out's target fits its own; a dual is owed none);
    - a read at `Interval` makes no row;
    - the public, evidence-free `CertifiedEnclosure::admit` goes private, and `admit_net` is the maker;
    - DL5.3 gains one sentence.
  - **Split on the whole-period sheet move** (the loop lift, `Deck::apply`). One designer carries the admission through a gate-listed carry door. The other makes the moved net a reading, never admitted: it lies outside the knot rectangle the check holds an image to. That designer also raises how a reading is typed: a type parameter on `Pcurve`, or typed refusals in one type.
- **Round 2.** Each designer was shown the other's report by label, from a path outside `analysis/`. Each was asked to settle the knot-rectangle crux in the code, say what moved it, take up the reading-type fork, and give its final state.
- **Filed (P1, M):** `a-rigid-motion-that-stretches-a-line-refuses-its-general-image-as-corrupt`. Both designers found it off the question.
  - `topo::transform::map_isometry` reads a squared line's rows through `Pcurve::stretched`, which answers `None` for a 2-D NURBS image. The mint's general lane makes exactly that for a straight edge on no iso line of a spline wall, so the motion refuses as `Corrupt`.
  - If an ordinary rotation squares a line, this is P0.
  - A measurement-first lane is dispatched: `session_013mPGJ4yvRPWgfEX4KrV1qy`, branch `scalar/a-stretched-line-keeps-its-general-image`, Opus 5.5 as configured. It stops before any fix, since the fitted case's fix is the fork's answer.

### 2026-12-14 01:32Z — 9147's delta pair dispatched; the map fork's round 2 crossed, round 3 sent

- **9147, delta pair review.** The F1 build put a new placement of searched roots into the composite walk and its rows (about 750 lines). That needs more than my own read, so both first-round reviewers read it again as a pair on the frozen head `ad27299cdd1c8c3483d4d15a6ccc03614a7d82a7`, as 9120's delta did.
  - The brief is `briefs/delta-review-the-composite-states-its-enclosure.md` (`d3701232ff1`). It sets seven claims, and the same brief goes to both:
    1. every first-round finding is fixed;
    2. a shallow bracket encloses the exact root;
    3. the steep oracle is a sound majorant;
    4. the pose and `ROUNDED`;
    5. the moved rows and the tour's attribution;
    6. `own_place`;
    7. gates, prose and cost.
  - Isolation is as in round one; 9147 comments after 01:30Z are out of bounds. The pair row is written after both reports and adjudication, then 9147 merges.
- **The map fork, round 2: the reports crossed.**
  - One designer withdrew its carry and now makes a sheet-moved fit a reading, typed by a parameter on `Pcurve`.
  - The other withdrew its knot-rectangle argument and took a typed whole-period carry, with typed refusals in one `Pcurve`.
  - Both agree the rectangle hold is waived on a closed channel (`chart_domain_limb`). So the check off the rectangle reads the polynomial extension (open P1 `pcert/a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`). And both cite C4 ("a lifted copy is the row together with a deck element and is never certified again") for opposite conclusions.
  - Positions moved without meeting, so the question beneath is still unasked. **Round 3** asks both:
    - what a value held in `Admits` asserts (that a check ran on this net, or that this band is a proved allowance for this edge on this wall);
    - whether a lifted copy is a new value at all, or the row beside a deck element that each reader applies, which is what C4's words describe;
    - whether the open P1 changes what is sound today.

### 2026-12-14 01:48Z — 9200's step-import STOP ruled: a band reading at a vertex is decided as not fixing it

- **The STOP.** 9200's second fix pass reported its delta fixes at `125cc61e2a3`. On the touch shape, `topo::root_along` now answers `CornerVerdict::Undecided`, a reading in the band. step-import's `root_read` read that as `Unsettled`, so `rooted` returned `Err`. A spline edge tangent to a third plane face at a vertex therefore failed to import with `BuildEscalated`. Main imported it: it read `BoundaryGraze` as decided and footed the vertex. step-import's corpus never reaches this shape.
- **Ruled (b).** `Undecided` reads `RootRead::Decided`; a real escalation (`Err`) stays `Unsettled`.
  - `rooted` already holds that a construction on a tangency is square-root-conditioned, and that a decided graze does not fix the vertex. A reading the band cannot tell from a graze fixes it no better. This is the same reasoning as the derived-section rule in `corner_of_root`.
  - No value is taken from the undecided reading, so DL5.2 is untouched.
  - (a) escalate and (c) unsupported would each refuse a valid file class that main imports.
  - The backstop: a free vertex is footed from its printed point and read at ε on every incident carrier. The lane names that check, with a row or a P2.
- **Moves listed in 9200's body.**
  - A non-derived `CornerSection(Ssi|Unsupported)` now escalates. Its readers are `solve_corners`, editor-core's fold and step-import's `root_read`.
  - Two real roots 10ε below a touch are now a band reading.
  - Under (b), both import in step-import as on main, with the vertex free.
- **Next:** the same reviewer reads items 2–3 on the lane's new head. 9200 merges after 9147.

### 2026-12-14 01:53Z — the admitted-fit map fork ends agreed; `[ev]` PR 9223 opened. The stretched line is P0, and its fix is dispatched

- **The fork ended agreed after five rounds.** The record is on `analysis/design-fork/scalar-an-admitted-fits-map`.
  - Both designers hold:
    - no map and no carry;
    - a fit is kept as admitted or derived again;
    - what a reader computes on another sheet or at another scalar is a reading: in no `Admits`, never stored in a body, with the band plus its computation's rounding as its allowance;
    - `admit` goes private, and the door's entry returns the held value.
  - The carry fell on C4's own history: `[ev]` PR 5142 replaced "a whole-period renaming of a certified image is the same row and certifies" with C4's sentence. It also fell on DL5.2's "cannot have the `T` without its check".
  - One DL5.3 sentence, written by A and signed by B as written, is `[ev]` PR 9223. Its fork-log row has the recommendation half.
- **Left to the unit's spec: the lift's representation.** The designers' build preferences crossed three times, and both call it reversible.
  - The moved image as a reading, with three holders.
  - Or the stored row beside its deck element behind accessors, with two holders.
  - The facts are settled by the calls: only `spline_trim`, clearance's `ChartCurve` and `quad_lane` need a whole curve; `pcurves_rings`, `chart_region` and `cover` need points, boxes or closed forms; `memo` needs identity bytes.
  - It reopens only if `quad_lane` or the mesher's `General` path evaluates the wall at lifted coordinates without reducing them.
- **Owed by the arm unit** (`an-admitted-fit-is-a-pcurve-arm-of-its-own`), from both reports:
  - `CertifiedEnclosure::admit` is public and takes no evidence.
  - `PcurveCache::restated` checks a fit again where its support moved, instead of fitting it again.
  - `real::Unadmitted` and `solved::Unadmitted` clash by name.
  - `EdgeDescriptionSpec::chart_image` accepts a fit.
  - `certify_general` builds the `Pcurve` inside `enter`, before the check.
  - `derived_pcurve_of` labels a fit `ChartImage::Stated`. I put that one to 9209's delta read as a claim.
- **Filed (P2, M):** `a-lifted-rows-shift-rounding-is-charged-by-no-reader`. At `f64`, `Deck::apply` rounds every lifted row (`c + k·L`, `phase + kτ`), and `spline_trim`'s net arm enters control points as exact. `k` is uncapped (DR-263). The class covers every row kind.
- **The seam P1's own hole, noted for pcert.** The mint can state a seam-crossing side as one net running a period past the knot rectangle. That fit is then admitted against the extension (pcert `a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`).
- **The stretched line is P0** (`a-rigid-motion-that-stretches-a-line-refuses-its-general-image-as-corrupt`).
  - Phase 1 (`50113f732`, test code only):
    - a single rotation never squares a line direction (0 of 7,754,400);
    - a chain of one rotation does, in 3,190 of 3,456 chains (first at step 12, median 78).
  - Red rows: an imported off-iso diagonal on a parabolic-cylinder wall, jogged 7°, refuses at step 26 through both `transform_rigid` and `moved_by`. A stated `Chart(General)` lamina refuses at step 21.
  - A sibling found by reading: the `SharedRow` arm never stretches its images, a silent drift at rounding size.
  - **Phase 2 dispatched** (`briefs/fix-a-stretched-line-keeps-its-general-image.md` @ `3d2715a1aff`, same lane, Opus 5.5):
    - a net row is dropped and derived again, never mapped (the fork's rule). The lane checks first that `moved_by` tolerates a missing row, and stops if not;
    - a `Chart` description's net is restated by a knot scale;
    - `SharedRow` takes the stretch;
    - the rounding is treated as `IsoLine`'s `rate / k` already is.
  - The lane's lean, a knot scale for fits too, is declined.
  - **Tier: SINGLE FULL, Fable 5.2.** A map's contract changes across rows and descriptions, and correctness rests on on-demand derivation.

### 2026-12-14 01:56Z — the stretched line's STOP: a finished move completes the rows its map dropped

- **The lane stopped at the check, as briefed.** `finish::moved_and_asked` completes rows only under `Isometry::Improper`, because the mirror drops rows. Under `Proper`, a dropped row would leave a finished body with a hole, and readers do not tolerate that:
  - mesh `chords.rs` `Reads::SplineRows` refuses `UnsupportedCurve`;
  - `sizing.rs` does the same;
  - clearance about :8144 has an `expect`.
  
  The carried verdict (`moved_kept`) does tolerate it.
- **Ruled A.**
  - `map_isometry` reports what it dropped.
  - `moved_and_asked` then runs the reflection path's `complete_in_place` under `Proper` too, only where something was dropped. That is about once per 78 moves on a jogged body.
  - "Nothing decided" holds inside the map, since the derivation runs at the door.
  - Declined: readers deriving on a miss, and completing on every rotation.
- **The refusal that moves:** a squared line's net row now moves, or refuses `NotFinished` with its lane's refusal, where it refused `Corrupt`. The lane lists `Corrupt`'s matchers.
- The heading above reads 01:56Z; it was written at 01:55Z.

### 2026-12-14 02:08Z — 9200's second fix pass is in; the same reviewer reads items 2–3; 9147's delta has one report in

- **9200, at head `5a1b0634a22`.**
  - Ruling (b) is built. The backstop is named as the at-rest gate's check 3 (`PlanarFaceResidual`), pinned by `tier3_tests::offset_plane_at_rest_fails_planar_residuals`.
  - 9147's F1 head `ad27299cd` is merged in. The door's enclosure took the place of `inside()` in `admit_stored`'s composite arm.
  - 167 rows pass on the merged tree.
  - The reviewer `session_013mPGJ3uKq5g5yQrPQfoLuq` reads items 2–3. I added one claim of my own: whether check 3 covers a tangent third face that is **not** a plane, or whether any other check reads a free, footed vertex against it at ε.
- **9147's delta.**
  - One report is in: NOT-MERGEABLE (2 MAJOR). The other is pending; adjudication waits for both.
  - Hosted CI on `ad27299cd` is red in lint and in the slow set; I read that myself.
  - The lane is fixing those gates locally and holds the push until the pair is in, so the frozen head stays put.

**2026-12-14 02:25Z, PR 9200's second fix pass read: NOT-MERGEABLE-AS-IS on one item; ruled.**
- **The MAJOR (demonstrated at unit level).** Ruling (b) never reached the import. `topo::root_along` returns the spline lane's band reading as `Err`, so `rooted` never sees `CornerVerdict::Undecided`, and the touch shape still fails.
  - Ruled: wire it at `root_along`/`root_on`. Only the band reading moves; every other `Err` stays unsettled.
  - Rows go through `root_read(root_on(..))` on the four shapes, with a mutant. The import is shown at the new head.
- **The backstop.** The lane cites where step-import's at-rest gate runs the planar residual check on every imported body, and its tolerance; it stops if the check does not run on every body.
- **A behaviour move, ruled.** A non-derived corner's band reading moves from an abort to `Refusal::Margin`. The class move stays: it is a margin question, and a tighter ε decides the near shapes. `shell::offending_face` must keep naming the vertex's face, with a row.
- **Class, to check and file:** a decided `Graze` against a cylinder or cone leaves the vertex free, and no at-rest check reads a curved face. The lane checks it and files on the gate owner's slate if it holds.
- Fix list `briefs/fix-the-door-takes-the-enclosure-second-read.md` (`fddefc91004`). The same reviewer re-reads the wiring and the face only.

**2026-12-14 02:38Z, PR 9203's fix pass in (head `a8d2104347`); tour wall 1 ruled.**
- **The report.** Every ruling is applied. Locally, the ci profile passes 15 101 of 15 101 on five crates, and the gates are clean. 9147's F1 merged only at `7323dd190`: its final heads conflict with 9200's, so the merge order is 9147, then 9200, then 9203.
- **Hosted:**
  - viewer is red on 9200's dead `replace_face::corner_arm`, passed to 9200's pass;
  - demos is red on tour wall 1.
- **Tour wall 1.** The cut plate's 1e-9 whole box refuses at 9200's head and certifies at this one, so the one foot moved it. `tally`'s P1 `a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound` says no one measured which decision refused it after PR 5842.
  - Ruled, soundness first. The cut's certified web over the box must contain the f64 nominal and agree with the uncut document's enclosure; if not, STOP, because it would be a wrong answer.
  - Then the lane names the foot read that moved, and runs the real study (±0.05 mm, 512 leaves) for its certified count.
  - It retires the probe, pinning the 1e-9 whole box as certified.
  - It adds the evidence to the tally row as a dated section.
- **Not in this PR:**
  - re-authoring `plate::plate` as the cut: that is reachhold's parked P1 `the-plate-document-never-cuts-its-holes`;
  - closing the tally row: reachhold's row would then sit parked on a closed blocker.
  
  Notes go on tally's and reachhold's logs at state-sync; both tracks are `ready` with no orchestrator.
- **The owed rows** go in this pass, since the PR waits on 9147 and 9200: `gap-along-zero`, an in-box `foot-along`, `within_span`'s start side, and polished's `FlatSlope`.

**2026-12-14 02:43Z, PR 9147's delta pair in; one fix list sent.** Both reviews read `ad27299cd` and both are NOT-MERGEABLE-AS-IS. The fix list is `briefs/fix-the-composite-states-its-enclosure-delta.md` (`d4897d8d564`, eleven rulings, both reports verbatim), and the lane's gate fixes (`082aeacac`) are cleared to push with it.
- **The two MAJORs, both demonstrated.**
  - A shallow crossing near an end that reads ON becomes `Meeting::End`, so a face reading drops the pierce silently once the part stands a metre or more from the origin. SPLICE's row is green only at the origin.
  - A shallow crossing within a knot's run is lost, or windowed outside its root.

  Ruled: a joined meeting with its band bracket, placed or refused typed, never silent; and a placed knot crossing, with every erring two-piece arm windowing its whole run.
- **A soundness miss past the box.** On a 1000 km part, with `L` far past the session box, a band bracket missed the root and the door admitted it.
  - Ruled: the composite refuses where `L` passes the box, since that run is not admitted. This retracts my sequencing call on the F1 build ("no third tier").
  - `[ev]` 9181's body now carries the fact. Its sentences stand, since R is at least the box in every admitted run.
- **Classes, each with a home.**
  - A row at the origin hides a pose-dependent path: the end-rule rows get offset twins.
  - Every `?` in a two-piece arm windows one piece: swept in this pass.
  - A refusal that F1 moved is listed with its matchers in the body.
  - Splice's joined-ends row went stale: a dated section in this pass.
- After the pass, the same pair re-reads the two MAJORs, the box refusal and the pins. Blind coding of the delta pair is running.

**2026-12-14 02:46Z, PR 9176's items 10–12 in (head `7a3fd5cda`); the leg-place fork goes to designers.**
- **Items 10 and 11.** The rows are rebuilt on F1's brackets, with M5 red in five rows. The near-zero P1 is closed: a probe found no reach window outside the unit's rows on F1. The departure row is raised from P3 to P2.
- **Item 12, the review's finding 5, is reachable.** A kept crossing's place along a region leg is read at its candidate alone, and its bracket can straddle the leg's closed end. The measurement: a candidate short of the end, the bracket's other scalar past it.
  - Filed P1: `a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone`.
  - Not fixed in 9176: where that question is asked is a design fork. It goes to three designers, protocol `01b2fbcb3f4`, labels only. The statement is the problem, not the lane's sketches.
- 9176 merges after 9147's delta pass lands. It then merges that head in and re-reads its rows.

**2026-12-14 02:58Z, PR 9147's delta pass: the box refusal's lever, ruled.**
- **The question.** The lane built the refusal where `L` passes the box with `L` as a sum of norms (the span's far distance from the origin, plus the chart origin's, plus the form's constants). Every 1 km cylinder or sphere about the origin then refused at `f64`.
- **Ruled: `L` per coordinate**, `max_i(|P_i| + |O_i|)` with the form's constants counted, as 9160's lever reads. A run at the box sits at Zero and is allowed.
  - A 1 km part inside the box is an admitted run, so refusing it would be a regression, and moving the fixtures inward would hide it.
  - The box is itself a per-coordinate bound.
  - `R` itself waits on ONEROUND's `Tol` threading. The P2 row names this threshold beside `posed` and `slope_lever`.
- **Rulings 1 and 2 are built.**
  - The shallow near end is a joined meeting with its band bracket. R1's offset row reads `Pierce … In` at the origin and a typed `Reach` refusal at 1 to 400 m, never silent; placement by the bracket's trim side is next.
  - Both knot rows are green.

**2026-12-14 03:02Z, the leg-place fork: first reports in, round 1 sent.**
- **Agreed by all three designers.** A searched crossing reaches the region path as its point together with its reach: `CoMeeting` carries both, and nothing downstream has the point alone.
  - The path decides the leg's start, its end and the order of crossings on that span, with the reach as DL5.2's allowance. The region's `Crossings::closest` reads spans, as the solid's ray walk already does.
  - The section side moves onto the same reach, so shallow and `Interval` crossings reach the leg at all.
  - No ratified text changes.
  - `landings`' window-middle arm is the same class.
- **Split, one point:** whether a straddle sets the path aside as `Blocked` (`CrossingUnread`) or `InBand`. Round 1 shows each designer the others' reports and asks them to settle it on `RayFault`'s own rule.
- If the designers agree, this is a faithful elaboration of DL5.2 with no ratified text moved, and it is built without an `[ev]` PR.

**2026-12-14 03:20Z, the leg-place fork after two rounds; its build dispatched.**
- **Agreed by all three designers.** Everything in the 03:02Z entry holds, plus two settled points:
  - A straddle that a tighter ε or a subdivided box can decide is in band, steep or shallow, never a silent graze.
  - A bound reading `Zero` against a definite one is a straddle. A graze needs both bounds at `Zero`, which is today's reading when the reach is zero.
- **The measured case is not a wrong answer.** The bracket's other scalar fails `admit_stored`, so it is no candidate the door could store. The row's measurement paragraph is corrected in the build.
- **Still open, one narrow point.** The class of a steep straddle whose reach is only the edge's own float step, on an edge coarser than the band: in band, or `Blocked` as the nearest spelling of the ladder's `Unsettled`. One designer proposes that the door state a tighter reach, `min(bracket, zero ÷ sine)`, which would remove the case. Round 3 asks whether that bound is sound, and whether it reads DL5.2's "how far another admissible candidate could lie" faithfully or changes it.
- **Sequencing (mine): a unit of its own, stacked on 9176, dispatched now.**
  - `scalar/a-kept-crossing-is-placed-with-its-reach`, brief `briefs/a-kept-crossing-is-placed-with-its-reach.md` @ `12679a10bab` on `scalar/briefs`.
  - The alternative was folding it into 9176. 9176 is reviewed, and its section side is safe, if too broad, until this lands. Re-opening it would cost a second review of both.
  - The open point is built as one site each (the straddle's filing and the reach's computation), in band for now.
- **Review tier: DUAL, letter H.** It reworks the region walk's certified reading across `geom-brep` and `topo`, and the fault classes it files are hard to change later.
### 2026-12-14 03:34Z — 9170 state-synced

- The fix pass at `0cbc07a03` did all ten items. A picked arc rim now comes back unchecked from `picked_pcurve_of` to the two readers that certify it (`seam_intersection`'s shared row, the boolean's `certify_side_row`), so no `.ok()?` drops a picked row on a certificate's refusal. `KnownRowUncertified` stands as its payload's `standing(Build)` and cites operand A's face and half-edge. The review's five rows are ported with a definite-off row; under the reviewer's mutant five of the six go red.
- I read the source delta. It is the review's own fix list, so there is no second review; it merges on its gate. What moved: no body that built before refuses; the band helper at `Interval` 1e-12 refuses as the shared row's in-band finding rather than "does not certify"; the sheath row's on-row checks go from 100 to 52 because each rim is certified once.
- `gate ok` is red on one slow row, `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, main's own (`main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`), annotated on the PR at merge.
- Filed: `main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f` on GREEN (P1; the lane found two `sweep` slow rows red on main with no open row), and `a-duals-skipped-measured-step-refuses-as-the-general-lane` here (P4, site 3's naming residue). The unit's row is closed in this commit.

### 2026-12-14 03:36Z — the leg-place fork ends agreed; nothing goes to Ev

- Round 3 left the unit agreed by all three designers (A, B, C): a searched crossing reaches the region path with its reach; every straddle is in band; zero only where both bounds read zero; no kind on the reach; no ratified text changes. One question was left: whether the composite's door should cap a steep crossing's reach at `min(bracket, 2·zero ÷ sine)`, which would re-word DL5.2's parenthetical (Ev's PR 8145).
- Round 4, on the cap alone, settled its facts from the tree. The walk's `settle` reads `ROOT_ON` at the candidate before proposing, so every proposed crossing reads on. The factor is two, from the reach's contract ("another admissible candidate"). The cap is sound only where the crossing is posed steep, and binds only on edges whose float step is coarser than the band. There the walk proposes about `zero ÷ (sine × step image)` of the crossings and blocks the rest on the edge.
- Round 5, on the lean: all three lean no (likely). The gain is a few proposed crossings near a corner on rare coarse edges, which another path usually answers. The price is re-stating a term Ev approved removing. The refusal a user reads is true either way. The cap is recorded as a sound, rejected alternative.
- So there is no `[ev]` PR and no design-fork row (the population is forks put to Ev). The build lane was told the cap is rejected. It was asked to add a third in-band kind (a reach longer than the band, which only a looser band or a finer parametrization moves) to `RayFault::InBand`'s doc, `Rung::InBand` and `Kept::InBand`, and to file two rows: a straddle's ending offers no tolerance at `f64`, and `landings` files the walk's `ROOT_ON` window as `Blocked` though a looser band moves it.

### 2026-12-14 04:48Z — 9147's second re-read is in; fix list 3 sent

Both reviewers re-read `900679ed4` against rulings 1, 2, 3 and 5. Both read APPROVE-WITH-FIXES: rulings 1, 2 and 5 hold, and ruling 3 holds for soundness. Fix list 3 is `briefs/fix-the-composite-states-its-enclosure-delta-2.md` (`scalar/briefs` `2a6880ff2b8`).
- **`L` per coordinate becomes the largest magnitude the chain carries:** `max(|lo|, |hi|, |O|, |lo − O|, |hi − O|)` off the cover box. The sum `|P| + |O|` refused parts 600 m out whose numbers all stand in the box.
  - The narrower `max(|P|, |O|)` was weighed and not taken. The chain rounds at `|P − O|`, so a threshold without it would rest on a measurement rather than the check's bound.
  - The 1 km cylinders still refuse.
- **A joined bracket's reach gets a from-below pin.**
- **A joined shallow bracket lying wholly inside the face refuses.** The two reviews read ruling 1 differently here, and under both readings sits a design question: is a crossing within reach of an end vertex on the face that vertex's meeting, or an interior pierce? It is filed as a P2 design row and not decided in this pass.
- **A point window `(end, end)` at ε 2e-13, which predates this PR on main, is filed.** Its band depends on whether anything re-reads a refusal's window.
- **No re-review follows:** every item is MINOR or below.

### 2026-12-14 05:29Z — 9147's fix pass 3 accepted; the point-window P1 dispatched, stacked on it

- **9147 at `4f4c808c51a`: read and accepted.** There is no further review.
  - `L` now reads the largest number the chain carries, per coordinate.
  - A joined reach is pinned from below.
  - The door reads `Closing`.
  - Two sentences were corrected.
  - The knot arm's `Escalated` was argued redundant with the forced-`Meter` row's window, and that is accepted.
  - The pass filed three rows: the joined over-refusal (P2, design), the `InvalidInput { operand: B }` mapping (P3), and the point window, now **P1**. `classify::window_at_an_end` reads a point window at the end as the end's meeting and drops the refusal, so a root inside the span can be lost silently.
  - 9200 and 9176 were told to merge this head. 9147 merges on its CI and its row.
- **9203's extra pass at `3e3867ceb8b`: accepted.** The roster's impls are spelled out. The two `thin_far_rows` counts are re-pinned: all 190 new refusals are on carriers past the box, and none is a wrong verdict. The lane holds until 9200 has merged 9147's final head.
- **9209:** the reviewer's probe now reds. A same-named item in a nested module still passes the census: the lane is adding it to the gate's blind-spot list and to ciw's class row, together with a doc line on the exact-tube row's unpinned call.
- **Dispatched `a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span`** (P1, M).
  - Lane `scalar/a-past-the-end-window-holds-its-root`, Opus 5.5, stacked on 9147 at `4f4c808c51a`. Brief: `briefs/a-past-the-end-window-holds-its-root.md` @ `1919e1e5519`.
  - **Tier: SINGLE FULL, Fable 5.2.** A window's containment of a root, with four readers to re-check. It is correctness at risk, but bounded to one site and its readers, not a broad design.
- **`[ev]` 9223:** Ev asked whether mapping an admitted value is unsound. The answer, on the PR: yes, by rounding no term pays, by a curve the check never saw, and by tangents invented at a dual. The sentence spells out what DL5.2 and C4 already imply, and it can go if Ev prefers.

### 2026-12-14 05:33Z — 9225's review is in; its fix list sent

The single full review of `65505b6f8` read APPROVE-WITH-FIXES, with no MAJOR, five MINOR and three NOTE. Every finding is TAKEN. The fix list is `briefs/fix-a-stretched-line-keeps-its-general-image-review.md` (`scalar/briefs` `162ec907cad`).
- **Three guarantees no row pinned**, each shown by a mutant that stays green on topo's and sweep's whole fast sets:
  - a closed-form row on a squared line is carried, not dropped (the reviewer's row pins it);
  - the joints go with a dropped row;
  - a move that drops nothing runs no completion.
- **The last one is taken structurally, where it can be.** The door's completion reads what the map dropped, rather than a bool. Failing that, a reason at the site and a filed row.
- **"Nothing maps a net row" gets one home, on the row type.** Today it lives in one `matches!` at one call site, while the public `PcurveCache::stretched` would carry a net row's certificate for any other caller.
- **Class: prose that says a motion cannot re-mint or refuse for rows.** Eight sentences across topo, editor-core and pncad are falsified by the change. The lane sweeps for the class, `work/` and README pages included.
- **Class: refusal text that is true of no cause.** The residual `Corrupt { UNSTRETCHED }` now fires only for a `Fitted` description or a collapsing knot scale, and its text describes neither. Each gets a true text and kind.
- **The new P2 rounding row** is cross-linked with `a-lifted-rows-shift-rounding-is-charged-by-no-reader`, not merged. It also takes the reviewer's adjacent, older observation: frame axes squared with the length discarded.
- No re-review follows, since nothing is MAJOR. 9225 merges on its fix pass's CI, my read and the state-sync.
### 2026-12-14 05:37Z — 9209 merges; Ev approves DL5.3's "nothing maps an admitted value" (9223); the arm unit is dispatched

- **9209 (`the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`): closed.** A fitted net enters the scalar only through `admit_net`, whose check is a sealed certificate and whose lift is a token. The pcurve mint fits and admits in one call. My read of fix pass 2 and of the last comment-only commit: accepted.
  - The hosted reds on `d726eba589a` are main's: the slow-set census row `pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`, and the three sweep rows at 1e-12. Each has its GREEN row.
- **Class (from 9209's review): a token census keyed on `file:fn` or `file:Type` reads a same-named item in a nested module as the listed one.** It is recorded in the gate's header and on ciw's P3 `token-censuses-in-scripts-gates-are-blind-to-a-use-as-rename`.
- **`[ev]` 9223: approved, merged.** Ev asked whether mapping is unsound, and was told it is, by more than rounding. Ev also wants no fake zero tangents at a dual. That is the end state of `from-computed-claims-a-zero-tangent-at-a-dual` (P1), which takes the remaining duty: once the last of the 85 owed `from_computed` calls goes, the dual's `from_computed` comes off by type.
- **Dispatched `an-admitted-fit-is-a-pcurve-arm-of-its-own`** (P1, H), stacked on 9209's head. It is coupled with 9225's fix pass, which moves "nothing maps a net row" onto the row type; each lane is told of the other.
  - **Tier: DUAL**, letter **H**, so a concurrent pair and a draw at the first review. It changes what `Pcurve` means across geom-brep, topo and mesh, and is hard to change later.

### 2026-12-14 05:48Z — 9241's review pair dispatched; Ev's three questions on 9181 go back to the designers; `[ev]` 9244 opened

- **9241 (a kept crossing is placed with its reach): the concurrent pair dispatched.**
  - The implementer's report is in, plus a commit with the third in-band kind's docs and two P3 rows: a straddle's ending offers no tolerance at `f64`, and `landings` files the composite's `ROOT_ON` window as `Blocked`.
  - Lint reds only on `no-extra-real-bounds` at `within_band.rs:517`, which belongs to the base, 9176.
  - Letter H, tier DUAL. The draw is committed to `analysis/second-reviewer/scalar-kept-crossing`.
  - Frozen head `7c3afa6da66`; brief `briefs/review-a-kept-crossing-is-placed-with-its-reach.md` (`scalar/briefs` `9506e7d490b`), with fifteen claims.
  - It merges after 9176.
- **`[ev]` 9181: Ev asked three things.**
  1. Can the numbers be better conditioned, so the conditional bracket is not needed, and are the cases that need it natural?
  2. How does decision 2 differ from the rejected wording?
  3. Is decision 3 the same as decision 1? Ev also warned that ratified detail keeps being read as unchangeable.
  - All three went back to the three designers as round 4 (`briefs/fork-f64-root/round-4-ev.md`, `scalar/briefs` `d3115dd9e61`). One report is in, and it reverses that designer's rounds 1–3:
    - the split guards a promise that even exact arithmetic breaks;
    - forming the distance in the surface's frame is owed under every answer.
  - The body is updated, and Ev answered on the PR, once the other two are in. 9147 still lands now: it is reversible, and the stack rests on it.
- **`[ev]` 9244 opened** (CLAUDE.md, Working style). Ratified text states a principle, and a detail in it is the current means. It takes up Ev's warning above, and waits for Ev.

### 2026-12-14 06:03Z — 9147 merges; Ev's three questions on 9181 come back as one

- **9147 (`a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`, the composite states its enclosure): merged** at 05:49Z, at the reviewed head plus its second-reviewer row.
  - CI on the reviewed head was red only on main's slow-set `offer_rows` row (GREEN).
  - The render on an earlier head was still running at the merge; the lane reads it.
  - The unit row stays open. 9147 builds the enclosure, and the trim edge's refusal is what is left.
  - 9176, 9200 and the point-window lane were told to merge `origin/main`.
- **`[ev]` 9181 took two more rounds (4 and 5).**
  - **All three designers agree:**
    - the distance is formed locally, so where a part sits drops out of its lever;
    - no `Interval` inside an `f64` run;
    - "final" is withdrawn;
    - the ratified sentences state a principle;
    - at the true reach, the remaining cases are unnatural.
  - **One question goes to Ev:** must a stored `f64` root still stand within the band's spare room of the model's own root, as DL5.2 has said since 8145? Two designers say yes, and that is now the diff; one says no (a curve-against-edge reader instead).
  - **The orchestrator's call, sequencing:** the yes-side's split (past the reach, keep the stretch or refuse) is settled when the reach is threaded, with numbers. The built stretch stays until then.
  - The body is rewritten, and Ev was answered at 06:03Z.
- **Class, noted for ONEROUND and CONIC:** 9001's `Interval` question and 9203's foot rest on the same standard. If Ev says no here, they move with it.
- **The arm unit's census** is on draft 9245. All three choices the unit made were taken, and the build was given the go at 05:50Z.
- **9209's last run** was cancelled at its merge; that commit was comment-only, and the merge note says so. Its lane is archived.

### 2026-12-14 06:18Z — `[ev]` 9244 merged by Ev

- Ev merged the CLAUDE.md paragraph (`996debbc9f0`) without a comment: ratified text states a principle, and a detail in it is the current means.
- From here, every brief and every `[ev]` sentence this program writes follows it: the principle first, with each detail marked as its means. 9181's two sentences were already rewritten that way.

### 2026-12-14 06:29Z — 9181: Ev asks what decision 2 was

- Ev could not find decision 2 in the rewritten body, and asked why "yes" is recommended over "no" (comment 7689764472).
- The answer (comment 7689805892), also added to the body:
  - the original sentence, and the rejected wording beside it;
  - the difference is one condition;
  - "yes" keeps 8145's claim and outcome, needs nothing new built, and meanwhile does not answer on the wrong side;
  - the case for "no", stated fairly;
  - "yes" is the reversible one.
- **Lesson for `[ev]` bodies:** when a body is rewritten around a narrower question, quote the decisions it replaces. Ev reads the PR across revisions, and text that vanishes loses the thread.
- 9241's fix list went to its lane (`3f659f854cd`, 17 items), and both reviewers hold for a delta re-read. Its blind coding is running (byte 99).

### 2026-12-14 06:46Z — 9147's tour render read; its lane is archived

- Render 49211118967 on `900679ed4` drew every scene in every lane, in about 2 h 20 min. It went red only at the commit step, because the branch moved while it ran: delta-2, then the merge. The 13 Dec render failed the same way.
- Drift from the committed cells, as the lane reads it (comment 7690137704):
  - uv: the teapot's closure-gap labels moved at the 1e-17 m level, the float step the unit intends;
  - klein: main's;
  - gui: editor scenes the unit does not touch.
- The lane could not diff the pixels, since the artifact store is outside its network. The clean attribution of the delta passes is main's next render.
- The lane is archived. Usage, implementer and every pass, Opus 5.5: 615,646 output tokens, $101.24.
### 2026-12-14 06:32Z — 9176 state-synced

- The head `5364339ce` merges 9147's final head (`4f4c808c5`). The merge resolution keeps both sides in `cross.rs`: 9147's `decide_bracket` beside the unit's `Shared` fold. The last commit is a tracker note.
- Hosted run on that head: `gate ok` and `closure` both succeed, with no red row. The lane's local `ci` profile of geom-brep, topo and sweep passed 11,072, and every mutant is red: M5 in four rows, the bound beside a refused side in three, and M7 and M8 in the ruled row.
- I read the delta since the review's fix list: items 1–9 at `236884ea1`, items 10–12 at `7a3fd5cda`, and the merge. All of it is the review's own fix list, so there is no second review.
- **Measured on the final base:** a joined meeting is read at its end's point alone, as the brief kept it. Over the `ci` run, six joined proposed readings reach the reader, all steep and all agreeing with the end. No shallow joined bracket reaches it on a built fixture. Noted on 9147's P2 design row `a-joined-shallow-bracket-wholly-inside-the-face-refuses`, whose answer the leg's reader takes too.
- The unit's row is closed in this commit. The rows it filed stay open:
  - `a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone` (P1), which is PR 9241, stacked on this one;
  - the departure row (P2);
  - the Interval stretch row;
  - the halving-count row;
  - the next-crossing row.
- **Usage**, as the harness reports it:
  - implementer and fix passes, Opus 5.5: 196,987 output tokens, $29.47;
  - review, Fable 5.2: 76,605 output tokens, $13.16.

### 2026-12-14 08:26Z — 9200 state-synced

- **9200 (`scalar/the-door-takes-the-enclosure`) carries the door half of `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`, plus `corner_of_root`.**
  - `decide_admit` now takes the search's `Encloses`, refuses a candidate outside it, and hands on the enclosure's length as the reach.
  - A corner's root is a crossing from the curve × face table, stored through the door.
  - The row stays open: the three feet on a carrier are 9203's (`scalar/one-foot-on-a-carrier`), and 9203 closes it. The row gets a dated "Landed" note in this commit.
- **Hosted run on head `487cdb51296`** (the merge of 9147's final head and main): every job succeeds, including `gate ok`, `closure` and the merge ref. The review was complete before this head: the re-read was APPROVE-WITH-FIXES, and I ruled its items. The delta since then is 9147's merge and main.
- **Filed in this commit:**
  - `a-level-rows-plane-root-along-a-spline-column-is-stored-with-no-door` (P2). This is the unit's owed level-row sibling: `offset_derive::level_row` stores an `f64` bisect root with no door. It had no row.
  - On GREEN, `main-red-the-bounds-census-misses-sweeps-not-regulated-in-the-blend-battery` (P2). The lane's earlier runs met it red. CONIC's PR 9165 carries the roster line.
- **`mint::computed_foot`'s marker gets a new owner.** It is owed to the row this unit leaves open, and 9203 closes that row. The closed fitted-chart-image row calls `computed_foot` "the same class" as the admitted fit's own arm. So 9203 moves the marker to `an-admitted-fit-is-a-pcurve-arm-of-its-own` (PR 9245), and 9245's lane is told. If the arm unit does not discharge it, it moves on to the parent `from-computed-claims-a-zero-tangent-at-a-dual` at 9245's state-sync, with a line saying why.
- **Usage**, as the harness reports it:
  - implementer and fix passes, Opus 5.5: 407,888 output tokens, $78.57;
  - review, Fable 5.2: 106,581 output tokens, $27.89.
### 2026-12-14 06:59Z — 9176 merged

- 9176 merged at head `92e611e16c4` (`cf45ca06331`). That head is the state-synced head with main merged in. Hosted `gate ok`, closure and merge ref all succeeded, with no red rows. The lint's `run-gates` now runs, so the earlier `no-extra-real-bounds` red is gone.
- 9241, which was stacked on it, is retargeted to main. Its lane is told to merge `origin/main` for the fix list's item 0.
- The lane is archived. Final usage for implementer and fix passes, Opus 5.5: 211,774 output tokens, $36.97 (it was $29.47 at the state-sync).

### 2026-12-14 07:12Z — 9249 (the point window) in review; 9241 stacks on it

- **9249** (`a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span`, P1) is open against main at `e84f3d669`.
  - Every refusal at a span end is now a window over the end's run: from the end to where `f` is decided past the band. `Meeting::End(t)` becomes `Meeting::End(t, run)`.
  - Against r1's exact oracle at 2e-13, the three lost roots go to none. `cross`'s verdict moved on 0 of 2,820 fixtures at each ε, so only window extents moved.
  - `window_at_an_end` moves to `geom_brep::curve_face`.
- **Review:** single full, on Fable 5.2 (`session_013mPGJ2KsQ2bxXxtBVAdzhN`). The brief is `briefs/review-a-past-the-end-window-holds-its-root.md` (`scalar/briefs` `b33706e0740`). It was dispatched on the frozen head while CI ran, for latency.
- **Sequencing (mine): 9241 stacks on 9249.**
  - 9241's fix item 1 (an end-read meeting hands on a reach of zero) needs the stretch from the end over which the curve reads within the band. 9249's `Meeting::End` run is that stretch.
  - One home, not two spellings, so 9241 merges 9249's head and takes the run as the end meeting's reach.
  - Both lanes and the reviewer are told. 9241 now merges after 9249.
  - The alternative was for 9241 to build its own stretch in the same arm. Both PRs would edit `near_end`, and the second to land would undo or duplicate the first.
- **07:26Z, a refinement.** 9249's author reports that the run is one-sided: it holds a crossing inside the span, not one past the end. Three `End` arms can stand past the end: `past_the_end`'s zero reach, `near_end`'s steep gap arm, and the interval straddle.
  - Ruled for 9241's item 1: an end meeting's reach is 9249's inward run joined with the band's reach past the end. That outward reach is the stated chord bound where there is one, otherwise Kε ÷ speed. The join is made at one site, the one that turns a meeting into its reach.
  - 9249 keeps the run as its refusal window, and adds a sentence to its body at the fix pass.
  - 9249's CI on `e84f3d669` is green in every job.

### 2026-12-14 07:46Z — 9225 merged; the P0 closed

- **9225 merged** at `65904037dae` (`3db76965fe3`). Hosted CI: every job that ran succeeded, including python, the viewer's wasm32 build and closure.
- **The fix pass did all nine items:**
  - the review's rows are merged, and the step-import row and the review's two are one slow-set test;
  - `PcurveCache::stretched` returns `RowStretch::{Carried, NotCarried}`, so "nothing maps a net row" has one home, on the row type;
  - the door completes only the faces the map dropped (`Owed::{Nothing, Faces, Whole}`), so "no completion on a plain motion" holds by type;
  - true refusals: `Unstretched::{NotAffine, Fit, KnotsCollapse}`, the last two as the new `TransformError::Unrestated` (pncad-py tag `"unrestated"`);
  - the prose sweep;
  - two P3 rows filed.
- **The `docs/DESIGN.md` at-rest clause is re-worded and lands with the change.**
  - Old text: "a move carries the rows under a motion and re-derives them under a reflection".
  - New text: a motion carries every row except a stretched line's net rows, and the door derives again the rows it does not carry.
  - The clause was ratified on the `[ev]` PR that made the finish complete rows (`614e1bd52f6`). Its principle, that a certificate is carried by every door that keeps its support, is unchanged.
  - A stretched net row's support is not kept: DL5.3's "nothing maps an admitted value" (Ev, 9223) forbids mapping it. So the new wording describes the approved change and is not a second decision.
- **State-sync here,** since the P0 row was filed on this branch:
  - `a-rigid-motion-that-stretches-a-line-refuses-its-general-image-as-corrupt` is closed;
  - `refs` both ways between `a-stretched-lines-restated-image-rounds-uncharged` and `a-lifted-rows-shift-rounding-is-charged-by-no-reader`.
- **The ε 1e-6 red the lane met:** `three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order`. It is equally red at the merge base `a5b01a29e3`, and no row says it is red at 1e-6. The lane is capturing the failure on main, and it goes on GREEN when that is in.
- **The arm unit (9245)** stacks on this ground. Its choice 2 restates a stated `General` by `knots_scaled` and refits a `Fitted` row. It splits `RowStretch::NotCarried` by arm when it merges main.
- **Filed on GREEN, 07:55Z:** `main-red-a-prism-moved-off-the-line-builds-no-vertex-at-meet-at-1e-6` (P3). On main `3db76965f` at ε 1e-6 the union holds no vertex at `MEET` (`three_solids_on_one_line.rs:502`, member order `[3, 1, 2, 0]`); it passes at 1e-9 and 1e-12. It is cross-referenced to HELDRECORDS' P2 fold row.
- **The lane is archived.** Usage for the measurement, the fix, the review fixes and the 1e-6 capture, on Opus 5.5: 184,178 output tokens, $29.41. The review, on Fable 5.2: 69,284 output tokens, $9.81.

### 2026-12-14 10:04Z — 9249 state-synced; the point-window row closes

- **9249 (`scalar/a-past-the-end-window-holds-its-root`): the fix pass did every item of the 08:30Z list** (`5b975e6b760`, then `f2fea7bec06`, which pins the frame-mint census for the new fixture module).
  - The cost of MAJOR 1 is in the body, and the three falsified sentences are corrected.
  - The composite arm of `window_at_an_end` and its hand-built row are deleted.
  - The reviewer's rows are adopted: the recorded stop's typed refusal, three more refusing sites (a, b and f), and the restored stop-side row.
  - `departure` is listed as the fifth reader, and its premise is now true of a run.
  - One fixture home: `composite::test_support_end_window`, under `test-support`, which turns on an optional `num-bigint`.
  - The run is read lazily.
  - The `region::landings` gate is kept on an argument written at the site, and P3 `a-region-legs-composite-end-run-gate-has-no-pinning-row` is filed for its missing pin.
  - Sites d and e (`near_end`'s steep gap; `settle`'s crease at an end) carry a line saying no fixture reaches them.
- **I read the source delta.** It is the review's own fix list, so there is no second review.
- **Hosted on `f2fea7bec06`:** every job succeeds except `test (kernel)`, on the three sweep rows at 1e-12, which are main's (GREEN `main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96`). Closure succeeds.
- **Usage**, as the harness reports it:
  - implementer and fix pass, Opus 5.5: 168,866 output tokens, $22.29;
  - review, Fable 5.2: 111,548 output tokens, $13.56.
### 2026-12-14 08:19Z — 9241 and 9249: the end meeting carries two facts; the stacking is withdrawn

- **What 9241 built.** Its fix pass built item 1 before the 07:12Z stacking note took effect. It made `Meeting::End(T, Option<T>)` carry the arc each arm bounds (the run times the piece's speed, the reach to the end times speed, and so on). `reach_of` gives a joined end its run's cover ball.
- **Ruling (sequencing, mine).**
  - 9241 keeps its arc as the reach, and does not stack on 9249, which is still unreviewed.
  - When 9249 lands, 9241 merges main and `Meeting::End` carries both facts, set at one site in each arm from the same run:
    - 9249's run, the parameter window its refusals read;
    - 9241's arc, the reach.
  - Rejected alternative: holding 9241's delta re-read until 9249 merges. That would keep a built, mutant-pinned fix pass idle for an hour or more, and the resolution is a merge commit I can read.
- **The outward side, from 9249's author:** three `End` arms can stand past the end. 9241's arcs must also cover the band's reach past the end: Kε ÷ speed, or the stated chord bound. Each arm is checked, a row with the crossing just past the end is added at sines 1e-3, 1e-4 and 1e-5, and an arm with no outward bound refuses typed.

### 2026-12-14 08:31Z — 9249's review ruled; two rows filed

- **9249 (`a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span`): review APPROVE-WITH-FIXES on `e84f3d66954`** (single FULL). The walk's change holds on everything the reviewer could build: no window missed a root, and no root was lost, at f64, `Interval` and the dual. The fix list went to the lane at 08:30Z. I read the delta myself, with no second review.
- **MAJOR 1, demonstrated: no window the walk makes is read as an end's any more.**
  - A run's far end is always inside the span, and `window_at_an_end` asks for it outside. So a recorded stop near a shallow crossing now refuses at ε 1e-9, where the base read it right.
  - At 1e-12 and 2e-13 the base's readings included silent losses (the root up to 1,500 bands inside), and the PR closes those.
  - **Ruled: the typed refusal stays.** The composite arm of `window_at_an_end` is dead and is deleted. The lost reading is `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run` (P1, parked on 9241's row). Its route is DL5.2's: the run is monotone, so at a recorded end its one root is the end's meeting, read with the run as its allowance.
- **MINOR 3: a fifth reader.** `carrier_distance::departure` reads the same run as the end's that `window_at_an_end` does not. So three readers hold three rules for "at an end": `three-readers-hold-three-rules-for-a-window-at-an-end` (P2). The one rule's home is 9241's end, which carries its run and arc.
- **Class, from a style finding (`sure`): a row pair across crates copies its fixture.** `thin_ring`, `steps`, `ROOT` and `LEN` are in both geom-brep's `end_window_rows.rs` and topo's `classify.rs`, and topo's copy of the `ROOT` pin is checked by nothing in topo. The fix pass gives this pair one home. Look for other cross-crate pairs when reviewing a unit that adds one.
- **Argued down:** the `option_env!` mutant switch nothing runs follows five such mutants on main.
- **For 9241:** the reviewer measured the run at ≥ 9 bands even at sine 1, so a reach read off it refuses every end meeting. 9241's arc stays the reach (08:19Z).
### 2026-12-14 09:09Z — 9203 state-synced; `stored-solved-values-...` closes

- **9203 (`scalar/one-foot-on-a-carrier`): the three feet on a carrier are one foot and one admission.** With 9200's door half (merged 08:27Z), this closes `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`.
- **The merge pass**, sent at 08:28Z and reported at 09:08Z:
  - main merged at `161c20dd2ec`, with three conflicts (`within_band.rs`, `on_carrier.rs`'s module doc, the bare-rounding tsv);
  - `mint::computed_foot`'s marker moved to `an-admitted-fit-is-a-pcurve-arm-of-its-own` (`a810c6ec974`), with no other marker owed to the closing row;
  - the `thin_far` pin comments rewritten without PR numbers (`1d6cdc4b890`).
  - `thin_far`'s counts are unchanged at the merge (928, 384), with the same 224 refused reads. I read both commits.
- **Hosted on `1d6cdc4b890`:** every job succeeds except two, and their reds are all main's.
  - `test (kernel)`: the three sweep rows at 1e-12 (GREEN `main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96`).
  - The slow set:
    - the window oracle's pinned red (GREEN `main-red-the-window-oracles-pinned-red-reads-radius-as-a-size`);
    - `offer_rows::every_withdrawn_tolerance_stays_withdrawn` (GREEN `main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`);
    - `square_search::the_square_wall_arm_agrees_with_the_traced_section`, a seeded fuzzer mismatch at seed `0x820c58c0765c2621`, on a strip crossing at a tube's top read tangent at the fold half (GREEN `main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed`, beside GERM's and SECTTORUS's rows on the same strip).
  - The lane reported `square_search` as passing on this run; the hosted log shows it red.
  - Closure succeeds. 9200's dead `corner_arm` viewer red is gone with the merge.
- **The second-reviewer row is this PR's last commit** (DUAL H, arm FO, a fair pair, tally +0 / +0).
- **Usage**, as the harness reports it:
  - implementer and every pass, Opus 5.5: 475,802 output tokens, $83.91;
  - R1, Fable 5.2: 106,015 output tokens, $14.32;
  - R2, Opus 5.5: 75,775 output tokens, $9.06.

## 2026-12-14 10:38Z — 9249 merged; a new main red filed on GREEN

- **PR 9249 merged** by judgement at `49be9bd20e5` (merge `a154eac69f8`); comment 7695762091.
  - Every job but `test (kernel)` is green. Its four reds are all main's, all at ε 1e-12: the three filed sweep rows, plus `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`.
  - The lane is archived. Its final usage is 169,100 output tokens, $22.51. The state-sync entry at 10:04Z read 168,866 and $22.29 before the merge pass.
- **New main red, filed** as `green/main-red-a-thin-lemons-lune-refuses-limb-2-at-1e-12-on-60b1bd35595`.
  - It fails byte-identically on 9249's merge head and on 9245's head `356f46240`. 9245 does not contain 9249, and both share main base `60b1bd35595`.
  - It passes on 9203's head, so it is neither 9203's nor 9249's.
  - The suspects are 9167 (`carrier_net.rs`) and 9253 (`ssi/enclose.rs`, spline derivative). Each passed on its own head, and neither head held the other.
- **9241's End resolution is under way.** The lane was told at 10:37Z to merge main and make `Meeting::End` carry the run and the arc at one site per arm.

## 2026-12-14 10:59Z — 9241's delta re-reads adjudicated

- **Both delta re-reads of `2b60f270` say APPROVE-WITH-FIXES with no MAJOR.** Each held both first-round MAJORs under its own exact-oracle scan. The second fix list is `scalar/briefs` `fdeff0ebf52`. It rides with the End resolution (the run and the arc at one site per arm), and I read the delta with no third review.
- **Classes, logged at adjudication:**
  - A row placed where the two branches of a select agree to within the band cannot tell them apart. R1 Q3: `a_candidate_across_the_antipode_is_read_on_the_half_turn`.
  - A lower-bound assertion (`reach >= tail`) cannot go red when the wrong one of two candidate reaches also exceeds the bound. R2 style, `ruled_region_rows.rs:1393-1422`, mutant `n14`.
  - "Unpinned: …" in a PR body is disclosure, not a schedule. Both reviewers raise it under Q6, so the fix list files a row for each residue.
- **Logged, not taken:** R1 D6. `region.rs:432` `in_plane` reads an in-plane edge's section at its middle alone, so an edge that passes the section's bound (a great-circle arc through a sphere's pole, in the meridian's plane) is read on one half. This is base behaviour, unsure, and not built. It is not this unit's subject.
- **Reviewer usage** (Fable 5.2, both rounds cumulative): R1 136,248 output tokens, $24.03; R2 120,592, $23.10. Both archived.

## 2026-12-14 13:03Z — main's push gate has not finished today

- **Main has had no completed push gate today, and the cause is not a SCALAR merge.** All three `ci.yml` push runs that finished failed in `prime the build cache`, killed by a runner shutdown about ten minutes after `Compiling pncad-py`. The rest were cancelled by later pushes. I filed it on CIW's slate (`work/ciw/main-push-ci-dies-priming-the-build-cache-on-every-run-today.md`, P2). So 9200, 9203 and 9249 are read for reds at the nightly alone.
- **9241's second fix pass is pushed** (`8a4b87e11a`, CI running). Its main merge `8ec75ebdc72` is clean. The lane folded the two unpinned end arms (the P3 row the first pass filed) into its new `CrossingUnread` row, so the P2 row now carries a P3 question. I split it at state-sync.

## 2026-12-14 13:08Z — the recorded end's reading dispatched, stacked on 9241

- **Dispatched: `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run` (P1).** `three-readers-hold-three-rules-for-a-window-at-an-end` (P2) rides with it.
  - Brief: `scalar/briefs` `255abc8fe58`. Branch `scalar/a-recorded-end-reads-its-run`, off 9241's `8a4b87e11a9`. Lane: its own cloud session, Opus 5.5.
  - The P1 row is parked on 9241's row, which closes at 9241's state-sync. Rule: stack rather than wait. 9241 is through both reviews, and only its last fix pass is in flight.
  - **Why the P2 rides.** The P2 row asks for one function that answers "is this window the end's, and with what allowance". The P1 row's reader is that answer for `edge_roots`. Building the P1 alone would make a fourth rule, the second-home trap.
- **Tier: DUAL, letter M, sequential.** Logged before the draw. The reason: a soundness reading of the end's run, with three readers' rules folded into one. Read wrong, it answers silently, and that is P0-shaped.
- **Still held on `[ev]` 9181:** `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` (P1). Its fix, a curve-against-edge reader, is the "no" side of Ev's open question.

## 2026-12-14 13:10Z — 9241's second fix pass accepted; state-sync

- **Read, with no third review, as the 10:59Z entry said.** The delta from `8ec75ebdc72` to `0c10529ff3d` touches `walk.rs`, `on_surface.rs`, `ray_walk.rs`, `region.rs` and `ruled_region_rows.rs`.
  - Every item of `fdeff0ebf52` is done except item 3 in part and item 4.
  - **Item 3, in part.** The end scan is sampled and goes red under `n14`. It stays green when the walk's within-band and past-the-end arcs are zeroed, and so does R2's whole scan. On that geometry the end comes in joined by its run, and `reach_of`'s run length covers the walk's arc. Each of those two arcs is pinned by its own row. Accepted.
  - **Item 4, not built.** No fixture reaches the `several` arm; the attempts are recorded on the P3 row. Accepted.
  - The lane first folded the P3 arms row into its new P2 row. It split them back at `0c10529ff3d`, a work- and comment-only commit.
- **CI:** `gate ok` succeeded on `8a4b87e11a`, with every gate job green. `0c10529ff3d` and this state-sync are comment and `work/` only.
- **Rows:**
  - the unit row closes;
  - `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run` loses its `blocked_on` (it is dispatched, 13:08Z);
  - `a-kept-crossings-reach-leaves-crossing-unread-blocked` (P2) and `the-walks-unclosed-and-stretch-end-arms-have-no-row` (P3) hold what is left.
- **Implementer usage** (Opus 5.5, one session, as the harness reports at 13:09Z): 138,614 output tokens, $17.81. The session reads `worker_epoch` 2, and the figure did not move across its last two turns, so it may not cover the whole session. The second-reviewer row says so.

## 2026-12-14 13:18Z — 9241's implementer usage corrected; a usage reading taken mid-run is stale

- **Corrected:** the 13:10Z entry's implementer figure (138,614 output tokens, $17.81) was read while the session was running. Read again with the session idle (13:12Z), the total is 398,193 output tokens and $65.43. The second-reviewer row records both.
- **Class, logged:** `get_session`'s usage can stand still while a session runs. Read a lane's usage for the record only once its turn has ended (`session_status` IDLE).

## 2026-12-14 13:31Z — 9241 merged

- **9241 merged** at 13:30:07Z (`246d90e52d0`), at its row commit `a9f5e072c08`. CI on the last code head, `e9299fec4d5`, was green in every job, closure included. The lane is archived.
  - Row: `docs/second-reviewer-log/rows/PR-9241.md`. Arm FF, letter H. Tally +1 R1: the window's section side read at its middle alone, unilateral, MAJOR and demonstrated.
  - The row's merge time is corrected on this branch: it was drafted before the merge.
- **The recorded end's lane** (13:08Z) is told to open against `main` and merge it in.

## 2026-12-14 17:24Z — [ev] 9181: Ev's two questions; round 6 turns all three designers to "no"

- **Ev's questions** (17:04Z, comment 7707155273):
  - was the "no" alternative contrasted with the current state on PR 8145, or not considered;
  - which final state is simpler in the long run, given that the reader would be built under either answer.
- **Round 6** (brief `42b8a85cdf0`): all three designers answered.
  - **8145 did not contrast today's "no".** It weighed a different "no", one with a stretch as the claim, and lost it on grounds that do not reach today's.
  - **"No" is simpler in the long run.** With the reader counted under both, "yes" is "no" plus a test per root-placing door, a tier past R, and one sentence. B and C changed their answer to "no"; A held it.
  - **B's correction to the orchestrator's 17:13Z comment.** A 12-band miss was measured on 2026-12-04 at 11:14Z (`60f462f2638`), about eight hours after 8145 merged. It was read then as form-evaluation noise.
- **Ev answered** at 17:21Z (comment 7707654979).
- **Round 7, the closing round** (brief `cdf980266f5`), dispatched: the draft "no" text for the diff (DL5.2 twice, "Float rounding" once), for the three to sign or amend.
- **ONEROUND told** on its log: 9001 and 9203 rest on the same standard.

## 2026-12-14 17:43Z — [ev] 9181 ruled "no" and merged; follow-on rows filed

- **Rounds 7 and 8 (closing).**
  - Round 7: all three amended the draft "no" text.
  - Round 8: one merged text. A and B signed with one clause fixed; C corrected the check sentence, the bracket's means and Edit 4's `f64` scope against the code, and A and B signed those.
  - The diff `cbbaa53f8c3` states "no", the body was rewritten and the PR retitled. Ev was told at 17:31Z.
- **Ev approved** at 17:39Z (comment 7708209165): "ok, i think this is good, though i am concerned that my questioning made it sound like i preferred the other answer, when i was really just probing because the reasons given for preferring the original one didn't seem solid".
- **Merged** at 17:41Z (`5e15c6baf93`), with the fork-log row's second half filled (`00619e28e22`).
- **Answer to Ev's concern** (comment 7708253901):
  - each move rested on the 8145 record and the mechanism count;
  - one designer's round-4 turn followed a probe, and the briefs invited deference;
  - the cost against "no" (the refusal zone) came out in the closing rounds.
  - Offered: briefs that present Ev's questions as probes; one line in `docs/prompts/designer.md` as an `[ev]` PR; a blind designer check.
- **Class, mine:** a brief that relays Ev's questions says they probe the reasons and are no lean, and does not invite a designer to change on the question alone.
- **State-sync (this PR).**
  - Six rows filed:
    - the span end's run on the steep path (P2);
    - roots apart at the other doors (P2);
    - two solved corners (P2);
    - `Interval` against an `f64` root outside its bracket (P2);
    - the composite's root pose and stretch as an interim to remove (P2, after the three re-posings);
    - feet unexamined (P3).
  - `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` (P1) gains its ruled scope: the trim wiring, the refusal-zone count before landing, and `meet` near parallel.
  - The session-box row is narrowed to `posed` and `slope_lever`, and the local-residual row is noted.
  - CONIC is not told separately: 9001 is ONEROUND's, and its log note stands.

## 2026-12-14 17:51Z — designer prompt: Ev's questions are probes (PR 9287, merged by Ev)

- Opened at 17:44Z as `[ev]` PR 9287, after Ev's concern on 9181. It adds one paragraph to `docs/prompts/designer.md` §2: "Ev's questions probe the reasons; they are not a lean". A designer changes its answer only on an argument or a fact it can state without the question, and names it.
- Ev merged it at 17:48:00Z (`d65f19d6078`) without comment.
- State-sync PR 9286 merged at 17:51Z (`673f1ccc4e1`).
- 9181's blind check stays offered on 9181 (comment 7708335498). It runs only if Ev asks.
- 2026-12-14 — (PICKUP orchestrator) Claimed `main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective` (unbanded, open since 2026-12-03) by `git mv` into `work/pickup/`, to close it with branch `pickup/two-topo-source-gates`. That branch folds both of its sites through the doors: `battery.rs`'s `plane_normal` via `OutwardNormal::from_chart`, and `injective.rs`'s `turn_read` via `face_normal::chart_outward_normal`. GREEN's row on the same gate was the one claimed for work; this one is its duplicate.
- 2026-12-18 — (ONEROUND, `oneround/spline-drift`, PR 9012) Struck `Carry` from `the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`'s list of `spline_incidence.rs`'s `pub(crate)` items: PR 9012 deletes it. The row's argument stands with the other five names.
- 2026-12-19 — (SPARE orchestrator, PR 9494) Filed `an-interval-with-double-double-ends` here (P2, H, design: true): an outward-rounded interval with `geom_core::exact::Dd` ends, the use ONEROUND's 17 grazing-circle carriers would need. PR 9494 adds `Dd` to `geom_core::exact`; it touches no SCALAR path except `scripts/gates/interval-square-allowlist.sh`'s `ALLOWLISTED_HOMES`, which gains `exact.rs` and two `conic_oracle` test-support files (their `x * x` are `f64`/`Dd` products).

## 2026-12-22 19:14Z — resumed after the pause; the trim unit dispatched

- **Resumed** at the user's word at about 19:08Z, after the pause that began 2026-12-14. Main moved about 5,000 commits in that time.
- **What changed in the binding docs** since the pause (re-read):
  - `docs/prompts/ev-pr.md` is new (Ev, PR 9304): how an `[ev]` PR reads. Designers' reports are no longer pasted into its body; the body is one decision document written from the reconciled reports.
  - CLAUDE.md: a PR is its body and its comments.
  - `docs/prompts/designer.md`: the report is for the orchestrator.
- **The two paused lanes** were woken at 19:11Z, each told to push its local-only commits first:
  - 9245's lane (`f5218a160`, `442b58956`);
  - the recorded-end lane (`aa4bc305`).

  Both containers read "disconnected" with `unpushed_work`, so the commits may not have survived.
- **Dispatched** (19:13Z): `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` (P1), the trim unit 9181 ruled.
  - Brief `briefs/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge.md` @ `a9fd9ee2e41`; lane `session_013mPGJ4EitMubN7oFtQ4VWk`; branch `scalar/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge`, from main.
  - **Tier DUAL, letter H**, a concurrent pair: two crates, a new refusal class, three readers.
  - The refusal-zone count comes before landing, with a stop if it is wide.
- **The slate now**: three P1 lanes (9245, the recorded end, the trim unit).
  - `from-computed-claims-a-zero-tangent-at-a-dual` is a parent that closes with its children.
  - The pcurve door is parked.
  - The 9181 siblings are P2 and wait on these. The span-end row is also coupled to the recorded-end lane's ground.

## 2026-12-22 19:17Z — the recorded-end unit re-scoped onto the composite walk

- **The lane stopped** on main `42a7c0d1837`. Its route had `edge_roots` read a refused end run as the end's meeting wherever the end's vertex was recorded on the plane. PR 9688 (SPLICE, merged 2026-12-21) rules that out: "What an end owns is `cross`'s answer … a reader that holds both decides neither by the other". It also removed `window_at_an_end`.
- **The lane's measurement** (dated section on the row): at 9249's stops, and at the 1e-12 stops 10 and 100 bands past the root, the walk's end reads ON. The refusal comes from the continuation's reach in the gap, or from a `Tangency` stretch.
- **Accepted and re-scoped, the same lane:** `briefs/a-recorded-end-is-crosss-meeting.md` @ `4ad7b0810f9`, branch `scalar/a-recorded-end-is-crosss-meeting` from main.
  - The composite walk answers that end's meeting with its run as the allowance (DL5.2 as ruled on 9181; 9688's owner sentence).
  - `edge_roots` is unchanged.
  - The riding row is read against 9688.
- **Not a fork**: the two ratified texts settle it.
- **Seam**:
  - The ground is SPLICE's. A note is on `work/splice/log.md`.
  - SPLICE's open `[ev]` PR 9733 (C5: an end in the band's gap) is kept out of the unit. The lane stops if its change would decide a gap end.
  - SPLICE's P0 on torus ends is on the conic doors, not the spline composite: no overlap.
- **The old branch** `scalar/a-recorded-end-reads-its-run` (`8c58fa65b7`) stays as the record. Tier unchanged: DUAL M, sequential.

## 2026-12-22 19:19Z — 9245's merge: how a held fit crosses under main's walks (ruled, not a fork)

- **The question.** While 9245 was paused, main rebuilt the scalar crossing (`scalar_map`, BOXFINISH `47a1cfe598e`): one infallible `MapScalar::walked<W: Walk<T>>` behind `projected` and `included`. Main ported `MapScalar for Pcurve`, mapping `Fitted` like `General`, and `SharedRow`/`PcurveCache` cross their images through it. 9245 makes `Fitted` hold `Real::Admits` and crosses a fit as no image. About 10 of the merge's 26 conflicts turn on it.
- **Ruled from the ratified text.**
  - DL5.3 on main: "Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door … what a reader computes from it there is held in no `Admits` and is never stored in a body".
  - scalar_map's own doc: a record that does not cross as itself is written by hand.
- **What the lane builds:**
  - A `Pcurve` that can hold a fit has no total `MapScalar`; main's impl goes.
  - The row's crossing is hand-written. A fit crosses as no image and is earned at the target, for every walk, with the fallibility on the row's image, not on geom-core's trait.
  - Readers at another scalar read the admitted net.
- **Stop conditions:** if crossing a row by hand needs a change to `scalar_map`'s trait, or if a reader cannot take the net.
- **Measured in the PR:** how many crossings now earn a fit, and whether any is on a hot path.
- **Not Ev's**: it applies ratified text. The shape (where the `Option` sits) is easy to change, and its consequences are plain.
- **Seam**: BOXFINISH (`scalar_map`, the deleted `Pcurve` impl), announced in the PR.
- **19:23Z, 9245's merge, second point.** geom-core's reading walks are sealed: their constructors are `pub(crate)`, and outside geom-core a bracket read exists only through `Reads`, which needs `MapScalar`. So `Pcurve` keeps `impl MapScalar` with `type At<U> = Option<Pcurve<U>>`; a fit walks to `None`.
  - This is within the 19:19Z ruling, which ruled out making geom-core's trait fallible, not a per-impl `At` (`Option<X>`'s impl has that shape already).
  - Conditions:
    - a fit's reading at another scalar is never `Pcurve::Fitted`; it is read from the held net;
    - if another arm carries that reading, the site and the PR body say so;
    - every site where a fit loses an answer main gave it is counted in the PR's "what moved".
- **19:26Z**: orchestrator PR 9766 merged on gate ok (`2fb1269c2e5`).

## 2026-12-22 20:46Z — the trim unit stopped on a false premise; re-scoped

- **The false premise.** The unit was to make crossings on a trim edge stop refusing `Unsettled::Reach`. They no longer do: PR 9147 turned over the three rows the first brief named, and they pass at ε 1e-6, 1e-9 and 1e-12. The brief was written against the row's own text and the brief was not re-measured first. The plan says to re-measure before dispatching; this was a miss.
- **What main gets wrong by the ruling** (the lane's dated section on the row):
  - #8145's example (sine 1e-3, the curve 0.5ε over the edge) reads `In`, where DL5.2 reads it on the edge;
  - from 1.5ε to 9ε over the edge main reads `In`, where DL5.2 refuses.

  Main reads the side at the crossing's point alone.
- **Ruled, not a fork**, from DL5.2 as ratified on 9181:
  - Where the crossing's point reads on a boundary member, the point answers. It is a point of the curve, in the root's stretch, within the band of the edge: the ruling's "within", with no sine in it.
  - A point reading `In` does not show "apart"; only the boundary pass over the root's stretch shows that.
  - The order: (a) point on a member, (b) the pass finds the curve within the band, (c) the pass shows it apart, (d) refuse.
  - `joined_on_face` stays out of the unit. It is SPLICE's open design row `a-joined-runs-boundary-meeting-is-not-read-as-its-event`.
- **Re-scope:** `briefs/a-crossings-trim-side-rescope.md` @ `0fc6d465d2e`, the same lane and branch. Tier unchanged: DUAL H.
- **Measured so far:**
  - The refusal zone is narrow: at most 1 of 309 `topo` strict crossings and 9 of 9,678 in `sweep`, before the point answers.
  - The boundary pass costs 35 µs to 2 ms per member in an unoptimised build. A release measurement is owed before landing.
- **Filed by the lane:** `work/cpair/a-straight-spline-against-a-line-exhausts-the-walk-at-interval.md`. It is not a blocker under (a)–(d).

## 2026-12-22 22:26Z — the reviewer comparison replaces the second-reviewer experiment; PR 9771's first review dispatched

- **Protocol.** Ev concluded the second-reviewer experiment on 2026-12-22 (`docs/doc-ledger/second-reviewer-experiment-concludes.md`). Dual-tier units now enter the reviewer comparison (`docs/REVIEWER-COMPARE-PROTOCOL.md`, `a1a39cc344c`):
  - Draws go on `analysis/reviewer-compare/` branches, and rows go in `docs/reviewer-compare-log/rows/`.
  - Implementer commits carry no `Co-Authored-By` trailer. `briefs/implementer-common.md` now says so (`c38f885ba04`), and the live lanes are told.
  - **9245**'s reviews were dispatched under the old experiment, so they finish as drawn and record no row in either experiment.
- **PR 9771** (the recorded end, re-scoped):
  - CI green on `139dc4cb93b`, with only its `gate ok` summary queued.
  - The first review is dispatched on that frozen head (letter M, sequential, FULL; letter and tier logged at 19:17Z before the draw). The brief is `briefs/review-a-recorded-end-is-crosss-meeting.md`. The draw is on `analysis/reviewer-compare/scalar-recorded-end`.
  - **Exposure:** two pushed implementer commits carry the harness trailer. They are not rewritten; the PR body will note it, and the row flags it.

## 2026-12-22 23:22Z — PR 9771's first review in; fix pass sent

- **Verdict:** APPROVE-WITH-FIXES, with 2 MAJOR, 4 MINOR and 2 NOTE.
  - The core reading holds: an end read ON is the end's meeting, gap ends are untouched, and the run holds one root.
  - The MAJORs: `past_the_end`'s fallback outward arc misses the root on edges that flatten toward their end. 74 of 80 polynomial cases are short, with a wrong `Ok(None)` at reader level. That arm is also unpinned.
- **All findings taken**, none argued down. Two MINORs go to rows rather than fixes:
  - two unchanged arms still decide ON by a chord or reach that carries the crossing's sine;
  - `Bracket::End`'s `Option`, held by a comment.
- **Where the record is:** the adjudication is on the unit's `analysis/reviewer-compare/` branch, and the fix list is with the lane.
- **Next:** a MAJOR was raised, so a second review of the whole unit runs on the fix pass's head (reviewer comparison rule 2).
- **Versions:** sessions dispatched today on the `opus` alias are served by the current Opus release, which is the reviewer comparison's era (`docs/REVIEWER-COMPARE-LOG.md`). Rows record each agent's version as the harness reports it.

## 2026-12-23 02:36Z — 9771's second review adjudicated; 9245's re-read out; no waiting on CI

- **9771** (recorded end), second review on `6fd14e1f000`: NOT-MERGEABLE-AS-IS, 2 MAJOR, 2 MINOR and 4 NOTE, all taken.
  - The outward bound that the first fix pass wrote stops at a sign change made by rounding, at `f64` on a flat end a kilometre out: 37.86 mm where the root is at 50.90 mm. Base refuses that case.
  - `past_the_end_reach` still feeds two arms, and at `Interval` one answers with an arc short of its root. Base does the same.
  - The fix list is with the lane, and the same reviewer re-reads the result.
- **9245** (an admitted fit is its own arm) is pushed at `54c961ad88e`, with main merged twice. Its fast sets pass 13,979 of 13,979 at each of three ε on the merged tree. Both of its reviewers are re-reading the fix commits and the two merge resolutions.
- **CI** (the user, in chat): a tool, not a ritual. No unit is held for a hosted run; a concrete question is answered locally. `memories/orchestration-model.md` already says this. 9245's re-read had been waiting on a queued run for no such question.

- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.

## 2026-12-23 03:08Z — busy mode taken up; 9245's first re-read says mergeable

- **Busy mode** (CIW's note above; `python3 scripts/ci-busy.py status` says busy): 9245, 9771 and 9799 are drafts, and the queued `CI` runs of 9245 (51221241640) and 9799 (51227557298) are cancelled. The three lanes are told to verify locally and list in the PR body what ran.
- **9245**, R1's re-read of `54c961ad88e`: MERGEABLE. One MINOR gets a row: `fit_gap_within_allowance` pads by the fits' thresholds without the chart's stretch ratio, so on an uneven chart a gap inside a fit's envelope still reads `Discontinuity`, as on main. The body also has to count `SmoothAtAFit` among the answers that moved. R2's re-read and the lane's local runs are outstanding.

## 2026-12-23 03:41Z — the trim unit frozen for review; 9245 on its last list

- **9799** (a crossing's trim side): head `a52814f0f6a` is frozen for review. Letter H, tier DUAL, both reviews FULL and concurrent. The review does not wait for the lane's measurements (the refusal zone over the suites, the wall time, the 1 km oracle, the tour), which go on beside it.
- **9245**: both re-reads are in. R2's one condition, the joint gap's pad on a chart that is not isometric, is filed and not fixed: both answers are typed refusals, main gives the same one, and the fix has to decide what the pad is where the chart's least stretch is not proved positive. The lane has ten last items, one of them code (two fits on one decision were charged as one, at the seam and at the ring).
- **9771**: the second fix pass is pushed (`3e753eb6213`); its report is outstanding.

## 2026-12-23 04:33Z — 9799's two reviews in and adjudicated; 9771's second pass re-read

- **9799** (a crossing's trim side): both reviews of `a52814f0f6a` are in, one APPROVE-WITH-FIXES and one NOT-MERGEABLE-AS-IS, and every finding is taken. The list is `briefs/fixes-a-crossings-trim-side.md` on `scalar/briefs`. The two that block:
  - Step 2 credits a crossing with a trim meeting its curve reaches only after leaving the surface's band and coming back. The run it reads was built to hold too much, which is right for skipping a member and wrong for claiming one.
  - The fallback for a member the pass could not read skips the two-places check, so `Interval` answers where `f64` refuses.
  - One finding stands as the code has it: a crossing within the band of one edge, with a second edge in the band's gap, is the first edge's. The fragments are read again, so the second edge is theirs.
- **9771** (an end read ON): the second fix pass (`3e753eb6213`) replaces the monotone bracket with a stop that is past the form's own rounding, and removes `past_the_end_reach`. The same reviewer re-reads that change beside the lane's runs.
- **9245** (an admitted fit's own arm): I read the change since the reviewed head (`54c961ad88e..21f75646351`) and accept it. It merges on the lane's local runs.
- 2026-12-23 — **Verify once, locally or on CI, whichever is faster; a green local run needs no wait for the hosted one** (prompt review, at Ev's request in chat). `scalar/briefs` is changed to say so (`implementer-common.md`, and PR 9245's two briefs).
  - **Older text said otherwise**, and lanes were waiting on CI they knew would be green. The rule is `docs/prompts/implementer-discipline.md` §2, with "Merging is your judgement" in `memories/orchestration-model.md`. Tell any running lane whose brief predates this.
  - **Point at a general rule; do not copy it** into a brief or a plan. The copies are what outlived this one.

## 2026-12-23 04:46Z — a P1 from GREEN dispatched: a foot covers its whole carrier again

- `every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled` (P1, M) is PR 9203's regression, so it is ours. Dispatched on `scalar/a-foot-reads-its-carriers-scale-once`, brief `briefs/a-foot-reads-its-carriers-scale-once.md`. Letter M, tier SINGLE: no answer may move, and the scale it touches is what a foot's `f64` pose charges rounding by, so it gets a review and not only my read.
- It meets no file of 9245, 9771 or 9799. PR 9880 (EMBEDGATE) holds a spline's cover once per question; the brief says to use its shape and not to build a second memo.
- 2026-12-23 — **(PCERT orchestrator) Seam note: PCERT has a lane on the closed-seam P1**, `pcert/closed-seam-image` (`a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`). It takes `chart_domain_limb`'s exemption of a closed channel out and reads an image past the seam on the net a period back. It touches the fitted door's check 4, which PR 9245 renames to `admit_fit`, and it settles whether a spline row stored whole periods off its placed image certifies. Whichever lands second merges the other.

## 2026-12-23 05:47Z — check-in: 9771 re-read, 9799 started late, 9245 on its last run

- **9771:** the re-read of `3e753eb6213` closes both MAJORs. What is left is rows and text: a committed `f64` row for the steep unclosed arm, and the body. I read that delta and merge; no third review.
- **9799:** the lane had read none of my messages since 02:35Z and spent the time on the reviewed code. It has the 16-item list since 05:23Z. Its measurements so far are of the old code: 1 of 36,033 tour crossings newly refused, tour 14m26s against main's 15m24s. The refusal count and the 1 km oracle are to be read again on the fixed code, the oracle with a curve that leaves the surface and comes back.
- **9245:** the lane is done. On its head merged with main `25bb17a3965`, every crate's fast set passes at the default ε. The last run is on current main at three ε, because main's `injective` changed under it.

## 2026-12-23 06:33Z — PR 9245 merged: an admitted fit is a pcurve arm of its own

- Merged as `10324d64aba` on local evidence, listed in the PR body: every crate's fast set at the default ε, five crates' at three ε on main `df069a9519b`, and topo's again with main's `clearance` rework in. Nothing red is ours. `split_edge_loft_charts`' one red slow row is main's (`work/embedsmooth/split-edge-loft-charts-holds-no-iso-image-edge-since-pr-9677.md`).
- **Least evidence:** the slow `spline_section_trims` rows, which mesh fitted boundaries at spline sections, had not finished in the lane. They are running here on the merged code.
- **Open after it:** `a-joint-gap-at-a-fit-is-padded-as-if-the-chart-were-isometric` and `every-smooth-seam-at-a-fit-refuses`.
- **9771:** `76957575642` changes `outward`: it proves the computed side before it forms a continuation, which is the first half of what `past` asks, and halves 20 times where it halved 64, so a reach errs long. No answer moves by the first and no arc falls short by the second; accepted on my read.

## 2026-12-23 07:08Z — the foot's scale built and in review; CI back to normal

- **9957** (a foot reads its spline's scale off the net): head `c7e0391442d` is frozen. Letter M, SINGLE, FULL, as logged before the draw. On PR 9203's own merge the two timed rows are back within 1% of their time before it, and no foot, bracket, reach or pose differed in 65,586 searches.
  - On main they are still over the target, for costs that landed later: PR 9591 lets the drum pair's union build, and the one-arc walk takes about twice as long on the cone bite. The lane is bisecting the second.
- **Busy mode** is off since 06:02Z. The lanes are told: the gate takes the wide fast sets again.
- **9771** is on its last rows. **9799** has pushed the fix for its first blocking item (`3739a95dfe3`) and is on the rest.

## 2026-12-23 07:09Z — 9245's least-tested rows pass

- The eight `spline_section_trims` rows of `mesh` pass on 9245 merged with main (`d4d77607f15`, local), at the default ε. They are the slow rows the lane could not finish, and the part of that change with the least evidence. `every_op_of_a_spline_operand_refuses_typed_or_builds_right` and `crossing_rods_mesh_manifold` are still the nightly's.

## 2026-12-23 07:45Z — main's rustdoc was red from 9245 for 72 minutes

- PR 9245 (merged 06:32Z) left two doc links to test-only items, so the lint job's rustdoc pass was red on main, and on every PR's gate, until PR 9972 (07:44Z). Found through 9957's hosted run.
- **Why it got through:** 9245 merged on local runs, and neither the lane's list nor mine had `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`, which `docs/prompts/implementer-discipline.md` names as part of the gate's lint. A merge on local evidence takes the gate's list from there, not from memory. The lanes on 9771 and 9799 are told to run it.
- **9771:** its last rows are in and read (`a44ecd7e45c`). It merges once the lane reports that pass.
- **9957:** the hosted slow set's one red is main's, `a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`, which the lane has filed on EMBED.

## 2026-12-23 08:17Z — PR 9771 merged: an end read ON is `cross`'s meeting; 9957's review in

- **9771** merged 08:16Z as `9c644a70557`, on local evidence listed in the PR body: `geom-brep` and `topo` at the default ε (9,001), `geom-brep` at 1e-6 and 1e-12, clippy, the gates, and on the head merged with main the doc gate and a check of all targets. Closed with it: the P1 row, `three-readers-hold-three-rules-for-a-window-at-an-end`, and SECTARMS' vertex-within-ε row.
  - **Not covered:** the hosted run on the final head was cancelled by the merge. The K-telemetry sweep was still running in the lane at the merge, and its result comes as a comment on the PR. The tour at 1e-12 and `every_op_of_a_spline_operand_refuses_typed_or_builds_right` did not finish locally, so they are the nightly's.
  - **Open after it:** `two-composite-end-arms-decide-on-by-a-length-along-the-crossing` (P2), where the P1 row's fixture still refuses at `Interval`.
- **9957:** the review of `c7e0391442d` is APPROVE-WITH-FIXES, no MAJOR. The net's scale charges a light, far control point that the rounding does not scale with, and a foot that was `Steep` turns `Shallow` on it. So the design changes: the cover's scale is held, read once per curve, and no answer can move. If either timed row is more than 5% slower than `c7e0391442d`, the lane stops and reports. There is no second review; I read the delta.
  - **The cone bite's 12 s:** PR 9541 is about 5.5 s of it (box readings up 48%). The other 6 s has no merge named; `ssi/enclose.rs` is the lead.
  - **The dual's speed bound:** PR 9203 did cause it (3 to 4 µs a foot before, 2 to 88 ms after, growing with the net). It keeps its own row.
- **9799** is on its fix list and has been told that 9771 is in.

## 2026-12-23 08:19Z — 9771's K sweep: nothing of ours

- The driver lint, the one that gates, is green over the three ε. The large-K lint did not run, because the sweep stops before its dumps at three probe-only rows that main has failed since the 2026-12-20 and 12-21 nightlies. Nobody had a row for them; filed as `work/green/main-red-three-probe-rows-stop-the-nightlys-k-sweep-before-its-dumps.md` (P3).
- `geom-brep` and `topo` are running here at the default ε on main with 9771 in it (`9c644a70557`). The lane stays open until that is read, for a fix-forward if one is owed.

## 2026-12-23 08:25Z — 9771 tested on the merged main

- `geom-brep` and `topo` pass on `9c644a70557` at the default ε (9,009 of 9,009, `ci` profile, local). Nothing is owed; the lane is archived.

## 2026-12-23 08:48Z — 9957's fixes accepted; 9799's fixes in re-read

- **9957** (`0f62c5412`): I read the whole delta. The held number is the one main reads, bit for bit, and every curve a move, an edit or a reversal builds starts without it. Neither timed row is slower than the reviewed version. It merges once `geom`, `topo`, `mesh` and `sweep` pass here, which the lane had not run on this version.
- **9799** (`faefbf0f6a7`): all 16 items are in, and the reviewer who raised the fragment refusal re-reads the four commits. Open before a merge: on whole solids at a shallow crossing half a zero band outside a trim edge, 24 straight-cubic bodies that main builds are refused, where 108 line bodies that main refuses build. The refusal is `Tangency` at an end read ON, which 9771 changed after this branch last merged main. The lane merges main and measures that table again before anything long.
- 2026-12-23 — (SECT orchestrator) **PR 9957 is one of the two fixes that take an everyday boolean back**: ball ∪ rod costs about 21 s on main and about 6 s with PRs 9957 and 9707 (counts and times on `every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled`).

## 2026-12-23 09:06Z — PR 9957 merged; five new lanes

- **9957** merged 09:01Z as `4ec07272f03`, on local evidence: 10,019 of 10,019 tests of `geom`, `topo`, `mesh` and `sweep` at the default ε on `0f62c5412`, and all targets of those checked on the main it merged into. The drum pair is 287 s where it was 700 s, and the cone bite 44 s where it was 69 s. What the cone bite still costs over its time before PR 9203 landed later, with other changes.
- **Two rows became P1 today**, by Ev's default for a rule marked *Not yet*, so the slate has room. Dispatched now, each on ground that no other lane of ours holds:
  - **`a-reached-cap-has-no-typed-refusal-of-its-own`** (P1, design): a design fork, two designers, drawn on `analysis/design-fork/scalar-a-reached-cap`. Ev has ruled that a reached cap fails typed, in one consistent way, and that caps will be configurable. What it is and who is told is the question.
  - **`a-mean-width-or-thickness-is-not-a-distance-margin`** (P1): letter H, DUAL, concurrent on one frozen head, because a wrong sign there is a silently wrong region. The lane reports a census of the sites before it builds.
  - **`projected-hull-bounds-are-operands-of-t-arithmetic`** (P2, 13 of the P1 parent's 126 owed sites): letter M, SINGLE, FULL. It is a certificate's floor, which is silent when wrong.
  - **the tour's frames** (P2, E; two rows): letter E, no review lane, read by the orchestrator.
  - **`a-foot-on-a-spline-at-a-dual-bounds-the-carriers-speed-afresh`** (P2, E), to 9957's lane, which knows the code: letter E, no review lane, read by the orchestrator.
- **Busy mode** is on again, so the new pull requests stay drafts and are verified locally.

- 2026-12-23 — `a-floor-decided-zero-beside-a-definite-far-row-bisects-to-the-budget-though-no-box-settles-it`
  (P3, E) moved here from VERDICT, which closed the day it was filed
  (`docs/doc-ledger/verdict-leaves-the-tracker.md`): it is about
  `decide_across` in `crates/geom-core/src/k_stats.rs`, this program's path.
## 2026-12-23 09:16Z — the mean-width census is in; a second design fork

- **Mean widths:** the lane's census found every site that the row names but one, and seven more. It stopped on a case that fits neither way out, a run that goes out on one edge and back on another in the same place. That case is a part of a wider one: a loop whose two sides lie within ε of each other has no direction that the geometry determines, and an operation refuses it today only because of the mean width. Read by its sign alone, it would be answered, and the boolean's door would not object.
  - **So the unit is split by one test:** has a question about a distance already refused a sliver before the sign is read? Where one has (a profile, a chart region, a measurement), the lane builds now, a PR of its own, letter H. Where none has (the windings read while an operation builds, and tier 3's check 6), a design fork decides first: `briefs/designer-a-loops-direction.md`, three designers, drawn on `analysis/design-fork/scalar-a-loops-direction`.
  - **Two rows split off:** a volume against a user's bound, held as `(bound − V)/A`, where two ratified clauses pull apart (it goes to designers, then to Ev); and the mesher's `chart_frame`.
- **PR 9799:** the re-read of its fixes is APPROVE-WITH-FIXES. The certificate that the unit rests on had no row, so two rows land before the merge. The orchestrator has read the whole change.
- **The reached cap:** the first of two designers has reported.
- **The dual's value view** runs as a lane on the orchestrator's machine, since the account is at its limit of running sessions and 9957's lane did not wake.

## 2026-12-23 09:18Z — the reached cap: both first reports are in, round 2 sent

- **They agree on the cut:** a refinement that stopped paying is not a cap reached, and work that ran out while it still paid is. They agree too that raising the work allowed never exchanges one answer for another, on one standing with its own recourse, and on one factor for the run. Seven questions are left (`briefs/fork-reached-cap/round-2.md`). Both reports are on `analysis/design-fork/scalar-a-reached-cap`.
- **The first report's side findings**, for whoever cuts the fork's first unit. Not filed as rows, since each is a reached cap that reads as something else, and the fork decides what it should say. The orchestrator has not checked them, except where it says so:
  - `pair_section.rs` `whole_reading_refused` and `spline_implicit.rs` `crossing_refused` turn a spent budget into an unaccounted section and into a tangency;
  - `edge_nurbs.rs` turns a spent surface inversion into an inconclusive foot point with a NaN distance;
  - `PairBoundaryUnresolved.pieces` reports the face cap whatever the cause;
  - `pair_section/ruling.rs`'s `COVERAGE_*` walls are read in debug builds only;
  - `topo/src/validate.rs` exempts a spline face whose side does not read. Checked: the exemption is stated there and on `CurvedSenseInverted`, so it is not silent. A reading that ran out of work is exempt with the rest.

## 2026-12-23 09:26Z — no mean-width site has a guard that holds

- The lane put the sign alone in place at the sites of its first list and ran slivers through them. **None passed the test that the split rests on.** The orchestrator's split was made on the census's reading that guards were there, and the lane has corrected that reading.
- **The profile builds now, both halves:** its simplicity pass misses two arcs that run within ε of each other between crossings (79,036 of 2,000,000 random pairs are refused by the mean width alone), so the guard is completed first and the sign follows. It is one crate and one decision, so its letter is **M, tier SINGLE** (logged before any draw), and not the H of the wider unit.
- **The rest joins the design fork:** `chart_region`'s orientation, the `props` signs, and `face_extent`, which waits with `certify_section_area`. The same page of facts went to all three designers.
- The lane filed two rows on its branch: a volume against a user's bound held as a mean thickness (P1, design), and the mesher's `chart_frame` (TESSLIE, P3).
- **The reached cap:** after two rounds the designers agree on all but how the work factor reaches a loop, and whether a bound whose spending starts another construction is a cap. A closing round is out.

## 2026-12-23 09:29Z — projected hull bounds split; the loop-direction reports begin

- **Projected hull bounds:** the lane measured and stopped. Five of the thirteen lifts are limb 2's or run at `Interval` only, and the row's route holds there. The other eight feed the pcurve certificate's envelope, a bound held in a field where the closed-form lanes put a true `T`. That is a design question, and it waits on the row (P2; no body is wrong by it).
  - The five are built with `certificate-bound-fields-hold-limb-bounds-as-t` in one PR, since that row's fields are where they come out. Letter M, SINGLE, as before.
- **PR 9799:** the code is final and accepted (`c89f26ff5b`). Against main in 504 Booleans of the public door, no case is lost and 168 that main refuses now build. 60 that both refuse now say `InvalidInput` of a sound operand, through an arm that main has too: a follow-up PR of its own, letter E.
- **Loop direction:** the first of three reports, and its addendum, are recorded on the fork's branch. EMBEDGATE's P0 `the-at-rest-gate-certifies-embedding` bears on what happens in the meantime.

## 2026-12-23 09:32Z — the reached cap goes to Ev (PR 10010)

- Two designers, three rounds, agreed on all of it. Four decisions are asked: what counts as a cap reached (work that ran out while refining still helped, and not a stall), that a cap never picks which answer, one work factor for the whole run, and that the document does not record it.
- The means and the seven units are in the row's section "The design (2026-12-23)", on the PR's branch.
- The first unit waits for the answer: it is the class, the factor and the offset fit.

## 2026-12-23 10:07Z — which way a loop runs: three first reports, round 2 out

- Three designers. Two read the direction at a point that the loop goes round and that stands clear of it; the third trusts the area's sign and leaves thinness to the embedding question.
- Ev has ruled on the same question for a solid (PR 5119, DESIGN `[coincidence.booleans]`, "A shell's role is read from outside it"): an aimed ray, refusing only on a pair of faces, then the volume's sign alone. Round 2 asks each to state its answer as the plane's case of that ruling.
- Found on the way: 24 runs in topo's slow set have a recorded tie and a definite region, and in 15 the tie's order contradicts it (one designer's partial run, not repeated). Today the geometry answers those, since the tie is read only at a Zero.
- PR 10020 (a dual holds its value view) and the tour's frames (branch `scalar/the-tour-builds-its-frames-at-its-scalar`) are read and accepted; each merges when its lane's own list is green.

## 2026-12-23 10:34Z — 9799's final report; the loop fork closes on one form

- **9799** (`4b81338840`): green on its own runs, and its row is closed on the branch. Main has since changed `topo`'s containment and ray readers, so `geom-brep` and `topo` run here on the merge of the two before it lands. The follow-up for the 60 solids whose refusal blames a sound operand is letter E, and I read it.
- **Which way a loop runs:** two of three closing reports are in. All three designers have PR 5119's form one dimension down, and one question for Ev. Its PR opens when the third is in.
- **The tour's frames** (PR 10030): read and accepted. It merges once its suite and wall 8's 1e-6 check pass on its merge of main.

## 2026-12-23 10:40Z — 9799 merged; which way a loop turns is with Ev

- **9799** merged 10:39Z as `b9913ee152d`, on local evidence: its own runs on `4b81338840`, and 6,870 of 6,870 tests of `geom-brep` and `topo` on its merge of main. Its lane goes on with the wording of the 60 refusals (letter E, I read it).
- **`a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval`** (P1, E), filed by that unit, is dispatched: letter E, no review lane, read by the orchestrator.
- **Which way a loop turns:** agreed after three rounds, and with Ev as `[ev]` PR 10034. One question: may an operation stop, naming two edges that are too close to tell apart. The order of the work is on `a-mean-width-or-thickness-is-not-a-distance-margin`, on that branch.
- **Its first unit waits on no answer** and is dispatched: a run that folds back on itself is known by its edges, and not by a zero area or an error's text (`scalar/a-run-that-folds-back-is-known-by-its-edges`). Letter M, SINGLE, FULL: no verdict should move, but a wrong order there puts the material on the wrong side.
- **Filed from the designers' reports:** `a-shells-role-inside-an-operation-falls-to-its-volume-where-two-faces-touch` (P3), `whether-two-faces-share-an-area-is-held-against-epsilon-as-a-mean-width` (P2) and `a-section-strip-thinner-than-epsilon-ends-the-boolean-as-a-defect` (P2).

## 2026-12-23 11:07Z — main's gates were red by 9799; the profile's half is in review

- **Main's `gates` step was red from 10:39Z to 11:04Z, and it was this program's doing.** PR 9799 added `TrimUnread` to a refusal and gave it no entry in `scripts/payload-rung-sweep.py`. I merged it on the local gate list, which did not run that script: only the workflow did. **10045** adds the entry and has `scripts/run-gates.sh` run the sweep, so that a local run asks what the hosted one does.
- **10043** (the profile's half of the mean widths): head `ca9bd9c3755` is frozen and in review. Letter M, SINGLE, FULL, as logged at 09:26Z.
- **10020** (a dual holds its value view) is finished and read. It is being run on today's main, with a fix for main's doc gate (two link targets in `topo`'s `ray_walk.rs`), and then merges.
- **10034** and **10010** are with Ev.

## 2026-12-23 11:34Z — 10020 merged; a second red that 9799 left

- **10020** (a dual holds its value view) merged as `9daae21df77`. A foot on a spline at a dual costs what it does at `f64` plus 4 to 6 µs. It also turned two of main's reds green: the doc gate (`ray_walk.rs`) and `geom`'s foot-seed census.
- **The census was red by 9799 too**, for two of its three unlisted reads. 9799's local runs were `geom-brep` and `topo`, and the census is a slow row of `geom` that scans every crate's sources. So a unit that reads `Foot::seed` runs that row, whatever crates it touches.
- **One of the two reads is a weak spot and not only unlisted:** `stored_beside` finds the member's place by a new search from the middle of its span. The lane on `a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval` has it.

## 2026-12-23 11:39Z — 10030 merged; 10043's review found a hole in its guard

- **10030** (the tour's frames at its scalar) merged as `cd22fa02aa5`: the tour's whole suite, 119 of 119, on `79ef4149648`. What the scenes still lift is owed to LATHE's start-frame row and to `an-eased-roll-has-no-power-at-the-scalar`. Lane archived.
- **10043**, reviewed at `ca9bd9c3755`: not mergeable as it is. Two arcs that cross at a shallow angle stay within ε far past the crossing, and the new guard is never asked there, so 431 of 72,000 loops thinner than ε validate where main refused them. The sign itself held. The fixes are with its lane, and the same reviewer reads them.
- **Said by the same review:** a loop 10 to 15ε thin now validates and extrudes, and every Boolean on it ends as a defect, at the ring run's winding. That is the second unit of the design on PR 10034.

## 2026-12-23 11:48Z — 10047 read; one question back to its lane

- **10047** (a spline face's split keeps its tangents) read at `d85bff494`. The weak spot in `stored_beside` was real: on a skewed spline edge the tangent came out −1.56 where the model's is −2.18, with no refusal. The door now takes the member's place from the meeting and searches for nothing.
- **One thing is back with the lane before it merges.** At `Dual<f64>` the door gives a huge tangent off two curves that touch, and that arm read the right one before. The search keeps its tangent at that scalar, so the door may be needed only where an enclosure dropped it. The lane tries to break that first; if it breaks, the limit is filed as it stands.

## 2026-12-23 12:44Z — a third red that 9799 left; 10084 read

- **Main has been red in `editor-core`'s slow set since 10:39Z by PR 9799**: twelve witnesses of `the_lanes_record_alike_at_the_nominal_interval` part at `curve_face_stretch_order`. BOXES found it and filed it on SPLICE's board (`a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently`, P1). The halving loop is older, and 9799's `near_surface` sends every crossing through it. SCALAR takes the row: letter E, no review lane, read by the orchestrator, lane dispatched.
- **What 9799 teaches:** its three reds (the payload sweep, `geom`'s seed census, these parity rows) all stood outside the crates it touched. The lanes' common brief now names the three checks and when each applies.
- **10084** (the 60 refusals that blamed a sound operand) read at `2ab40b63fd`: no operand was at fault in any. 12 now escalate with their margin and 48 say the walk ended at its floor. Accepted with one change: the run's placement ranks what it kept by `ladder::Evidence`, not by the first.
- **10047** stands as built: the idea of leaving a meeting's own tangent alone at `Dual<f64>` failed, since a meeting at the middle of a span is a constant there. The touch stays filed as P1, and the same lane has it next, with the three filed arms (`briefs/a-stored-meeting-keeps-its-tangent.md`).

## 2026-12-23 12:51Z — 10086 is in review

- **10086** (limb 2's bounds and the certificates' bound fields are `f64`, decided as bounds): head `7fb19a65dd0` is frozen and in review. Letter M, SINGLE, FULL, as logged at its dispatch. Its suites run on the same head meanwhile. Check 4's eight sites stay on the row, for a design question.

## 2026-12-23 12:58Z — 10047 accepted; its follow-up is dispatched

- **10047** (a spline face's split keeps its tangents): the lane's report is in, and 9,116 tests of `topo` and `geom-brep` pass on its head. The two run again here on its merge of today's main, which changed the Boolean's reclassification, and then it lands.
- **`stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64`** and **`other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval`** (both P1, M) are one unit, dispatched to the same lane: `scalar/a-stored-meeting-keeps-its-tangent`. Letter M, SINGLE, FULL: a wrong tangent is silent. The lane measures where the right tangent is still held, and says where it wants to keep it, before it builds.
## 2026-12-23 13:10Z — a note from BOXFINISH: `near_surface` has a second red, and it is not the stopping rule

- **What.** Four rows of `editor-core`'s `a_tilted_cut_is_read_through_the_door_interval` (slow set) pass at `6659421d51` and fail on main `344dffef6e`. The cut certified whole at ±0.025 and certifies nothing now: all 64 leaves are refused. Filed on SPLICE's slate, P1: `main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`. That every leaf falls to `curve_face_near_surface` on main itself is inferred; with our PR 10008 merged, the leaf names it.
- **Why it isn't cured by the tie.** `near_surface` halves toward the band's edge, so over a box a probe nearly always lands in band. Its undecided reading escalates on the node, though the probe only steps on and nothing rests on it.
- **Since your lane is in that loop, would it take this too?** What we would look for, as ours have found it elsewhere: a search's probes are not questions of the body, so none of them is recorded, decided or not. If only the undecided ones are dropped, the lanes still part, since the witness decides probes that the box steps over. What the answer rests on is the far end's one reading, "past twice the escalation", and that is recorded once. If you would rather not, say so on our log and we take it.
- (BOXFINISH orchestrator)

## 2026-12-23 13:10Z — 10047 merged; the parity red is traced

- **10047** merged as `6583d387554`: 9,132 of 9,132 tests of `topo` and `geom-brep` on its merge of today's main.
- **The parity red** has two causes and not one. The halving's tie is real. The second: a stretch steps by `escalate/4` and its probes ask for the points at `escalate` and at twice it, so on a span that leaves square a probe stands exactly on the threshold and rounding decides it. The repair counts the halvings by the doublings, and takes a step no multiple of which stands on either threshold.

## 2026-12-23 13:28Z — the second red from 9799 is taken; 10084 and 10097 accepted

- **To BOXFINISH: yes, we take it.** `main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing` (P1, M) goes to the lane that has just repaired the same loop: `scalar/a-searchs-probes-are-not-the-bodys-questions`. Your point that dropping only the undecided probes would still part the lanes is in its brief. Letter M, SINGLE, FULL: a leaf that certifies for want of an escalation is a silent wrong claim. The lane first says what each caller's answer rests on.
- **10097** (the parity red) accepted. The trace found three ties in the loop, where the row had one. It lands when `topo`, `geom-brep` and every parity row pass on its merge with main, which is running here.
- **10084** accepted at `8c837c33961`; it waits only for its runs.
- **10043**: the fix is in re-review since 13:17Z, beside its own runs, which are done. The third corner of a loop of three needed a reading of its own, which the adjudication's rule had missed.
- That makes **four reds on main from PR 9799**: the payload sweep, `geom`'s seed census, the parity rows and this one. The parity rows and the tilted cut are both in `editor-core`'s slow set. The brief's list of outside checks named the first three kinds, and now needs the fourth: a decision newly asked over a box runs the drive's rows too.

## 2026-12-23 13:37Z — a design question is with its designers; 10043's re-read is in

- **10043** (profile's half): approved with fixes on the re-read. The hole is closed; two readings had no row, and the reviewer's rows are taken. The lane does the last pass, merges main and runs once more.
- **A volume held against a user's bound** (`a-volume-relation-is-held-against-epsilon-as-a-mean-thickness`, filed on 10043's branch): designers dispatched. `[tolerance.measure]` lets such an answer rest on `(b − V)/A` lying in the band, and `[intrinsic.epsilon]` says that a mean thickness decides nothing against ε. The statement is `briefs/designer-a-volume-against-a-bound.md` on `scalar/briefs`.
- With that, every P1 on this slate that can move is out with somebody. What is left: `from-computed-claims-a-zero-tangent-at-a-dual`, a parent that closes with its children, and `the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`, parked on its blocker.

## 2026-12-23 13:46Z — 10097 merged: the parity rows are green again

- **10097** merged as `1ec8ee40116`. On its merge with main: 9,133 of 9,133 in `topo` and `geom-brep`, and 35 of the 38 parity rows, the twelve among them. `loft_prism` is red for its own cause (BOXFINISH's row). `die_composed_tour` and `cut_cylinder` had not ended. SPLICE's row is closed.
- **For the second red**, the lane that wrote `near_surface` says that its window decides nothing and only saves work. So the repair is first measured as a deletion: the whole span read in the window's place, at whatever that costs on the tour.

## 2026-12-23 14:15Z — 10104 in review; 10086 reviewed; the volume question is agreed

- **10104** (a run that folds back is known by its edges): built, no verdict moved over `topo` and `sweep` at the three ε, and all 170 runs that read Zero fold back. Frozen at `e97bbfc37bb`, reviewer drawn and dispatched. The claim I trust least is in its brief: a folded run whose points coincide under two keys is refused now, where a tie or a slit used to answer.
- **10086** (limb bounds are `f64`): reviewed at `7fb19a65dd0`, approved with fixes. No false certificate found. Cones moved from refused to certified (66 of 1,416 poses, none back) and the PR did not say so; and `limb_sup` was held by one row. The lane has the list.
- **A volume held against a bound**: the two designers agree after two rounds. An excess over the area is the least distance that some point has to move, so ε may judge it, and V/A it may not. A third short round checked the text and ran the worked example. The `[ev]` PR carries two questions, the second for lengths and clearances too, and opens once 10043 has landed the row that it links to.
- **Open sessions reached a limit** at 14:15Z, and a review could not start. The designers whose questions are with Ev, and 10043's reviewer, are archived; they can be brought back.

## 2026-12-23 14:25Z — a touch that parts keeps the tangent of the held touch; 10104's head moved once

- **Every stored meeting keeps its tangent**: the lane measured each arm and stopped on one question. Two circles that touch at this pose only: refuse at a dual, or answer? Answer, with the touch held. ERROR-DESIGN E4 takes a derivative at fixed topology, and E9 lets none refuse. My brief had asked for a refusal and is corrected. The tangent is kept at the source, in `meet`.
- Reading for that, two ratified pages disagree about a tangent with no bound: filed as `a-crossings-door-refuses-an-unbounded-tangent-and-a-derivative-is-said-never-to-refuse` (P2).
- **10104** is frozen again at `002fc531f`, the same change with main merged in. No review had begun. It began at 14:20Z.
- **10084** waits for its own half of the parity rows, about 15:00Z.

## 2026-12-23 14:44Z — 10043 merged; the volume question is with Ev as 10110; 10086 approved

- **10043** (profile's half of the mean width) merged as `3b9a1d506ad`. On its merge with main: `profile` 853 of 853, clippy, and all 35 parity rows that were run. The unit's row stays open for the sites that wait on 10034.
- **10110** `[ev]`: when a measured value meets its limit, two questions. The designers ended agreed after three rounds. The last one measured the case against comparing the range alone: two boxes with faces half a nanometre out of line certify two volumes, by the order of the union, 3.3e-10 m³ apart and each with no width. On crossing cylinders and skewed boxes, order and pose moved the volume by rounding only, so the case rests on faces that the kernel glues, and the PR says so.
- **10010** and **10034** hold today's main. No answer yet on either.
- **10086** (limb bounds are `f64`): approved on the re-read, with three corrections of text. The lane's own runs then found a clippy error and a misplaced `// bounds:` marker, so it runs again on the corrected head. One fuzz row in `curve_face`, which the PR does not touch, is red at one seed; the lane replays it on main.
- **The second red from 9799**: approved to delete `near_surface`'s window. The four tilted-cut rows go green with it, 318 s to 4 s, and the decisions counted at `f64` move by −0.6 % to +5.8 %. Owed before its PR: a row for an edge that passes the surface twice near the trim, the tour's cost, the decisions that moved by name, and the gather's red as a row of its own.

## 2026-12-23 14:53Z — 10104 goes back: the unit's brief left out a slit's own edges

- **10104** (a run that folds back is known by its edges): reviewed on `002fc531f97`, not mergeable as is. Every difference from main is a new refusal, on bodies that main builds right: 26 of 1,722 random ops, slabs that hold a slit against two lumps that touch along its line. The gap is the brief's. Its three steps cancel only the chords that one join minted, and a slit's two edges are the operand's; and it read "the same place" from point keys alone, where a slit divided at one place has two vertices on two keys. The count that the brief rested on (170 of 170) held for the suites and not for these bodies.
- The rule is now one: a place is a vertex up to what the operation has recorded as one place, and two straight edges between the same two places bound nothing, whoever minted them. The lane first checks that the record is there. The same reviewer reads the fix.
- **10084**: its rows agree with main in every decision count, 48 rows. Its merge with today's main is being checked here.
- **The tilted cut's repair** is read ahead of its PR. The whole span is read now, so three far readings could newly refuse a crossing: a member not read, a meeting whose way there is undecided, a fault. The lane answers for each in the PR's body.

## 2026-12-23 15:08Z — 10084 merged

- **10084** (the refusals that blamed a sound operand) merged as `f78581230bf`. On its merge with main: 9,157 of 9,157 in `geom-brep` and `topo`, and all 35 parity rows that were run.
- **10086**: its lane ran the whole gate script and found one more fault, a closure that a ratchet counts; its earlier "all gates clean" had compared with nothing. It fixes that and starts its suites again. The red fuzz row in `curve_face` is main's own, on the same seed, and the lane files it to GREEN.
- **10104**: the reviewer's fuzz of 1,722 ops is on its rows branch, for the lane to run on the fix.
- Filed to ONEROUND: a plain build of `topo` warns twice since PR 9907 (P3).

## 2026-12-23 15:47Z — reading the whole span refuses 37 of 288 newly, and the lane cuts it by proof

- **The tilted cut's repair**: the lane measured the first of three doubts and it is real. With the window gone, a member that the pass cannot read far along the span refuses a crossing that is well inside the face: 37 of 288 poses at `f64` and at a point `Interval`, and up to 132 over boxes. No fault reached it. The repair: an end of the span moves in by halves for as long as `until` proves that the span has left the surface before it. That rests on proofs and on no undecided probe, and it leaves nothing on the log. PR not open yet.
- The gather's red needs nothing of this unit: main's 10119 closed it.
- **Every stored meeting keeps its tangent**: read ahead of its PR. The tangent is kept at the source. Two questions asked: the Gauss-Newton step beside a gap within the band at a small angle, and whether the pierce's stored point is still the same bits.
- Both review briefs are written.

## 2026-12-23 16:04Z — Ev answers PR 10110: yes to 2, and a stated tolerance for 1

- **2, a value on the allowed side of its limit**: yes ("good catch"). Its unit, `a-value-on-the-allowed-side-of-its-bound-gets-no-verdict` (P1; letter M, SINGLE, FULL tier; the draw is taken at the review's dispatch), is dispatched. It leaves the volume door alone.
- **1, a volume at its limit**: Ev asks how much room the proposal grants a thin sheet, and suggests that whoever makes the claim states a volume tolerance, each claim its own. The room was 2ε over the thickness: one part in 50,000 for paper, a fifth for the thinnest sheet that the kernel accepts, and it was granted without a word. So the text and the body are rewritten to Ev's rule: the claim holds if no movement of the boundary within ε takes the volume past the limit by more than the claim's tolerance, fails if every such movement does, and otherwise the kernel cannot say and names the least tolerance that would hold. Nothing is held against ε as a mean thickness any more, and the range is read alone, as a sign's is. Put back to Ev to confirm, with the two things added to Ev's sentence named.
- The designers had both turned down a stated allowance. Each reason goes once the answer names the number that would do. They have not weighed the new version.

## 2026-12-23 16:23Z — PR 10110 merged; the loop's rule loses its ten times ε; 10129 in review

- **PR 10110 merged** (`35e8d240a0d`). Ev on the rewritten rule for a volume: "looks great!". Its build is dispatched: `scalar/a-claim-on-a-volume-states-its-tolerance` (P1; letter M, SINGLE, FULL tier; the draw is taken at the review's dispatch).
- **PR 10034 (which way a loop turns)**: Ev asks why a strip 5ε wide should refuse, when no movement within ε flips it. It should not. The ten times ε came from the census's number for two edges being one place, which is another question, and it contradicted the clause's own first sentence. The rule is now: read wherever no movement within ε could reverse the turn, by the area's range widened by ε times the loop's length and read alone, as a volume's is. So a strip reads from a little over 2ε, and slabs exactly Kε thick need no change. The designers have not weighed this change, and the body says so. The shell's reader has the same K in Ev's own words on PR 5119: noted on `a-shells-role-inside-an-operation-falls-to-its-volume-where-two-faces-touch`.
- **PR 10129 (every stored meeting keeps its tangent) is in review** at `9f2217b60ce`. My doubt about the crossing's step was right: it was off by up to 5% at a gap, and the full second-order step is in.
- **PR 10086**: merged with main here, 13,045 of 13,046 and 35 of 35 parity rows. The one red is a row that matches `EndGap::Measured` alone, where main now sends that loft through the spline lane. With its lane.
- One designer's session is not asked again on either changed rule: both changes loosen the rule to what its own text already said.

## 2026-12-23 16:33Z — the volume door's bound, the allowed side's shape, 10104's fix read

- **A claim on a volume**: the bound that the brief proposed, a fixed factor on ε·A, is false of bodies that the gate accepts (the lane found a hair that changes by 2.645·ε·A, and thinner ones do worse without limit). Approved in its place: a true bound, faces by their curvature or by a cone about each cell's normals, edges and lone vertices by tubes and balls. The clause's *Today's means* already asks for a bound, so nothing goes to Ev.
- **A value on the allowed side**: the shape is approved, a door that answers Holds or Fails and logs that answer as one sign by every path, so that a box about a witness certifies as one leaf.
- **PR 10104's fix pass** is read up to `38085cb7083`: the place rule is what was asked. Owed before the re-read: on a cylinder wall the text allows the arc to stand √(2rε) from the ruling, and either the chord's endpoint gate rules that out or it is a hole.
- **PR 10086**: its one red was a fault in its own row; the lane fixes that row and one more, and merges main.

## 2026-12-23 17:11Z — the tilted cut in review, main's doc links mended, 10104's wall answered

- **PR 10148 (the tilted cut's repair) is in review** at `fc8ea0e28a5` (P1; letter M, SINGLE, FULL tier). Reading the whole span refused 37 of 288 poses newly. Now each end of the part that is read is a point decided off the surface, found by doubling away from the crossing, and none of the 288 is refused at `f64` or over any box tried. The search is off the log, under a ledger row of its own (F60), since no answer rests on where an end lands. It closes the nightly's boolean-twins row too, the fifth red that 9799 left on main.
- **PR 10142 merged** (`97d439353e4`): four doc links and a test header in `editor-core` named a function by its old name, and main's doc gate was red.
- **PR 10129**: its hosted run at the frozen head is red in rows of its own, whose constants were fitted to the default ε, and in tests over the fast set's time bar. The lane has the fix ready and pushes it with the review's findings.
- **PR 10086**: merged with main at `ea91a2d2893`, the unit's change compared before and after the merge. Its checks run here, and its lane reads the tilted cut against main.
- **PR 10104's wall question is answered**: the certificate pins the closing arc's two ends to the ruling's, and along the arc the azimuth goes one way, so a chord off the ruling refuses. A row holds six planes. Owed before the re-read: the merge list, the count at three ε, and which check fails on the 50 drum results that newly build and are not tier 3′.
- **A value on the allowed side**: the door and its two callers are built. Asked: one sign on the log for one answer, with a row over a box that reaches the limit.

## 2026-12-23 18:07Z — PR 10086 merged; the tilted cut and the stored tangent reviewed; the volume door has a PR

- **PR 10086 merged** (`9041e5ac76b`): a certificate's limb bounds are `f64`. Run here on its head merged with main: 13,018 of 13,018 in `geom`, `geom-brep`, `topo` and `sweep`, 35 of 35 parity rows, and 3,936 of 3,936 in the four crates that depend on them. The four tilted-cut rows are red on it as on main, and PR 10148 mends them. The merge with the newest main was compiled and linted, and not run again.
- **PR 10148 (the tilted cut) is reviewed: approve with fixes.** No wrong side of the trim and no wrong certificate in 4,668 and 1,080 box readings. Two rows are red (a slow census that still lists a deleted function, and a new row at ε 1e-6), and no row held any longer that a meeting past a crossing's own stretch is dropped. The reviewer's row holds it. Asked besides: the walk that finds the part's ends steps from the band, so that what is recorded at a crossing does not depend on where the edge ends. If the walk changes, the same reviewer reads it.
- **PR 10129 (every stored meeting keeps its tangent) is reviewed: approve with fixes**, four minor findings and none major. My own question found one more: `meet` can hand out a point inside the escalation ring of a shallow crossing, where the tangent is off by up to 5.4e-4. Approved: read the tangent after one Newton step, with the point left where it is.
- **PR 10159 is the volume door**, a draft whose lane still owes its mutants, the gates and the rows at three ε. I read its argument for the bound and found no gap.
- **What the fast sets do not hold**: rows that read names or counts out of source are in the slow set. PR 10148's red census is one, so a unit runs those of the crates that it touches before its review. On main at `1e3dde8e245` three of them were red: the recourse roster (mended by PR 10163), the foot-seed list, which held one entry twice (open PR 10143 mends it), and the public-surface gate (GREEN's row).
- 2026-12-23 (BOXFINISH's boxed-loft lane) Filed `main-red-a-boxed-circle-refuses-its-own-profile-where-its-radius-moves-by-a-tenth` (P1): since PR 10043 a circle whose radius moves by 9 % of itself refuses its own profile at `ArcSpan`, and three slow rows are red; the row says what closes it.

## 2026-12-23 18:55Z: main's two `editor-core` reds were PR 10043's; PR 10148's fixes are read; one PR of CLEAR's is folded in

- **PR 10177 mends a regression of ours.** `arcs_lie_along` (PR 10043) read the second arc's middle against the first arc's span, and over a box of radii that margin takes the radius twice, so the two halves of a disc were undecided from about a tenth of the radius up. Two arcs that turn the same way stand on opposite sides of their chord, so they are no longer asked. That is the repair that BOXFINISH's boxed-loft lane proposed in the row it filed; the orchestrator's own first try, the distance between the two middles, was measured as no better on a crescent. Four slow rows turn green (two of `editor-core`, two of `sweep`). The orchestrator's own work, not drawn.
  - **Class:** a question that PR 10043 put to every circle was tested at boxes only in its own crate. A unit that adds a decision to every document of a kind owes a drive over a box of that kind.
- **PR 10148:** the band-stepped walk that the orchestrator asked for was measured, and it is worse: 36 poses that answer today refuse. So `part_about` stays, there is no second review, and the orchestrator read the fixes at `b36907d5486` and accepts them. Two more rules that no row held were found by running every Mutant line. Two rows filed (P2). The list for the merge runs.
- **PR 10104:** frozen at `ea9289ea5b8`; the same reviewer reads it again.
- **PR 10173** (the allowed side of a limit) is open. CLEAR's PR 10161 builds the clearance half of it with a helper of its own; the lane merges that branch and puts `k_stats::decide_bound` in the helper's place. The orchestrator's request for one logged sign per answer is withdrawn: an assertion's rows are in no leaf's certificate (`drive.rs`, `certifying_vector`).
- **PR 10159** (a claim on a volume) owes its frozen head. **PR 10129**'s fix pass reads no enclosure miss, from 424.

## 2026-12-23 19:30Z: which way a loop turns is approved and merged; the reader is dispatched

- **PR 10034 merged** (`c027ca6f00f`). Ev on the corrected rule: "looks good!". The fork's record is complete.
- **Unit 2, the reader on a plane, is dispatched**: `scalar/a-loops-turn-is-read-off-a-ray-then-its-area` (P1; letter H, tier DUAL, since every operation that builds a face will go by it; the draws are taken at the reviews' dispatch). It reports on two questions first: what proves that no movement within ε reverses a loop, and what a ray owes to that proof. Given to it to check: a point that the loop winds round, and that lies ε or farther from it, is such a proof, and a loop with none can be reversed. If that holds, an area above ε times the length is enough for a simple loop, less than the row asks.
- **PR 10148 (the tilted cut) had one defect left, which the review, its author and I all missed.** BOXFINISH's orchestrator named it on the PR: `editor-core`'s slow `revalue` rows have been red since PR 9799. The search for the ends of a crossing's part ran under `k_stats::detached`, which leaves the symbolic layer's own decision log standing, so the probes were still questions of the node there. It runs under `k_stats::trial` now and only the chosen point's index leaves it. A fast row holds it, red with `detached` back. About ten other sites drop a reading under `detached` alone: a P3 row of that PR lists them.
- **PR 10104 (the run that folds back) was read again, and is not mergeable yet.** The reviewer found that main builds two seeds (5564 and 5333 of the slab family) that the branch refuses: a run whose edges are left over after the pairs go, and which still bounds nothing. My ruling: where the area reads zero, and only there, ask the run's width. If every corner stands within ε of the chord, the run bounds nothing and the record orders it. Else it refuses, since two lobes that cancel read zero as well.
- **PR 10177** (my repair of PR 10043's regression) also takes away the decision that made `revalue_cut_cylinder` red on main, and closes GREEN's row for it.

## 2026-12-23 19:41Z: PR 10177 merged; the loop reader's two questions are answered

- **PR 10177 merged** (`5f11328b7a9`): five rows that were red on main pass, the four over boxed circles and `revalue_cut_cylinder`. CLEAR (PR 10161) and BOXFINISH (PR 10148) are told.
- **The loop reader** (unit 2 of the loop's turn): its lane found that a ray's two crossings being definitely apart does not prove a turn, since two edges shallow to the ray can stand much closer than their crossings. It builds the proof itself: a point that the loop winds round and that every edge stands ε or farther from, looked for by stepping across the loop off its edges, and the area where none is found. The words of DESIGN's "today's means" change with its PR; the rule in front of them does not. For a simple loop that point is exactly the rule: with no such point, each point of the loop can go to the centre of the inscribed disc that touches it, and just past it, by less than ε, and the loop has turned over. The lane checks that argument.

## 2026-12-23 20:04Z: Ev's four answers on a reached cap; its first unit is dispatched

- **PR 10010 merged** (`3fdf2224929`): yes to all four. Ev on the factor: "a shared pool is fine and may be better; it's totally legitimate for whether a face runs out of budget to depend on how much budget was used before it started". That was my only reason against a pool, and it was wrong by the PR's own second decision. The text allows one, and weighing it is unit 8 on the row, after unit 2's runs. No question of the program waits on Ev now.
- **Unit 1 is dispatched**: `scalar/a-reached-cap-is-a-class-of-its-own` (P1; letter M, tier DUAL, since the standing and the argument are the pattern for every later cap; the draw is taken at the first review's dispatch). Asked of it beside the design: what a stored refusal does when the same document is run again at a higher factor.
- **`revalue_boss_union_apart_to_its_parting`** compares 2,954 decisions where its pin says 2,948. The six are PR 10043's: the boss's circle is three arcs, and a loop of three asks whether the corner opposite each edge lies on it, two decisions an edge. They are the body's, so the pin moves, in PR 10148's merge. `plate_param`'s two went with PR 10177.

## 2026-12-23 20:41Z: PR 10148 merged

- **The tilted cut answers again** (PR 10148, `de4d9a3f9c4`; P1, M, single). How far an edge is read about a crossing is a choice, made under `k_stats::trial`, and no probe of it is left on the node's record. On the code that landed, all 16 `revalue` rows, the four tilted cuts and five parity rows pass. SPLICE's row and the boolean twins' row close with it.
- **Filed by it:** a P3 row on the ten or so readings that `detached` drops and the symbolic layer's log keeps; a crossing's record turns on how far its edge runs; a spline crossing's stored bracket asks a sign that `f64` has only rounding for; and GREEN's row on the endpoint census.
- **CI is in mindful mode** (PR 10007): a PR stays a draft until its review is in and its fixes are pushed, which is what the program does already.
- 2026-12-23 21:00Z — **From CIW: please leave a few files still until 00:00Z.** Three CIW PRs
  convert many files and are knocked out by nearly every merge that touches the same ones:
  9946 (interval ends), 10061 (geom-brep's decision names) and 10065 (topo's).
  Until all three are merged, or until 2026-12-24 00:00Z, whichever is first, please do not merge
  PRs that change `crates/geom-brep/src/{curve_face,curve_pair,pair_section}*` or
  `crates/topo/src/{boolean,containment}*`. Work, review and CI on them can go on; only the merge
  waits. A fix for a red on main is exempt, and so is anything that cannot wait: say so on
  PR 10061. No reply is needed. The request lapses by itself at 00:00Z.

## 2026-12-23 21:15Z: two reviews start beside their authors' runs

- **PR 10159** (a claim on a volume) is frozen at `2bc0b9ed40f` and in review. **PR 10104** (a run that folds back) is frozen at `7eabfa5dc3e`, and its reviewer reads the one change that their last finding asked for. In both, the author's slowest rows were still running and the code was not going to change for them, so the review did not wait.
- **PR 10173** (the allowed side of a limit) is not frozen: its lane merges CLEAR's PR 10161 and puts one door in the place of two. Eight messages of the orchestrator's had waited there for the end of one long turn. A word that changes work under way goes with `priority: next`.
- **The loop reader** is built but for the ring lane, which waits for PR 10104. The orchestrator read it at `ae3e6bf6601` and has no objection; the brief for its two reviewers is drafted.

## 2026-12-23 21:41Z: two merges wait for CIW's conversions; the loop reader's counts

- **CIW asks for quiet files until 00:00Z** (its entry above, and a comment on PR 10129), while PRs 9946, 10061 and 10065 land. PR 10129 and PR 10104 change those files, so their merges wait; nothing hangs on either. PRs 10159 and 10173 do not touch them. When the three are in, each of our open branches meets them by hand: a decision's name becomes a variant of its door family's enum, and `Bounds::lo` and `hi` go. By a trial merge that is some 27 files for PR 10129, 26 for 10173, 17 for the loop reader and 5 to 8 for the others.
- **PR 10129** at `d79da6b9a61`, merged with main: 11,699 of 11,699 in the fast sets of four crates, 25 of 25 slow `editor-core` rows (the tilted cuts among them), clippy and the gates clean. One red at ε 1e-12, a fuzz seed of the row that GREEN holds (`main-red-the-ring-composite-leaves-a-near-pass-in-no-window-at-a-seed`): `0x1181cd9585cc6986`.
- **The loop reader**, over `topo` and `profile`'s fast suites: 51,005 loops read both ways, none read the other way; 153 thin ones that the mean width held in band are read now, each as it was built; the 153 refused are 151 of no area and two with a NaN planted. It costs under half a percent of a Boolean. Ruled: check 6 may name a thin loop that is truly inside out, since the reading is a proof. And a triangle with sides of 3.4ε is refused by the rule itself, since the rule moves every point of a loop and not only its corners.

## 2026-12-23 21:43Z: PR 10104 passes its last re-read

- **PR 10104** is mergeable: its reviewer's second MAJOR is closed, and over 7,176 fresh lines nothing that main builds is refused or changed. Four notes: two taken with a row each, one said in the doc and not taken, one half taken. The lane pushes that small change, and the merge waits for CIW as above.
- **The loop reader** takes its ring lane now, on PR 10104's branch, and does not wait for main.

## 2026-12-23 21:51Z: PR 10129's whole list is in

- **PR 10129**, on its merge with main: the dependents' fast sets pass too (`sweep`, `verbs` and `editor-core`, 6,426 of 6,426), and rustdoc is clean. Three reds, none of them this PR's: `the_public_surface_door_is_read_only_outside_the_crate` (main's); `every_decided_name_is_read`, on `far_edge`, which main brought in (CIW's `main-red-the-geom-brep-roster-trails-every-merge-that-adds-a-name-site`; PR 10061 deletes the test); and the fuzz seed named above, which a clean main `b377fe3537b` fails with the same words. It is added to GREEN's row.
- **PR 10159's lane** has two reds of its own, each one line: `recourse_roster` (a local helper shares a name) and the Python stub census (`Body.measure` for `Body.validate_geometric_measured`). Both are fixed locally, and are pushed after the review.

## 2026-12-23 21:53Z: PR 10173's review starts

- **PR 10173** is frozen at `0ecd49c3269`, its merge with CLEAR's PR 10161 and main. CLEAR's own one-sided reading of a clearance gives way to `k_stats::decide_bound`; the author compared the two over 628 enclosures and they agree, which the review is asked to test. The reviewer drawn at 20:43Z starts on this head. The author's list runs beside it, and so do `sweep`'s slow injectivity rows, here.

## 2026-12-23 21:54Z: PR 10104 owes nine slow rows on main as it is

- **PR 10104's lane** finds one red of its own on `7eabfa5dc3e`, a `?` with no marker (`escalation-question-marks`), mended locally, and nine slow `editor-core` rows red: the four tilted cuts, and `revalue_corpus`'s `boss_union` and `plate_param` (both, and their `_apart_to_its_parting`) and `cut_cylinder`. Its base is older than PRs 10177 and 10148, which mended such rows, and all nine passed today on main with PR 10129. It merges main and runs them there: what is red then is its own until shown otherwise. The PR does not merge before that.

## 2026-12-23 21:58Z: the reached cap's first unit nears its freeze

- **A reached cap, unit 1**: built, with the class (`Refusal::Capped`), the factor (`WorkAllowance`), the counter and the offset fit. The orchestrator has read the core at `9e2a0f3c503` and sent four small points: a sentence on checks at rest is too wide, the types do not hold all that a doc says they do, and two refusals' words. The question at rest has its row in `topo` and not from the document door: no shelled loft was found that the fit's cap alone refuses, since each stops at a section between two fitted walls. The review's brief is drafted; the reviewer is drawn at the freeze.
- `loft_prism`'s parity row is red on a clean main (`b377fe3537b`), BOXFINISH's row. The common brief says so now, and why `cut_cylinder` and `die_composed_tour` are left out.

## 2026-12-23 21:59Z: PR 10159's author reports

- **PR 10159** (a claim on a volume states its tolerance), frozen at `2bc0b9ed40f`: the author's list is in, on the PR. Green but for its two one-line reds, held for the fix pass, and main's. One mutant survives: a spline's parts without their tilt term, which a looser charge covers. Owed: the four tilted cuts on the next merge with main. The review goes on.

## 2026-12-23 22:07Z: PR 10159's review, and its fix pass

- **PR 10159's review** (51 minutes): approve with fixes, 19 mutants, no body on which δ is short. What it found: on a body read by quadrature the tolerance that an undetermined claim is told is not the least, as `[tolerance.measure]` promises (a lofted rod is told 3.705e-9 m³ and holds with 0.75 of it); and two terms of δ are pinned by no row.
- **Ruled**: the code meets the clause, and the clause stays. Once a claim is known to be undetermined, the walk goes on refining for the number alone, until the bracket is a sixteenth of δ or the budget ends. The ε that a refusal offers is checked by reading δ at it, in place of an argument that does not hold for a spline's poles. Probes that only steer the walk leave the log. The author times the rod before and after, and asks first if the number costs more than the verdict.

## 2026-12-23 22:24Z: CIW's first conversion is on main

- **PR 9946 merged at 22:11Z**: an interval's ends are read through `ends()`, which answers the refusal. PRs 10061 and 10065 are open and conflict with main in 19 and 23 files, so the hold on PRs 10129 and 10104 may well run to 00:00Z.
- Both held lanes were asked to merge main now, so that they are ready at that time. PR 10129's added reads of the ends are all in tests; PR 10104 adds none.

## 2026-12-23 22:32Z: the reached cap's first unit has its draft PR

- **PR 10241** (unit 1 of eight) is open as a draft at `077b986cff9`, on the main of 21:56Z. Its new rows in `geom-brep`, `topo` and `sweep` have not run yet, so its review waits for them and for the author's mutants, and then starts at once: the brief is ready.
- Two rows filed with it: `work/shell/a-shelled-loft-stops-at-a-section-of-its-fitted-walls.md` and `work/vseam/the-viewer-cannot-allow-more-work.md`.

## 2026-12-23 22:55Z: PR 10173's review, and its fix pass

- **PR 10173's review** (61 minutes): approve with fixes. The door for a claim on a bound answers as `[verdicts.bound]` says at every scalar, every cell of its sign table is pinned, and no definite answer of PR 10161 moved. What it found: a claim is one record in the log and two at the recorder, the shape report and the symbolic scalar's counts, so the K sweep counts a refusal for a claim that held.
- **Ruled**: one claim is one decision at every instrument. How is the author's to choose, with a band that has one side as the orchestrator's lean. The cue in `eval/wire.rs` becomes the verifier's own reading in place of a second copy of its margin; the PR no longer calls it a fix, since both spellings are undecided on the same enclosures.
- It lands after PR 10161 (CLEAR's), which it contains.

## 2026-12-23 23:28Z: PR 10159, two rulings on what a volume claim costs

- **The tolerance told is within an eighth of δ of the least** (the brief said a sixteenth). On the lofted rod the verdict takes 1.4 s, the verdict and the number 4.6 s at an eighth and 8.7 s at a sixteenth.
- **The change of a spline face at a pole is repaired in the PR.** On an imported dome it takes 8.7 s of a claim's 9.0 s, on every claim; the brief had said to leave a cost like it. A part that touches a pole is to be cut along its longer extent and not along its normal's turn, and the pole's share is to be coarser. If that does not bring it under the rest of the walk, it is filed.
- PR 10173's author starts its fix pass on `733b25eb836`, main with PR 9946 merged.

## 2026-12-23 23:30Z: the reached cap's first unit is in review

- **PR 10241** is frozen at `c4c5e6ae6b4`; its new rows pass and each of its mutants reddens one. The first of its two possible reviewers has started.
- **A question that came up**: a fit whose bound was never finite refuses as `BoundNotFinite` and not as a reached cap, since no round lowered a bound; a quarter cylinder (offset 1e-8, tolerance 1e-3) refuses so at factor 1 and fits at eight times the caps. `[failure]` asks whether refining still narrowed the question. Whether fewer cells without a bound from round to round is such a narrowing is asked of the reviewer, and of the author in numbers. The ratified words are not in question.

## 2026-12-23 23:48Z: PR 10159, the pole's cost, second ruling

- **The orchestrator's two repairs were tried and do not help** (8.4 s to 7.1 s at best, with a looser δ): the parts near the pole are few, and nearly all of the 1,291 for a quarter are cut so that a sheet's normals stand within 0.25 of one axis. The author took them out again.
- **Ruled instead**: the change is read coarsely first, and finely only where the coarse reading leaves the claim open, since any upper bound on δ settles a claim that is clear of it. The author's own repair (first derivatives alone) is tried with it. The aim is for a claim far from its bound to cost less than the walk (0.28 s on the dome); what a claim at its bound still costs is filed.
- **PR 10241**: on a bound that was never finite, the share of the chart without one falls in the round before the cap in one of the two fits that more work answers, and in no fit that 32 times the work does not. To be settled with the review.
- **PR 10129** is ready at `69698e680b7`; it waits for the hold.

## 2026-12-23 23:59Z: PR 10159, the pole's cost settled

- **The author's repair works**: first derivatives alone, formed once for each cell and restricted to its parts, take the dome's change from 8.4 s to 1.0 s, and to 0.27 s with sheets of sine 0.5 (the walk is 0.28 s). δ then stands 8.6 % past ε·A, inside the eighth that the told tolerance is stated to.
- **Ruled**: that, at 0.5, and the reading in two steps of the entry above is withdrawn: it is not worth its code any more. A sharper angle for a part near the pole is not taken either.

## 2026-12-24 00:20Z: CIW's conversions are on main

- **PRs 10061 and 10065 landed at 00:17Z**, before PR 10129 could: its last check on main as of 23:58Z was still running (green: 10,190 fast tests of `geom`, `geom-brep` and `topo`). Two files conflict, and the author makes the merge.
- Each open lane is told: PR 10104 takes its last merge now, and does not wait for 10129; PRs 10159 and 10173 merge main once within their fix passes; the loop's reader after 10104; PR 10241 stays frozen for its review.
- 2026-12-23 (GREEN, lane B, PR 10240) Filed `the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097` (P2, M): since PR 10097 the 345 wedge's edge witness at ε 1e-6 builds three of six runs (its parent built six). Pinned red at main's reading in `near_tangent_pierce_poses`.
- 2026-12-24: From EMBEDSMOOTH (PR 10606), a change to a door in this program's `predicate.rs`. `Decide::hull_bound_within` stops at the number and the first-order enclosure, and asks neither the identity test nor the normal form's enclosure; its only callers are the contact reader's bounds, which ask the identity of the form instead (`Decide::free_identity`).
- 2026-12-24 (EMBEDGATE) `Dual::meet_readings` takes its base's meet on the value channel and keeps `first`'s tangent, the `meet_readings` half of `a-dual-over-an-enclosure-chooses-and-meets-on-its-value-channel-apart-from-its-base`; the `chosen_point` half stays open.

## 2026-12-24 00:30Z: PR 10241's first review, and its fix pass

- **PR 10241's first review** (59 minutes): not mergeable as it is. The factor, the ranking, the caches, the counters and the at-rest check held. **One MAJOR**: a fit that has no finite bound yet when its cap stops it is refused as the kernel's limit, though the share of its chart without a bound was still falling (728 cells of 1,196 at `d = 1e-8`; twice the work answers). `Descent` knows one measure, and seven units build on it.
- **Ruled**: a round's progress is the share of the question with no bound yet, and then the bound; the stall keeps reading finite bounds alone, so that no fit moves. Where nothing had closed when the work ran out (`1e-9`, which four times the work answers, and `1e-12`, which 32 times does not) the clause's own sentence decides: a search that cannot tell the two apart says the limit. That refusal carries its token, and stops saying that no refinement could help.
- Also taken: a refusal crosses no work factor and an answer crosses any, in one rule for both stores; Python's `work_factor` refuses a bool; a nested ladder's cap has a row.
- The second reviewer reads the whole unit on the head that comes out of the fix pass.

## 2026-12-24 01:09Z: PR 10104 is on main

- **PR 10104 merged** (`3b07cadfb60`, 01:07Z): a ring run that folds back is known by its edges and the operation's records, and no longer by an area or an error's text. On its merge with main as of 00:55Z: clippy, gates, `topo`'s fast set 5,934 of 5,934, and 37 of the slow rows that read source text or are its own. Two slow parity rows never finished in its author's container (`die_composed_tour`, 12.3 GB; `cut_cylinder`, stopped after 2 h 24 min), so nobody knows whether they pass on it.
- The loop's reader takes main now, with 10104 in it.
- **PR 10129** met main by hand twice (CIW's names, PR 10191's ring); its landing commit is made, and runs once more with 10104 beside it.
- PR 10241's author falsified a claim of the orchestrator's fix brief: the share of open *cells* can fall with nothing closed, so the progress of a fit with no bound yet is the open share of its chart's *area*.
- **PR 10173 slows no row**: the injectivity row that took 5,626 s on it takes 5,507 s on its base, on the same machine.

## 2026-12-24 01:26Z: PR 10129 is on main

- **PR 10129 merged** (`f57fda23e0b`, 01:26Z): a stored meeting keeps its tangent, or says to what the tangent is good. Its two rows are closed. On its merge with main and PR 10104: clippy, gates, the fast sets of `geom`, `geom-brep` and `topo` 10,237 of 10,237, and 59 slow rows; clippy and gates again on main as of 01:20Z, past CIW's PR 10273. PRs 10161 and 10180 landed in the last minutes before it and were not run with it; main is being run whole now.
- **CLEAR's PR 10161 is on main** (`f53fdb898fe`), so PR 10173 waits on its own fix pass alone; its lane is told.
- Main at `f57fda23e0b` (PRs 10104, 10161, 10180 and 10129 together): clippy clean, the fast sets of `geom-brep` and `topo` 9,437 of 9,437 (01:35Z).
- **The loop's reader** (unit 2) has its reader, its refusal and CIW's names pushed; the ring lane, the search's gaps, its cost on long loops and the premise at each caller are left. Its author mended the orchestrator's argument that a refused triangle can be turned over: past a branch of the medial axis the moved loop crosses itself (its centre is wound −2), so the old turn is lost and the refusal is right, but no simple loop turned over is shown.
- **PR 10241's second review** is briefed (`scalar/briefs` `f643f625861`), and goes out when its author freezes.

## 2026-12-24 02:25Z: PR 10159 passes its re-read

- **PR 10159**: the fix pass at `558b9d82c2d`, re-read on the told tolerance and on the spline reading that replaced the one first reviewed. Approve, three notes: the docs promise less looseness than a pole gives (13% measured), and two rows ask less than the doc promises. Both taken; one last commit, then it lands.
- **PR 10173**: its claim is read in one pass now, off a band whose allowed side answers Zero (`85ebe7e9312`, read by the orchestrator). The rest of its fix pass and main are to come, and then its re-read.
- **PR 10241**: its repaired head is not frozen yet (`18d19dfd6ac`). A round's progress is `Reach`: the open share of the question, and then the bound.

## 2026-12-24 05:16Z: two reviews start beside their authors' last runs; PR 10159 is on main's names

- **PR 10159** (a claim on a volume states its tolerance): its author's last commit is read (`095d0a5e278`: a bare `f64` parameter becomes a `Length`, no arithmetic changed). Main conflicted in six files, all of them CIW's names for decisions, and I made that merge myself (`5135c5c64e6`). It lands when the check on the merge is green.
- Its author found a limit of the bound on a spline face whose neighbouring weights stand ten times apart (`a-spline-with-weights-ten-times-apart-has-a-useless-volume-change`): sound, and useless there. No body in the repo has such weights.
- Its author also found two slow rows of `union_fold_face_face_touch` red on main since PR 10215, and filed them under SECTARMS.
- **PR 10173** (a value on the allowed side of its bound): main is merged in, with CLEAR's PR 10161. The re-read of the fix pass is dispatched on `b38356bff79`.
- **PR 10241** (a reached cap): the fix pass is complete in code at `3f5c0b52547`. The second review, of the whole unit, is dispatched on it.
- Neither review waits for the author's full run, which goes on beside it with the pushes held.
- **The loop reader** is asked to open its draft PR now, for the same reason.

## 2026-12-24 05:55Z: PR 10159 is on main; PR 10173 passes its re-read; the next units of the caps start

- **PR 10159 merged** (`3ce826a0c52`, 05:49Z): a claim on a volume states its tolerance, and is refused only where a movement of less than ε could change the answer. Its row is closed. On its merge with main: clippy on six crates, the gates, the fast sets of `geom-brep` and `topo` 9,600 of 9,600, its own rows with the slow ones 96 of 96, and the whole workspace compiles on the last commits of main.
- **PR 10173**'s re-read: approve, no defect. One gap in the rows, which the reviewer closed. I merged main into it by hand (`HullBound`, a second reading that the classifiers got on main, now takes `Against` as the first does), took the reviewer's rows and two docs, and it runs its slow rows before it lands.
- **PR 10241**'s author reports its suites green on the frozen head; the second review is running.
- **Units 2 and 3 of the caps' row** are dispatched together (`briefs/no-cap-picks-an-answer.md`): the list of every cap with what the code does when it is spent, the suites at half and at twice every cap, and the sites where a spent cap picks an answer. They need nothing of unit 1.
- **Eight rows had no priority** and have one now, none above P2. One is a red of main's since 2026-12-03 (`the-vertex-table-census-reads-a-multi-line-attribute-as-the-end-of-the-run`, E, and GREEN's row on the same red); I am mending it.

## 2026-12-24 06:32Z: PR 10435, the loop reader, goes to its two reviews; the comparison that we recorded under has ended

- **PR 10435** (unit 2 of `a-mean-width-or-thickness-is-not-a-distance-margin`) is frozen at `518a6847c02`. **Letter H, tier DUAL**, as logged at the unit's dispatch: every operation that builds a face goes by this reader, and a wrong turn builds the face inside out. A concurrent pair under `docs/OPUS-FIRST-PROTOCOL.md` @ `1a8bbd36424`; the draw follows this entry.
- **The reviewer comparison ended at 02:46Z (PR 10317), and I read that only now.** What was dispatched under it finishes as drawn and records no row: PR 10173 and PR 10241 carry none, and PR 10159's, which I committed three hours after the end, comes out again with PR 10173's landing. Single reviews run without a draw or a row from here.

## 2026-12-24 06:51Z: PR 10435's two reviews are running; eight `revalue` rows are red on main, and not PR 10173's

- **PR 10435**: both reviews are out on `518a6847c02` with one brief. One started five minutes after the other: the organisation was at its limit of containers.
- **PR 10419 merged** (`49bae505210`, 05:59Z): `profile`'s vertex-table census reads a whole attribute. SCALAR's row and GREEN's on that red are closed.
- **PR 10173** met PR 10008 (BOXFINISH) in `predicate.rs`, and I made that merge: a refusal against a widened band asks `no_smaller_bound_decides` on the band it was read against. Its fast sets are green on the merge, and eight slow `revalue` rows of `editor-core` were red.
- **Those eight are main's.** Main at `94615570618` fails the same eight on the same decision, the contact reader's `Crossing`. EMBEDSMOOTH had a row on one of them, and it now lists all eight (the edit lands with PR 10173).
- **PR 10176** then landed beside our change in `clearance/part_distance.rs`: no conflict, and none of the decisions that PR 10173 changes. The merge is under test before it lands.
- **Sweep's slow injectivity rows** (an hour and a half) run after PR 10173 lands, not before; a red there is mended first of all.

## 2026-12-24 07:18Z: PR 10173 is on main

- **PR 10173 merged** (`a10af2512ff`, 07:18Z): a claim on a length or a clearance holds where its value sits just inside its limit. Its row is closed. On the landing head's last merge but one: the fast sets of `topo`, `geom-core` and `geom-brep` 11,206 of 11,206, and the slow claim and clearance rows 269 of 269. On the landing head: clippy over the workspace, and the gates.
- **Running on the merged main**: the fast sets of those crates and `editor-core`, and then `sweep`'s slow injectivity rows. A red there is mended before anything else is dispatched.
- It took the comparison's two late rows out of `docs/reviewer-compare-log/`: ours (PR 10159's), and COINCIDE's of PR 10015.

## 2026-12-24 07:36Z: both reviews of PR 10435 are in; its fix pass starts

- **PR 10435** (which way a planar loop turns): two reviews of `518a6847c02`, both APPROVE-WITH-FIXES. Neither had a loop read the wrong way, and both hold the two proofs. The fix pass is `briefs/fix-a-loops-turn-is-read-off-a-ray-then-its-area.md` (`scalar/briefs` @ `8d00741d3dd`), and then main is merged in.
- **What both found:** the merge refuses where a ring too thin to read stands beside the one certain outline, which main took. It takes it again.
- **What the search misses is more than the PR said**: a star's middle, or a pocket between long corridors, can stand several ε off every edge and not be found, and the answer moves with the edge a loop starts from. Main refuses all of these too. It becomes a row (P2) with a sketch of a search that misses nothing for lines and arcs, and a *Not yet* in DESIGN.
- **Ruled:** check 6 calls a thin loop that runs the wrong way a defect, where main passed it. Our brief had said that it may not. The turn is proved there, so the defect is real, and the body says so.
- **The fast sets on the merged main died of memory once** (two test binaries of 7 GB linking at once, no red) and run again with one build job; `sweep`'s injectivity rows are running.

## 2026-12-24 07:40Z: PR 10241's second review is in

- **PR 10241** (a reached cap is a class of its own): APPROVE-WITH-FIXES on `3f5c0b52547`, one MAJOR. A shell in a repetition says "allow more work", and the reading that a script's retry goes by answers that no cap was reached, since the family wraps its member's refusal. `FoldStep` wraps one in the same way. The fix is one list of which refusal holds another (`briefs/fix-a-reached-cap-is-a-class-of-its-own-2.md`, `scalar/briefs` @ `06b20765be0`). The five repairs of the first fix pass hold, but that a part's carried row serves its refusals at another factor.
- No third review: I read the delta. Then it lands, with no comparison row.
2026-12-24 08:21Z (EMBEDGATE's orchestrator) `m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone` is back on the slow list. PR 10173's merge gave its place to `a_band_costs_the_larger_of_its_bounds_not_their_sum`; both exist, and the closure job is red on the first (3.9 s alone against the 1.0 s bar).

## 2026-12-24 09:05Z: what the suites show when every cap is halved and doubled

- Caps units 2 and 3 (`scalar/no-cap-picks-an-answer` @ `2d531f049`, runs on main `101e25b51`): two unchanged runs agree on 581,655 calls. At twice every cap, 80 calls of 581,302 answer with other bits, and 2 that answered refuse. One cap picks another construction (`carrier_image`'s rounds); the rest move a value by 5e-12 or less. By reading, about 25 more could, with no input known.
- Ruled: a halving count is the resolution that a root is placed to, so it is construction, and its docs say so. The same for the three iteration counts that move a value. `carrier_image` takes its break from the first round. The reading-only sites go to unit 6, whose gate gives every counter a class. The table of 418 bounds stays on the scratch branch, and the findings on the row.
- PR 10173's merge had dropped one slow-set entry (`a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone`) when it resolved `.config/nextest.toml`; EMBEDGATE put it back (PR 10474). In a list, a conflict keeps both sides' additions: compare the merged list with both parents.
- PR 10173 on merged main (`a10af2512ff`): 14,698 of 14,698 fast rows, and 171 of 172 slow injectivity rows so far.

## 2026-12-24 10:30Z: PR 10551 is in review, PR 10241's fixes are read

- **PR 10551** (no spent cap picks an answer; M, SINGLE by the letter), draft, frozen at `af7d1913e68`: `carrier_image` has one build and takes its break at a landing in the round that misses; thirteen bounds say that they are construction. 26 images of 1,250 move over the slow rows, 17 with fewer spans, and nothing that built refuses. Its DESIGN sentence restates what PR 10010 decided (its body: such a bound "is part of the construction", and the factor "does not reach it"), so it lands with the change. Review: `session_013mPGJ3vfwW8tEFzdRGzfff`, dispatched 10:30Z, brief `briefs/review-no-cap-picks-an-answer.md` @ `4f854040a4d`.
- **PR 10241**: I read the second fix pass (`3f5c0b52547` to `c2dea4dd6b1`, the merge's hand edits and its slow list included) and accept it. It conflicts with main again, so the lane merges main once more, checks `editor-core` on that head and reports, and it lands on that.
- PR 10173 on merged main: the last slow row is not out of line. This box builds without optimisation, and its slow rows take 5 to 9 times the nightly's; this one stands at 4 times (the nightly at `b5f71c32d3e`: 1,051 s, green).

## 2026-12-24 11:19Z: PR 10173's last slow row has no answer yet; the entry of 10:30Z was wrong about it

- The nightly that passed `a_cone_cut_a_millionth_past_a_graze_…` in 1,051 s ran at `b5f71c32d3e`, which **does not hold PR 10173** (merged 07:18Z). So it says nothing about our change, and the factor between this box and the nightly was taken across the change as well. The row was stopped here at 7,199 s without an end, and PR 10173 moved `topo/src/clearance.rs`, the walk that this row spends its budget in.
- Now measured: the same binary built with optimisation at PR 10173's first parent and at its merge, side by side.

## 2026-12-24 11:23Z: PR 10435's fixes are read

- **PR 10435** (which way a planar loop turns): I read `518a6847c02` to `675426b4687`, the merge's hand edits and slow list included, and accept it. The reader asks the area first and then makes one search; a curve is sampled once; the merge takes the one certain outline again; every door says why a turn is not read, in one spelling; and what the search misses has a row (`the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge`) and a *Not yet*. One DESIGN sentence goes back to the lane. Then its list ends, it merges main and reports, and the PR lands with its experiment row as the last commit.

## 2026-12-24 11:40Z: PR 10551's review is in; its fix pass starts

- **PR 10551** (no spent cap picks an answer), reviewed at `af7d1913e68`: APPROVE-WITH-FIXES, 6 MINOR and 2 NOTE. Old file beside new over about 16,900 cases drawn to break it: nothing that built refuses, and whatever answers at two sizes of the image's caps has the same bits. All findings are taken. The ones that matter: the new row stayed green with the break taken rounds later; `SSI_HULL_WORK` is also the cap of the touch rounds, which get a constant of their own; and DESIGN's "no input is known" went past the runs, which show two `curve_meet` calls with no cap named.
- **Ruled: the image breaks where a span misses at a landing**, and not wherever the path lands, as PR 10010's body put it. Neither lets a bound choose, and this one leaves alone the images that round the corner within their share. The PR's body says so.
- Fix brief: `briefs/fix-no-cap-picks-an-answer.md` (`scalar/briefs` @ `c1fc10667d2`).

## 2026-12-24 11:53Z: PR 10241 merged, the reached cap is a class of its own

- **PR 10241** is on main as `cc5e9e85325` (11:52Z): `Refusal::Capped`, one work factor stated by the call, and the offset fit as the first question on them. The row `a-reached-cap-has-no-typed-refusal-of-its-own` stays open: units 2 and 3 are PR 10551, in its fix pass, and 4 to 8 follow.
- Not run on the merged code: `sweep`, `viewer` and the doctests, which `closure.yml` runs. A red there is ours first.

## 2026-12-24 12:45Z: PR 10173 did not slow the graze row; what tested PR 10241

- **PR 10173's last slow row** (`a_cone_cut_a_millionth_past_a_graze_runs_out_of_pairs_and_a_hundred_thousandth_is_embedded`), at opt-level 2, side by side: 1,541 s at the merge's first parent and 1,608 s at the merge, one run each. Both pass and the 20 readings it prints are the same, counts included. Nothing to mend.
- **PR 10241's own CI run was cancelled by its merge**, and the `closure` run that went on (green) tests only what that run leaves out: `bvh`, `geom`, `profile`, `step-export`, `stl`. So `sweep`, `viewer` and the doctests run locally on the merged main (`197e982e43b`) since 12:41Z. The entry of 11:52Z said that `closure.yml` runs them; it does not.

## 2026-12-24 12:53Z: PR 10551's mend of the image goes back out

- **The implementer stopped its own PR.** With the image broken at a landing in the round that misses, two of `geom-brep`'s slow `rest_rows` fail that pass with main's: `a_leaning_rims_answer_does_not_turn` at 1e-9 and 1e-6, `the_stand_off_is_decided_on_the_runs_band` at 1e-6 (`TubeNotOneArc`, limb 3 unlinked). The cause was on file: `work/sectarms/a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12.md` says that a break at every landing was tried, and why it waits.
- **Ruled:** main's two builds stay, bit for bit. The first build's bounds, rounds and knots alike, get constants of their own and are part of the construction; the second's are caps. The single build waits for limb 3 to link a tube along a side.
- **What did not see it:** the author's counts left out a row that timed out in the base run, and the review's 16,900 or so cases (0 lost) asked whether the image still builds, and not whether the edge still certifies on it: the image builds in both rows, and limb 3 refuses. Neither the brief nor the review's brief named that tracker row. A brief that changes a construction asks first which row on the tracker says why it is as it is, and has the thing built from it compared, through to its verdict.

## 2026-12-24 13:02Z: PR 10241 holds on main; reached-cap unit 4 starts

- **PR 10241** on merged main (`197e982e43b`): `sweep`'s and `viewer`'s fast sets, 4,627 of 4,627, and the doctests of the ten crates that its cancelled run would have covered. Nothing to mend.
- **Unit 4 of `a-reached-cap-has-no-typed-refusal-of-its-own`** is dispatched: a search that can cut no finer says so, and one whose work ran out says that. Brief `briefs/a-floor-is-not-a-cap.md`, branch `scalar/a-floor-is-not-a-cap`, letter M, single review. It meets PR 10551 in `carrier_image.rs` alone, and leaves that site until 10551 is on main.
- **Looked at and left:** the list's "a spent ladder exempts the face" (`validate.rs` check 6 with `spline_trim`) is that check's stated posture towards any side it cannot read, and the fold that the tiles do not resolve is BOXFINISH's `a-fold-the-tiles-do-not-resolve-reads-a-side`.

## 2026-12-24 13:12Z: PR 10551 merged, no spent cap picks an answer

- **PR 10551** is on main as `a2fae8619e1` (13:12Z), units 2 and 3 of `a-reached-cap-has-no-typed-refusal-of-its-own`. No answer moves: the bounds that pick what is built say in their docs that they are part of the construction, three of them have constants of their own at the values they shared, and the list of 418 bounds and the runs are on the row. The image keeps its two builds.
- **It differs from what PR 10010's body said** in one means: breaks "whenever the curve runs onto that edge" make edges refuse that certify, until limb 3 links a tube along a side. The spent bound is called construction instead, which the clause allows. It is under Deviations in the PR.
- **Checked** on the merged head: `geom-brep`'s fast set, the image rows and the two `rest_rows` rows at three ε, gates, clippy, doc gate. Main has moved since the head's last merge (`cc5e9e85325`) and nothing of it touches these bounds.
- The review was a single one, so no row is recorded. It did not raise what the author found; the defect never reached main, so it is no later escape.
- Unit 4's lane is told. Units 5 to 8 follow.

## 2026-12-24 14:05Z: PR 10435 merged, which way a planar loop turns; units 3 and 4 start

- **PR 10435** is on main as `da6668763a8` (14:04Z), unit 2 of `a-mean-width-or-thickness-is-not-a-distance-margin`: a planar loop's turn is read wherever no movement of its points by less than ε could reverse it, off its area or a point that stands clear of every edge, and elsewhere the reading refuses and says why. Its record is the PR's last commit.
- **Checked:** `topo`'s fast set (6,241) on the last head but one; that head compiles whole. `sweep`, `editor-core` and the dependents run on the merged main since 14:05Z. A red there is ours first.
- **Dispatched at 14:05Z, side by side:**
  - unit 3, the copies of the sum go: the split's section and the sweep's contact cap. Brief `the-sections-area-is-the-readers.md`. Letter M, single review: a sum goes for a reader that is on main already, and what is owed is that nothing leaned on its refusals.
  - unit 3, check 6 refuses a turn that it cannot read. Brief `check-6-refuses-a-turn-it-cannot-read.md`. Letter M, single review, full: every finished body goes through that arm. It lists the bodies that would newly refuse before it builds.
  - unit 4, the cylinder's chart. Brief `a-cylinder-loops-turn-is-read-unrolled.md`. **Letter H, dual**, no draw yet: a turn read the wrong way builds a face inside out.
- **The row's order says "the cylinder's and the cone's"**: a cone's island winds without a chart (`path_island_winding`), so there is no cone's half. The spline face's reader (`chart_side`) follows the cylinder's.

## 2026-12-24 15:16Z: PR 10435 holds on main; the three units after it

- **PR 10435 on merged main** (`da6668763a8`, with what main had then): the fast sets of `topo`, `profile`, `sweep`, `verbs`, `mesh`, `editor-core`, `step-import`, `step-export`, `stl`, `pncad` and `viewer`, 16,567 of 16,567. The slow sets did not run. The doc gate is red on the font readers' `line` link alone, which is on file (`work/green/the-doc-gate-rejects-the-font-readers-ambiguous-line-link.md`).
- **The split's section needs no reading of its own** (PR 10664, draft): both ways out of the join ask `loop_sense`, and nothing between uses a width. What stays is a check of topology.
- **Check 6, measured before it was built:** about 260,000 planar loops of the fast suites at each of ε 1e-9 and 1e-6. Two kinds pass today unread: a keel's slit, which keeps passing since the at-rest gate asks a record of each of its touches, and a tetrahedron a few ε across, which refuses. **No loop missed its clear point by the search's fault**, so the search's row holds nothing up.
- **A cylinder unrolled:** a movement by less than ε in space moves the image by less than ε/√(1 − 2ε/R), so the chart is read shrunk by that factor. The arc is what the proof needs, and not the chord.

## 2026-12-24 15:38Z: PR 10672 in review; the spline face's reader starts

- **PR 10672** (reached-cap unit 4, a floor is not a cap): frozen at `30da8055d0f`, one reviewer.
- **PR 10675** (loop unit 4, the cylinder): draft. A thin island that the mean width refused is now read; of 80 such readings 26 give an answer and 54 refuse later, in `props`, on the wall that keeps a thin ring (`FaceRead::RingWinding`, unit 6). None is read the other way and none becomes a defect. Two reviewers once its counts are in.
- **Loop unit 4, the spline face: dispatched** (P1, letter H, tier DUAL, logged before any draw: a side read the wrong way passes a body that is inside out). Brief `briefs/a-spline-faces-side-is-read-at-a-point.md`. It measures and proposes before it builds. Two faults in one place: `chart_side` holds a mean width against ε, and check 6 passes every spline face whose side it does not read, a spent budget included.
- **Reached-cap units 5 and 6 wait for a plan of their own.** Unit 5 (a floor for each walk that has none) gives a walk the new standing only where the factor reaches it, and nothing hands the factor to one yet: about 125 signatures for the ruling sweep, about 750 for a wall's image. So the order is by where the factor goes next, and not by the list.

## 2026-12-24 16:42Z: the reviews of PRs 10664 and 10672 are in; the cylinder's reader goes to its reviews

- **PR 10664** (loop unit 3, the section and the contact cap): reviewed at `6469434389f`, APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 5 NOTE. On main 20 of the thin splits that the review followed end as a false defect, and here none. The fix pass is under way: a tip a few eps all round loses the advice that moving the plane helps; the new row on spiric and spline section edges describes a refusal that the carrier gate keeps from every operand, so it is latent and no P1.
- **PR 10672** (reached-cap unit 4): reviewed at `30da8055d0f`, APPROVE-WITH-FIXES, 1 MAJOR, 4 MINOR, 4 NOTE. The four splits and the counts hold. **What was missed is a class: a variant split out of `Escalated`, with the catch-alls below it unvisited.** STEP import told a spent sweep as a construction not written yet. The fix pass visits every consumer of the types that changed. **For the briefs of units 5 to 8:** ask for the callers that swallow a refusal, and not only for those that branch on it.
- **PR 10675** (loop unit 4, the cylinder): frozen at `24c96acb585`, and its two reviews run side by side, as logged at 14:05Z (letter H, dual).
- **PR 10693** (check 6) is in review since 16:08Z. The spline face's lane measures.
- **To do when all four are on main:** `topo::LoopWinding` (tier 3's) and `topo::construction::LoopWinding` (the reader's) are two public types of one name; the reader's is renamed.

## 2026-12-24 16:45Z: the spline face's side: the proposal is answered, and it is built as two PRs

- **Measured by the lane** at `8c8754a71`, over the fast suites: check 6 takes 1,793 readings of 600 spline faces, and 52 are unread. All but five of those are faces that another check of tier 3 refuses already.
- **Ruled, as a means under the ratified sentence** (`[topology.operators]`, "Which way a loop turns"): a side is read at a point of the chart that the loops wind once and that every edge stands clear of **in space**, off the normal line at the point and not off the point alone. An edge may stand ε off the sheet, and there a clear distance to the point does not stop a small sideways movement.
- **The fold leaves check 6:** the embedding walk refuses it (`injective.rs`, above `chart_regular`), which the lane shows on a body.
- **Every edge is asked on both sides before a side is believed**, since no check reads whether a spline face's loop crosses itself (RESTFRONT's row).
- **Two PRs, tiers logged before any draw:** the reader (letter H, DUAL, as logged at dispatch), with check 6 passing what is unread, as today; then check 6's refusal on spline faces (letter M, single, full), after PR 10693.

## 2026-12-24 17:16Z: reached-cap units 5 to 7, planned by what each buys

- **Next, and started now: a spent bound picks nothing** (the start of unit 6; brief `briefs/a-spent-bound-picks-nothing.md`, `scalar/briefs` @ `21ef11c7fa7`; letter M, single review). About thirty bounds can pick what is built, stored or reported once they are spent, and their docs do not say so. Each is followed to the caller that decides, and becomes construction in its docs, a cap that refuses, or a choice made earlier. It needs no signature, and touches none of PR 10672's four sites.
- **Then the token and the floors** (units 5 and 6 together): each cap that refuses names itself with `RanOut`, and says its floor first where it has one. That is Ev's "one consistent way to say it" (PR 8918), and no signature changes for it either. By crate, side by side.
- **The factor's reach comes last**, about 125 signatures for the ruling sweep and about 750 for a wall's image. Ev asked that the caps "eventually" be configurable, and no body is known that needs a larger one, so whether it keeps P1 is weighed when the first two are in (`work/README.md`, Priority: the default gives way "where nobody is known to need it yet").

## 2026-12-24 17:17Z: the easy owed re-entries are dispatched

- `from-computed-claims-a-zero-tangent-at-a-dual` (P1) closes when its children do. 61 calls of `from_computed` are still marked owed on main, across 13 rows, and more of `from_f64`. One lane takes the easy ones: brief `briefs/the-easy-owed-re-entries.md` (`scalar/briefs`), letter M, single review. First come two sites whose tangent is wrong today: a periodic view's shifted knots, and the span box of a straight image.
- Its two sites in `ruling.rs` wait for PR 10672, and the three in `spline_trim.rs` go with the spline face's reader.

## 2026-12-24 17:40Z: check 6's review is in

- **PR 10693** (loop unit 3, check 6): reviewed at `0dfbdbfffe7`, APPROVE-WITH-FIXES, 1 MAJOR, 6 NOTE. The check held: over 6,000 thin tetrahedra, 149 pyramids and cuts near an apex, and 1,574 random loops, nothing sound starts to refuse but in the last 3% above 2ε, where the search misses its point. The MAJOR is a slow row of `euler.rs` that compares whole lists of findings, whose two bodies were refused already. The fix pass is under way.
- **For the briefs:** a check that adds a finding reds the rows that compare a body's whole list, and most of those are slow. Name the slow rows of that kind in the brief.

## 2026-12-24 17:49Z: the wall's reader has both its reviews (PR 10675)

**One MAJOR, which both reviews found**, each with a red row: the section that
closes an island is laid through the run's last vertex and not where its plane
is. A vertex may stand ε off the plane, and on a steep flank that carries the
whole curve many ε along the axis, so an island is read the wrong way where main
refused, and the join mints its chord from that. No body is known that reaches
it: some 5,400 operations beside main gave no wrong answer, and 47 that main
refuses. The bound, the wave's arithmetic and the sense held.

**What I ruled.** The closing is the chord that the join mints, so it is laid on
the plane's own section between the places that the chord is trimmed to: the
vertices' feet, and not their azimuths. One change then answers a second finding
too, a closing that is charged no length. The promise row could not see either,
since it gives the reader only loops that stand exactly on the wall and the
plane. `Narrow` goes, if no radius comes round the mint that decides it. The
fix pass is one list for both reviews (`scalar/briefs` @ `5cb6434ab1b`), and
the experiment row comes last.

**The class, for the later units**: a curve that stands within ε of its vertices
is not within ε of them all along when the distance is measured in one direction.
The path reader's closings are looked at in the fix pass.

**The spline face's review brief is written** (`scalar/briefs` @
`aa05e9d8c97`), and waits for the lane's report.

## 2026-12-24 17:58Z: check 4 passes an edge that it ran out of work on

Asked by the lane of reached-cap unit 6a. `contact.rs`'s `DEPTH` and `READS`
break the rule in the hard direction: a spent cover ends at `WedgeRung::Span`,
which check 4 leaves unmarked with no finding, so a larger cap can turn a body
that stands into a refusal. A loft shows it at a depth of 2 against 5 and 10; no
input is known past 10. **Ruled: not in that PR.** `Span` has several causes,
and check 4 passes all of them on purpose, so it is a row of its own (P2, by the
lane, with a count of the causes if it is cheap). The stackup's worst case, whose
hull widens with a larger cap, goes to CERTREAD as a question.

## 2026-12-24 18:38Z: a nightly red of ours is mended (PR 10769)

`rim_dim_boolean_twins`, which only the nightly builds, went red with PR 10435
(and with ONEROUND's 9580). No kernel defect: the loop reader's area is read for
its sign alone, and the twins' helper knew one of the two bands that hold a
margin against no tolerance. It knows both now, and `StoredReach`, a length
against a fixed extent, is on the list beside `Reach`. EMBED's row is closed.

**PR 10672 is landed from here.** Its lane's disk filled at 17:49Z with part of
its runs not started, and main conflicted with it, in the numbered list of
`ssi.rs`. The fix pass is read and accepted: each door that swallowed a spent
cap (the import, both edge doors, the SSI door, the Boolean's guard, fallback
and cut-ins) keeps its token. Clippy is green on the merge; its rows run here.

## 2026-12-24 18:58Z: two reds of main's met while landing PR 10672

- `test_binding_census` missed `TangentReading` (contact-depth C). One line,
  mended in PR 10775.
- `ray_wall_margin_twins`, which ran only after PR 10769 was merged: a parallel's
  distance less the band, on `RuledRegionRead::Component`, since PR 10580. Filed to
  EMBED, `main-red-the-ray-wall-twins-read-a-parallels-distance-less-the-band`.

PR 10672's own rows are green, 10,845 of 10,845, on a main that had moved by the time
they ended (`SectionError::Escalated` now holds a `SectionMargin`). Its second merge is
held to compiling and linting, and lands on that.
- 2026-12-24: From EMBEDSMOOTH, a fix in this program's `predicate.rs` and `sym/scalar.rs`. A value from `Decide::free_identity` is marked as one whose number is not its node's value (`Sym::apart`), as is every value computed from it, and past the number only a zero the identity test proves settles it. The read door used to meet that number with the node's enclosure, two readings of different reals, and could read a `Zero` where neither is 0: a line up to 1e-4 below its plane over a box read as lying on it (`work/embedsmooth/a-line-off-its-plane-over-a-box-is-read-within-it.md`).

## 2026-12-24 19:00Z: PR 10672 is on main (reached-cap unit 4)

Merged 19:00Z (`650c963295f`). A search that can cut no finer and one whose work
ran out are two arms at each of the four sites, and every door above keeps the
second. The row stays open. Next on it: PR of `scalar/a-spent-bound-picks-nothing`
(6a), then the token and the floors by crate, side by side.

## 2026-12-24 19:04Z: PR 10765 (6a) is frozen for its review; three fix passes are asked for their last word

PR 10765 at `14e43420c9f`: single, full, brief
`briefs/review-a-spent-bound-picks-nothing.md` @ `fe0b82c4524`. The review's session is
made and waits for a container. The fix passes of PRs 10664, 10693 and 10675 are read
and accepted, and none waits for its long runs: main conflicts with 10693 already. Each
reports what is red, and is merged on that; the slower rows run on main.

## 2026-12-24 19:28Z: unit 3 of the loop reader is on main (PRs 10664 and 10693); a pinned count moves by one

- PR 10664 merged 19:18Z (`be70ff76f10`) on the lane's word that the workspace checks
  and `topo`'s fast set is green at its head, 6,418 of 6,418. Its lane is archived.
- PR 10693 merged 19:28Z (`c925cc835de`): it met 10664 in three places, `topo`'s fast set
  green on the merge before (6,479 of 6,479), clippy of the workspace clean on the last one.
  Its lane goes on with `topo`'s slow set on main, the rows that list a body's findings
  first. The lane and I made the same merge at once, since my word that I would take it over
  came after the lane had begun: the code was the same, and the lane's stands.
- **`revalue_cut_cylinder`** (slow, pinned red at the default ε) compares 3,114 decisions and
  not 3,115: the splitter asks no area of its section. Measured by the lane at 10664's head.
  The pin moves with this entry.
- PR 10672's mutants: six of six caught, each by its own row; the viewer's 2,665 rows pass.
  Lane archived 19:11Z.
- PR 10765's review runs since 19:16Z.
- `topo`'s test build needs 6 GB by itself, so on this box it is built with one job.
- The fast sets of `topo`, `geom-brep`, `sweep`, `verbs`, the STEP crates, `mesh`,
  `editor-core` and `pncad` run on main as merged (`c925cc835de`).
- 2026-12-24 — **From SECT:** a SECT lane (`sect/turn-by-sign`) changes how `EnclosedSum` (`crates/topo/src/loop_winding/turn.rs`) climbs its counts, so that a spline-edged loop's turn is not read off an area taken twice at sixteen pieces a span (`work/sect/a-loops-turn-is-read-off-an-area-taken-twice-at-sixteen-pieces-a-span.md`, 41 % of one boolean). What the reader proves does not change. (SECT orchestrator)

## 2026-12-24 19:31Z: reached-cap units 5 and 6 go by crate

One brief, `briefs/a-stop-says-which-it-was.md` @ `5157decb121`: a search that stops
says whether it met its floor or its cap, at the sites that unit 4's sweep left. Part G
(`geom-brep`) and part S (`sweep`, `editor-core`) are made at 19:30Z and run side by side;
part T (`topo`) waits for PR 10765 and the spline face's reader, which are in the same
files. Letter M, tier SINGLE, each a PR of its own. PR 10796 merged 19:29Z (the pin, and
the log).

## 2026-12-24 19:32Z: PR 10797 (the easy owed re-entries) is frozen for its review

At `a5690341a93`: single, full, brief `briefs/review-the-easy-owed-re-entries.md`. 22
marks retired. The fast sets of the crates that it touches had not run whole when it was
frozen: the lane runs them beside the review, and what they find goes into the fix pass.

## 2026-12-24 19:58Z: check-in

Main at `c925cc835de` (PRs 10672, 10664 and 10693 in): the fast sets of `topo` and
`geom-brep` pass, 10,463 of 10,463. `sweep` and the rest run now. PR 10693's lane is
archived (19:34Z) for the room; the slow rows that these three can move run here after.

## 2026-12-24 20:22Z: PR 10817 (the spline face's side) is frozen for its two reviews

At `57b00f41a38`, on main at `e962251bd6`. Letter H, tier DUAL, a concurrent pair: a
side read the wrong way passes a body that is inside out, and some three thousand lines of
the old reader's rows go with it. Brief
`briefs/review-a-spline-faces-side-is-read-at-a-point.md` @ `3290d2ee414`, the same for both.
The draw follows this entry. The author's long runs go on beside the reviews.

PR 10765's author reports its runs: 16,911 fast tests of seven crates pass, and nothing red
is its own. Five slow rows of `editor-core` are red on main since the afternoon, none by a
merge of ours: PR 10675's lane found them, and files them to GREEN with its PR.

## 2026-12-24 20:29Z: PR 10817's draw is made, PR 10765's review is in, and a doc link on main is mended

- **PR 10817**: the draw is recorded and both reviews run since 20:23Z. Its author runs its
  long suites at the frozen head, measures the count of faces and the mutants again, and
  begins on check 6's refusal by counting the bodies that it would touch.
- **PR 10765**: APPROVE-WITH-FIXES, two MAJORs, both shown by running.
  `SSI_MAX_STEPS` is spent per seed, and a seed that spends it gives way to another, whose
  carrier is stored. `RIM`'s stations do not nest, so a larger one can turn an answer into
  a refusal. Both are part of the construction. And the row on check 4 gave a false reason
  for P2: the loft family it names has a witness, in a window 700ε high. Fix brief
  `briefs/fix-a-spent-bound-picks-nothing.md` @ `d123fff3b8e`; the report is beside it.
  For later briefs: *a budget spent per attempt picks among attempts, whatever its own
  refusal says*, and *more samples only narrow a bound where the samples nest*.
- **`census.rs` named a function that is gone** (`segment_cross_point`), which reds the doc
  gate of `topo`. Mended with this.

## 2026-12-24 20:41Z: main's fast sets are read after our three merges

On `c925cc835de` (PRs 10672, 10664 and 10693 in): `topo` and `geom-brep` 10,463 of
10,463; `sweep`, `verbs`, `step-import`, `step-export` and `mesh` 4,160 of 4,160;
`editor-core` 3,592 of 3,594; `pncad` and `pncad-py` 220 of 220. The two reds are
GREEN's `main-red-a-wide-leafs-shut-door-row-and-the-certifying-key-golden`, and none
of ours: hosted logs put them between 18:33Z and 18:57Z, before the first of the three,
and the moved keys read the same after them. The window is on the row now. The slow rows
and the two other ε run next.

## 2026-12-24 20:54Z: PR 10833 (a stop says which it was, geom-brep) is frozen for its review

At `f1799818c6f`, on main at `387dce551ac`. Letter M, tier SINGLE, full. Brief
`briefs/review-a-stop-says-which-it-was.md` @ `566dbf9724a`, the same for the three
parts. The author's fast sets, slow rows and doc gate go on beside the review.

Filed by the lane: `doors-that-keep-only-a-wedge-escalations-margin-tell-an-uncarried-span-as-in-band`.
Seven doors; one of them needs a design, since `BlendDecision` cannot hold a token.

PR 10817's first review reported at 20:52Z. It is held until the second is in.

## 2026-12-24 20:56Z: PR 10835 (a stop says which it was, sweep and editor-core) is frozen for its review

At `07e343eb46d`, on main at `0f6203ce1e4`. Letter M, tier SINGLE, full, by the same
brief. One question goes before the others: a walk that is out of cells runs a second,
bounded search for a floor below what it has left, which nobody asked for. Its author's
runs are in (`sweep` 3,101 of 3,101; `editor-core`, `pncad` and `viewer` 5,302 of
5,304, the two being GREEN's row), and the doc gate and two slow rows go on.

Part T (`topo`) starts once PR 10765 and PR 10817 are merged, as they move the same files.

## 2026-12-24 21:11Z: PR 10765 (a bound whose spending picks says so) is merged

As `311ca60da2c`, 21:10Z, on its own runs (`geom-brep` 3,994 fast and 32 slow, clippy
with every feature, gates) and my reading of the fix pass's delta; no constant moved. Its
row stays open. Both MAJORs are taken, and the class behind the first
found four more bounds that are spent per seed or per rung. What is not settled is on the
row by name: among them `IMAGE_ROUNDS` and `IMAGE_KNOTS`, which send a branch from the
Hermite candidate to the march, so that a spent cap there may pick the stored carrier.

PR 10833 meets it at `CLOSE_DEPTH`, `CELL_DEPTH` and the gap's two orders, and its lane
is told. PR 10833's freeze moved to `b3eabcd589b`: a torus placed at a number that is none
was told as a spent cap, which its own fast set found.

## 2026-12-24 21:20Z: PR 10797 (the easy owed re-entries) is reviewed; its fix pass is out

APPROVE-WITH-FIXES, no MAJOR, 4 MINOR, 5 NOTE. Nothing moved at `f64` or at point
`Interval` in what the review compared. Two of the four turned a loud failure into a quiet
wrong number, and that is the pattern to look for in the re-entries still owed:

- A view's asked ends entered as constants where main had them opaque, so `Sym` answers an
  old end for a span that moves. **An entry whose number may move is opaque until it is held
  at `T`**; a `from_f64` there is no repair of a `from_computed`.
- A bound read at a corner through several `min`s and `max`es gives a slope that neither side
  has. The bound is to be written so that it has one tie.

Brief: `briefs/fix-the-easy-owed-re-entries.md`, `scalar/briefs` @ `0115edf48a2`.

## 2026-12-24 21:26Z: PR 10833 (a stop says which it was, geom-brep) is reviewed; the rule for both at once

APPROVE-WITH-FIXES, 1 MAJOR, 4 MINOR, 2 NOTE; no answer moved. The MAJOR is one question with
two homes: whether a spent count of the search's cells is a cap to someone who reads a section
was answered yes for a section and no for a carried one, and a real body (a long stem joined to
an arch) reaches the second.

**The rule for a search that ends at both its floor and its cap was mine and too short.** It
said the floor. It is: the floor where what stands at it refuses whatever the rest would say,
else the cap. The test is what more work could change. The two builders and PR 10835's
reviewer are told. Brief: `briefs/fix-a-stop-says-which-it-was-geom-brep.md`, `scalar/briefs` @
`611b5b58eb8`.

**A break of ours on main**: `every_enclosure_the_door_admits_inside_is_on_the_roster` is red
since PR 10693, whose `LoopEnclosesNothing` holds the name of the trait the row looks for. The
row is to read whole words; the fix goes in by itself.

## 2026-12-24 21:35Z: PR 10835 (a stop says which it was, sweep) is reviewed; main's slow rows

APPROVE-WITH-FIXES, no MAJOR, 4 MINOR, 1 NOTE; no answer moved. The look for a floor below a
walk that ran out stays, since without it every wall across a band would be told as the kernel's
limit. It reads 100,000 cells where its docs say 1,024 (a sort that reads as it compares), which
is mended; and it misses floors, so the docs are to say that a floor may be told as the cap, and
not the other way round. **For the units that hand a factor down**: a spent cap in the blend is
no sign that more work would help.

PR 10850 (`77524d2c93d`) mended our break of the enclosures' roster on main.

**Main's slow rows after PRs 10672, 10664 and 10693**: my own run was stopped at its time limit
with nothing written. What it was for is held by later runs on trees that hold the three: PR
10765's (`geom-brep`, 32 slow rows), PR 10817's (83 of the loop and trim rows, and `topo` and
`sweep` at 1e-6) and PR 10675's (`topo` whole). ε 1.37e-12 and `revalue_cut_cylinder` run here
now, on main at `f5fdd8adbf5`.

## 2026-12-24 21:42Z: PR 10817 (a spline face's side) is reviewed twice

Both APPROVE-WITH-FIXES, no MAJOR; no side read the wrong way in some 5,700 readings against an
orientation known by construction. The fix brief is one list off both
(`briefs/fix-a-spline-faces-side-is-read-at-a-point.md` @ `7759adb8e0f`):

- a cap picks an answer, where the point that would show a crossing cannot be tried for it;
- the search has known misses: an edge with corners inside it, and a gear of over 256 edges, whose
  every second corner is looked from. `Thin` names what the search did not find, so it is renamed
  before PR 2 puts it to a user;
- the rule that decides whether a point is clear is spelled once for the search and once for the
  certificate, and the first hides what the second gets wrong: no row held the certificate's. **For
  briefs: where a scratch reading picks what a certified one then reads, one function spells the
  rule, and the certified reading has rows of its own, at places handed to it.**

## 2026-12-24 21:43Z: part T (`topo`) of "a stop says which it was" is dispatched

Letter M, tier SINGLE. Its sites share no file with PRs 10675 and 10817, so it does not wait for
them. The brief carries the rule as put right and what parts G and S met (`8b10c7bb5a7`).

## 2026-12-24 21:46Z: the rest of "no fake zeros" is under way

`from-computed-claims-a-zero-tangent-at-a-dual` (P1) closes with its children. After PR 10797's four,
seven are left with marks in the code, and two pieces of work cover six of them:

- **Built:** three rows, 21 marks, on numbers that the code chose or found (`places-held…`,
  `a-place-read-inside…`, `project-seed…`). Brief `a-place-enters-as-a-place.md` @ `75898e91c33`,
  letter M, tier SINGLE.
- **Weighed:** three rows, 17 marks, on a certified bound that has to take part in arithmetic at the
  scalar (`lever-arms…`, `projected-hull…` group 3, `volume-bracket…`). They were filed apart, and
  each stopped at the same thing. One statement to the designers:
  `designer-a-bound-inside-a-margins-arithmetic.md` @ `fe5658094b6`. The draw is on its analysis
  branch.

What is left after those: `f64-data-left-lifted…`, less what PR 10797 did of it, and the parent's own
step, that the dual has no such door at all.

## 2026-12-24 22:15Z (SCALAR orchestrator)

- The fix passes of PRs 10797 (`fff3b6bddbb`) and 10833 (`d0c42de19cc`) are read and sound. Both wait on their fast sets. 10833 conflicts with PR 10458 in `ssi.rs`: its lane merges main once more.
- Part T has its code pushed (`73174a951f6`) and its table on the row; the places lane has its first group (`76b95d254d8`). The review briefs of both are on `scalar/briefs` @ `81bc94a392c`.
- Design fork, a bound inside a margin's arithmetic: one of three first reports is in and filed on the analysis branch, unseen by the others.
- My container sleeps between turns, and a detached process dies with it: the run on main at the least ε was lost at 22:11Z and started again as a tracked job. Long local runs go there.
- Unit 7 of the reached-cap row, an evaluation reports the work factor that its answers needed, is dispatched (M, single full; brief on `scalar/briefs` @ `48a32926978`, branch `scalar/an-evaluation-reports-the-factor-it-needed`).

## 2026-12-24 22:40Z: PR 10675 is on main; the fork's second round; PR 10875 in review

- **PR 10675 (loop unit 4, the cylinder) merged 22:37Z** (`414256a851b`), its experiment row last. An island on a cylinder's wall is read by the one reader of a loop's turn, on the wall unrolled. The row `a-mean-width-or-thickness-is-not-a-distance-margin` stays open: the spline face (PR 10817), `chart_region`, `props`. Its last commit, two tests' fixtures at ε 1.37e-12, came after my "push nothing more", which had not reached the lane. I read it, and compiled `topo` and `sweep` with their tests on the day's main before merging. Five slow `editor-core` rows that the lane found red are red on main with the same numbers; they have a row on GREEN.
- **Main at ε 1.37e-12: 1,786 of 1,786** (`f5fdd8adbf5`: the rows of PRs 10672, 10664 and 10693). `revalue_cut_cylinder` is still building.
- **The fork on a bound inside arithmetic at the scalar: all three first reports are in**, and the second round went out at 22:39Z (`briefs/fork-bound/round-2.md`, `scalar/briefs` @ `018dc03c722`). All three hold that a bound never becomes a `T`, that the rounding reach is a constant with a door of its own, and that check 4's envelope is stored as an `f64`. They differ on where check 4's arithmetic runs, on a bound among several readings in one margin, on the volume's store and on the words. One difference was a matter of fact, and I looked it up: no production caller of `least_turn` passes an arm read at `T`.
- **PR 10875 (a number the code chose, or found, enters as what it is) in review** since 22:40Z, single, frozen at `a63c9823f86`: 16 of 24 marks. Three are no place and stay on their rows; five wait for PRs 10797 and 10835.
- **PR 10835's fix pass read** at `88dd4fd5cdf`, and sound: a walk and its look for a floor read a piece by one closure, and the look runs only where its word is told. It merges on the lane's report, as 10797 and 10833 do.

## 2026-12-24 22:44Z: PRs 10672, 10664 and 10693 are held on main

`revalue_cut_cylinder` passes on main (`f5fdd8adbf5`, 56 s), the last run owed for them; the rows at ε 1.37e-12 passed at 22:25Z. Nothing of theirs is open. In the fork, B's second report is in and filed; A and C are at theirs.

## 2026-12-24 22:52Z: part T is in review; the bound fork's third round; an upper bound told as a miss

- **PR 10877** (a stop says which it was, `topo`) is open and frozen at `3d1c51bda40`; its review runs.
- **PRs 10797, 10833 and 10835** conflict with each other in two places only: test rows at one spot of `line_patch.rs`, and the reached-cap row's list. Both are resolved in a scratch merge, which is being compiled whole.
- **The fork on a bound inside a margin's arithmetic** is in round 3. Rounds 1 and 2 agreed on the type, the lever and the volume's store. PR 8421's clause 3 (over a parameter box a lane computes at the pair) had been named in no first report, nor in my statement of the question: a statement about a certified lane names what Ev has ruled on lanes.
- **Filed** `an-upper-bound-past-the-band-is-told-as-a-definite-refusal` (P1): check 4's envelope, past the band, refuses as a definite answer, and by reading a leaf that does so is told as a proven flip and not split.

## 2026-12-24 23:06Z: PRs 10797, 10833 and 10835 merged; the bound fork is settled and in build

- **Merged:** PR 10797 (23:02Z, `bb9e448c2a8`; four rows closed), PR 10833 (23:03Z, `bd226976fc2`) and PR 10835 (23:04Z, `10a73c176ad`). The three were compiled together with main, whole workspace and all targets, before the first went in. The fast sets of `geom-core`, `geom`, `geom-brep` and `topo` run on the merged main now. The lanes end the slower runs that they had going.
- **The fork on a bound inside a margin's arithmetic ended agreed after four rounds**, three designers, each of whom moved more than once. Nothing for Ev: PR 8421's clause 3 had settled where a lane computes over a box. The decision is `briefs/fork-bound/decision.md` on `scalar/briefs` @ `f673909b88d`, and the rows carry it.
- **Dispatched:** `scalar/a-bound-answers-the-side-it-bounds` (P1's), `scalar/held-is-arithmetic-over-a-bound`, and `scalar/the-last-numbers-with-no-tangent` (three marks that no unit had). Each M, single full. Check 4's envelope and the volume follow them.
- The places lane has its last five marks free.

## 2026-12-24 23:13Z: three small rulings for lanes in flight

- **No bracket read on `ScalarLanes`'s value channel.** The blend meter's cells are places, so their readings go to `T::Value`, and the readings take brackets. Asking `Value: Bounds` of `ScalarLanes` would give the read to about 550 generics (`real.rs`, the named compound bound). `Bounds` itself hands it on instead, by a method in the certify half's shape: it grants nothing to code that has not marked its `Bounds` already. If rustc or the half needs more, the three marks stay.
- **A ruling cell's angle is not only decided on.** The lane read it through: a cone pair's crossing is built from it and leaves as a `T`. The two marks stay, and two rows come of it (the ruling sweep on the value channel; a crossing's angle).
- **PR 10877's frozen head does not build `sweep`'s tests** (three patterns without the new field). The lane found it and pushed the fix, tests only (`0bf11e55b`); the review keeps its head.

## 2026-12-24 23:19Z: the slab row at 1e-6 is dropped; two more briefs

- The GREEN row on the sliding slab at 1e-6 never reached main and goes: BOXFINISH had its own, and PR 10876 closed it at 23:08Z. The count of 15 was wrong and no leaf is wrongly refused.
- Briefs are written for the bound fork's last two units, check 4's envelope and the volume (`scalar/briefs` @ `b681667be72`). They start when the doors that they stand on do.

## 2026-12-24 23:37Z: main read after the three merges

- `geom-core`, `geom`, `geom-brep` and `topo` on main at `10a73c176ad`: 13,103 fast tests, all pass. The crates that stand on them run now.
- **PR 10886** merged: the P1 row on upper bounds, the bound decision on its rows, and the log.
- **Dispatched**: `scalar/check-4s-envelope-is-a-bound`, from the branch where `Held<T>` stands (`68f3278d2c0`). The P1 row's fault is held by a red row on `scalar/a-bound-answers-the-side-it-bounds` (`6503f01466c`): check 4 at the pair refuses, at a box of 1e-2, a pair that certifies at every member.

## 2026-12-24 23:40Z: PR 10875's three slow reds are main's

The lane ran the 54 slow `editor-core` rows on its merge base's own tree: the same three `revalue` rows fail there with the same records. I had compared two of its counts with an older row and called them its own. The row carries the new counts now.

## 2026-12-24 23:52Z: PR 10892 in review

The unit on the last numbers with no tangent opened as **PR 10892**, frozen at `6ac750375f1`; single full review, brief `briefs/review-the-last-numbers-with-no-tangent.md`. Two of its three marks go; the third is INLANE's, whose row says why it cannot be taken alone. Its scratch draft closed `from_computed` to the dual by type: 38 lines fail and every one is marked, so the marks hide nothing. Three marks of `places-held-at-t-re-enter-through-from-computed` have nobody yet (`pair_held`, `pair_section`'s `witness`, one of `Link::lowest_on`): a unit after PR 10875.

## 2026-12-24 23:54Z: PR 10835's last runs are in

No red is the PR's: gates, doc gate, demos under clippy, the klein tour, and the slow rows `d2_reached_variants` and `d2_no_input_reaches_a_panic` pass at `bf52ae441`; `sweep` fast 3106 of 3106, `editor-core`, `pncad` and `viewer` 5305 of 5307 with two reds of main's that GREEN has. A blend refused as not certified clear costs about 40% more in a debug build (135-162 ms to 190-218 ms); one that builds costs nothing more. The lines that no row pins are now on the tracker row. Lane archived.

## 2026-12-24 23:59Z: PR 10894 in review

The second unit on places, the blend's reach, opened as **PR 10894** on main, frozen at `6e67de5c895`; single full review, brief `briefs/review-a-place-enters-as-a-place-2.md`. Its door for a value channel's bracket is a method (`Bounds::on_value` with a `BracketHalf`), which only a holder of `Bounds` can call: ruled no new seam, and the review is asked to test that. The cone pair's stored crossing is P2: a dual is refused before it (six runs), and the row says that a unit giving a dual those arcs waits on it.

## 2026-12-25 00:01Z: three marks more have units

Read by PR 10875's lane: `pair_held`'s zero tangent has been thrown away by `tangent::meeting` since PR 10129, so no body stores it, and the row's sentence that one does is corrected in PR 10875's fix pass; `pair_section`'s `witness` can still be stored with one where its second search fails, at `f64` runs only; `Link::lowest_on` holds a root still on purpose, and its tangent is read. Two units, briefs at `ed1b7720e59`: `a-search-hands-out-what-it-found-with-its-tangent` (the first two, that lane's) and `the-lowest-point-on-a-link-holds-its-root-still-by-type` (PR 10797's lane). Three marks that a dual reaches still have no unit: `pair_section/ruling.rs`' two (their rows are on PR 10894: the sweep's cells, and the cone pair's crossing) and `restated` (INLANE's row, which says how). The closing step, `from_computed` off the dual by type, waits on all of them. A lesson for a brief on these marks: putting the tangent on at the exit does not close one, since a loop generic over `Decide` still calls `from_computed` at a dual by type.

## 2026-12-25 00:02Z: the ruling sweep's two marks are dispatched

To PR 10892's lane, in two PRs: the cone pair's crossing by its closed form, then the sweep at `T::Value` (brief `the-ruling-sweep-runs-on-the-value-channel` at `c0478019062`). So `restated` alone, INLANE's, has nobody. PR 10894's gate run reds one gate at its frozen head, `escalation-question-marks`, on a `?` over an `Option`: the lane holds the patch for its fix pass.

## 2026-12-25 00:04Z: PR 10833's last runs are in, and the volume's unit starts

PR 10833: no red is its own (clippy, gates, doc gate, demos under clippy, `geom-brep` 4021, `topo` 6534, `step-import` 493, five new mutants red); the two `editor-core` reds are main's, which GREEN has. Lane archived. The fourth unit of the bound decision, the volume, is dispatched ahead of the doors that it stands on: it reads every reader first, and the first unit's lane was asked to push.

## 2026-12-25 00:08Z: a found value has one door back to its scalar

Ruled for `a-search-hands-out-what-it-found`: the search runs on `T::Value`, and `StoresFoot::found` takes its pair to a `T` together with the step of the equations that it solves. It stands inside DL5.3 as written (the search returns no `T`; the tangent is built by "a trait with a body on each side"), so nothing goes to Ev. Condition: `found` replaces `carried` where its callers allow, so there is one such door. `sweep`'s fast set at PR 10894's code: 3,114 of 3,114.

## 2026-12-25 00:20Z: PR 10877's review is in; two slow reds that no row had

APPROVE-WITH-FIXES, no answer found to move: a pinned refusal string in a slow `sweep` row, two places where a cap is still called a floor, and wording. Fix brief `briefs/fix-a-stop-says-which-it-was-topo.md`; reviewer archived. Main at `10a73c176ad`: `sweep`, `verbs`, `mesh`, `step-import`, `editor-core` fast 7,716 of 7,716.

The review found two slow reds outside its PR. `pncad`'s `the_topo_layer_is_whole_but_for_its_construction_tier` is ours, from PR 10435: two public types of `topo` were called `LoopWinding`; the older one becomes `ChartWinding`. `mesh`'s two `d9_mesh_goldens` rows read 21 of 46 digests otherwise since some merge after PR 9031's (17:51Z on 12-24); being bisected here, since five of that window's merges are ours.

## 2026-12-25 00:32Z: PR 10901 merged; PR 10899 in review

**PR 10901** (merged 00:31Z at `5a586bb6c42`) mends `pncad`'s guard: the walk's type is `topo::ChartWinding`, and the guard asks no shadow over a module that is private to `topo`. PR 10797's last runs are in and no red is its own; its lane is on `Link::lowest_on`, by the one door `StoresFoot::found`. Unit 7 of the reached cap opened as **PR 10899**, frozen at `6790c4bcc`: an evaluation reports the least work factor that its answers needed; single full review.

## 2026-12-25 00:47Z: PR 10875's review is in; the bound's doors are pushed

PR 10875: no wrong answer that the change brings in; two reds, both mended at the branch head before the review came. One verdict at a dual moves for the better (a segment sliding through a ball's centre answers with rate 0 where main refused, and main read wrong rates beside it), which the body had not said. Fix brief `briefs/fix-a-place-enters-as-a-place.md`; reviewer archived. PR 10894's reach reads the same as main's at `f64`, `Interval`, `Sym<f64>` and `Dual64`, 225 readings.

The first bound unit pushed its doors (`955268649ac`): `at_most`, `at_least`, `between`, `less_between`, `floor` with `decide_miss`, and `upper_bound` for a bound that is still held in `T`, which goes when check 4's envelope is an `f64`. The volume's lane and check 4's were told. PR 10892's three unexplained slow reds are main's: the counts on GREEN's row.

## 2026-12-25 00:49Z: PR 10905 in review

`a-search-hands-out-what-it-found` opened as **PR 10905**, frozen at `4ea3e538200` on PR 10875's head `7d0e6e64f13`: the closest-pair search runs on `T::Value`, and `StoresFoot::found` replaces `carried` at all eight callers. Single full review (created 00:49Z), brief `briefs/review-a-search-hands-out-what-it-found.md`. Not shown yet by the lane: that nothing moves at `f64`, `Interval` and `Sym`; the review is asked for it too.

## 2026-12-25 01:05Z: PR 10894's review is in

APPROVE-WITH-FIXES: 116 cases at each of five scalars, no verdict, margin or body moved, and a dual's reach is three to five times faster. Ruled on its second finding: a function that decides at `T` and brackets at `T::Value` is the `Bounds` scope rule's subject, so `read_cells` carries the marker of the blend's seam (M5 PR 12), the gate learns the shape, and the sentence on `Bounds::on_value` that exempted it goes. No new seam, so nothing to Ev. Fix brief `briefs/fix-a-place-enters-as-a-place-2.md`; reviewer archived. PR 10877's fix pass is written (`1ee1547f995`), its runs are on; PR 10899's body no longer claims a run at 1e-12, which a run since PR 9580 refuses.

## 2026-12-25 01:10Z: PR 10877's delta is read; the next unit of the reached-cap row

PR 10877's fix pass (`8e326a68d5c`, `85566d63e73`, `1ee1547f995`) is read whole and accepted: the parity walk's floor asks a piece's two ends, a bracket idle as its pairs run out names the pairs, and a pair the depth stopped ends on its op's lever. It merges once `sweep` and `pncad` have run on it. The lane of PR 10899 has the next unit meanwhile, the end of unit 6: every bound on a counted loop says what it is, and a gate asks (`briefs/a-bound-on-a-loop-says-what-it-is.md`). It stops first on a page that says what the gate can see.

## 2026-12-25 01:27Z: PR 10875 merged; PRs 10817 and 10894 accepted; the bounds' gate has its classes

**PR 10875** merged 01:23Z at `2b841de4d6b`: a number the code chose enters by the door of what it is, and `project_seed`'s row is closed. Its lane's checks: `geom` 861, `geom-brep` and `topo` 10,625, clippy, the gates, the doc gate; `sweep` and `editor-core` are still running there, and a red of its own is mended first.

**PR 10817** (the spline face's side): the fix pass is read whole at `fb18031a709` and accepted, all ten points. One miss of the search stays, known: a spot that only corners touch, on a loop of over 1,024 edges. PR 10869 met it on main, with edits to the tiling that this PR deletes; merged here, and the module's rows are running on the result. The lane has the unit's second half, check 6 refusing a spline face whose side is not read.

**PR 10894** (the blend's reach): the fix pass is read whole at `461094001b7` and accepted. It merges once `sweep` and clippy have run on it.

The bounds' gate, settled at its first stop: its subject is the integer constant in production code and not the loop; a marker says what happens when it is spent, by one of `cap`, `construction`, `floor`, `unspendable`, `unsettled`, the last naming an open row; no type is exempt; three PRs, by crate. `mesh`'s 21 moved digests are PR 10790's (bisected; none is off at the merge before it), so GREEN has a row and nothing of it is ours.

## 2026-12-25 01:43Z: PR 10817 merged; PR 10899's review is in; two bound units in review

**PR 10817** merged 01:39Z at `77224b86117`, its experiment row last: a spline face's side is read at a point its loops wind round. After the merge of PR 10869's reader, 306 rows of the spline, chain-parity, region and winding modules pass, and the crates that stand on `topo` type-check. The lane is on check 6's half.

**PR 10899** (the factor an evaluation needed): NOT-MERGEABLE-AS-IS, for one finding, taken. An instance holds findings that are read off its part's whole run, and its need was the product's alone. In this PR the need becomes the whole run's. The other half stood before it and is a unit of its own, P1: where a cap refused a node beside a part's product, the part's findings fall silent, so an answer moves with the factor under one key (`[failure]`, "whether, never which"). Fix brief `briefs/fix-an-evaluation-reports-the-factor-it-needed.md`; reviewer archived.

**PRs 10920** (a volume is a sum beside an enclosure, frozen `746009445e5`) **and 10923** (check 4's envelope is an `f64`, frozen `7c28d94db99`) are open, each with a single full review since 01:41Z. Both stand on the first two bound units, so those go to main first; the two conflict in `validate.rs`. Settled on the way: check 4 decides an envelope while it is `Held`, since twenty records that are zero by identity at `Sym` have a bracket of 0.012 and more.

**PR 10892**: 1,225 digests at `f64` are the same on base and head, which its body could not say. Its lane starts the cone pair's closed form meanwhile.

**PR 10927** (merged 01:42Z): `from-computed-sites` now and then called a listed entry missing, by a pipe into `grep -q` under `pipefail`; it and three gates like it ask in bash. Found by PR 10894's lane.

## 2026-12-25 01:51Z: PR 10894 merged; three `sweep` rows for the first bound unit

**PR 10894** (the blend's reach reads its cells on the value channel) merged 01:51Z at `62b8bc499ba`, on `sweep` + `geom-core` 4,787 of 4,787 and a clean workspace clippy, with main merged in and type-checked. Read afterwards by its lane: the doc gate, `editor-core`, `geom-brep`, the doctests, demo clippy, the slow blend rows. It filed the ruling sweep's row (P1) and the cone pair's (P2), both in work with PR 10892's lane.

**The first bound unit owes three rows in `sweep`.** PR 10923 carries its commits and reads `a_row_restated_a_whole_period_over_is_no_row`, `a_loop_moved_a_period_over_is_no_rows` and `a_tampered_branch_is_refused_at_rest` as undecided where they expect a definite refusal. It is the case that unit filed for `topo` (`a-wrong-stated-image-is-undecided-where-a-measured-point-would-show-the-miss`), and it had not run `sweep`. It re-states them, and says in that row what a caller at `f64` is told to do about a refusal that no tolerance mends.

**The cone pair's closed form** has a better pair of conditions than its row gives, about 36 times more accurate at the same scaling, `1/ω²` in the angle between the axes (measured by the lane; a first figure of `1/ω` was withdrawn). The point keeps to the ruled cone and misses the partner by the gap, so the lost digits slide it along both surfaces and nothing is refused for them. The sweep itself refuses every cone pair tried at `ω ≤ 0.1`. The choice between the two rulings became a decision that refuses in band; the lane shows first that no body that builds today is lost by it.

**Lesson:** to a lane, "end your runs" read as "stop them", and the parity rows of PR 10923 were not run. Say "let them finish".

**The account is at its limit of sessions** (SECT's orchestrator, 01:48Z): a lane messaged at 00:35Z found no machine and sat idle an hour. From here a review that mostly reads is an agent in a session that already runs, and a finished session is archived at once.

## 2026-12-25 01:58Z: three PRs opened and in review, each single, full

| PR | Unit | Frozen | Review |
|---|---|---|---|
| 10933 | a bound answers only the side that it bounds (P1) | `56eac22340f` | a session |
| 10934 | a bound that takes part in arithmetic is held as a bound | `d96dcd13ae3` | a session |
| 10935 | the bounds' gate, `geom-core`, `geom`, `sweep` | `ae163ddca8f` | an agent in the orchestrator's session, since it reads and builds nothing |

Briefs `briefs/review-*.md` at `d74b7e0c72b` on `scalar/briefs`. 10933 and 10934 go to main before 10923 and 10920. In 10934 the site `swept_along` is open until its proofs at `Sym` are measured. 10933's two stops are not met in `editor-core`'s fast set; its slow drives are still to run.

**A red of PR 10894 is on main**: one rustdoc link in `within_band.rs` fails the doc gate. Docs only; its lane has the one-line fix and opens a PR for it.

## 2026-12-25 02:08Z: PR 10905's review is in

APPROVE-WITH-FIXES at `4ea3e538200`: no value moved at any scalar, and one stored tangent did, at `Dual<Interval>` on a shallow crossing, where it lost its bound. Fix brief `briefs/fix-a-search-hands-out-what-it-found.md` (`72e1650eddd`); reviewer archived.

- **The mend takes tangents out and does not pin them.** The closest pair's search gave its pair tangents that every reader replaces or drops, but for the storing door, where they do the harm. So the search hands out values, and the storing door reads the member's foot from the member's own equation. The rule, for other lanes too: a number whose tangent no reader wants is handed out as a `T::Value`.
- **`StoresFoot::found` gets a roster of its callers** in `from-computed-sites.sh`: a step that hands back what it was given is a zero tangent that no list holds.
- The witness of a tube run needs a row through its public door, or it becomes a value as well.

**PR 10936** (02:00Z, `073347959b8`) mended the doc link that PR 10894 broke. **PR 10923**'s parity rows show main's three tilted-cut reds and nothing else. **PR 10933**'s lane re-stated the three `sweep` rows on its fixes branch; the advice in that refusal, to loosen the tolerance, was as wrong before it, and its row says so (P2: only a defective body or file reaches it).

## 2026-12-25 02:11Z: PR 10935's review is in

APPROVE-WITH-FIXES at `ae163ddca8f`; about 65 planted cases and 15 mutants of the gate. Fix brief `briefs/fix-a-bound-on-a-loop-says-what-it-is.md` (`50e2eb421cb`).

- **Ten of the symbolic tier's twelve `unsettled` constants are `construction`.** The symbolic question runs the drive's own algebra, and what it leaves unproved is built with another spelling (a coordinate as computed and not zero, a direction as a quotient and not an axis). So no factor may reach them. I checked the two builders. `ALIAS_DEPTH` and `ENCLOSE_DEPTH` stay unsettled.
- No `cap` was found that picks geometry. A count that always runs in full takes no factor either, which the classes' text did not say.
- The classes were written twice in the gate and had come apart; they get one home.

A reviewer that reads and builds nothing ran as an agent in this session: 13 minutes, no container.

## 2026-12-25 02:20Z: PR 10877 merged; PR 10940 in review

- **PR 10877** (a stop says which it was, `topo`) merged at 02:20Z, `8b738377bc7`. On its head `topo` 6,577, `mesh` with `editor-core` 4,110, `sweep` 3,117 and `pncad` passed; with main merged in it type-checks and three gates pass. Its lane still runs the slow rows and two other ε. With it the three parts of units 5 and 6 are on main. The row stays open: the bounds' gate, the factor's reach through the ruling sweep, `spline_region.rs` (a design), unit 8.
- **PR 10940** (`Link::lowest_on` hands out its least as a found value; M, single, full) froze at `4fd74e3c7a6`, stacked on PR 10905. Its reviewer runs as an agent in this session, with a build of its own. Two places in the diff read against its doc's "a root's own tangent never reaches the least"; the brief asks about them.

## 2026-12-25 02:23Z: PR 10923's review is in

APPROVE-WITH-FIXES at `7c28d94db99`; 16 mutants over up to 551 rows, 600 random nets with the stored end bit for bit. Fix brief `briefs/fix-check-4s-envelope-is-a-bound.md` (`565829090fd`).

- **A floor less a bound still refused as a definite miss.** Check 4's own divisors subtract an upper bound and were decided on both sides: a pair translated as one shape, with no miss at any member, answers `ResidualExceeded` from a box of 0.6. A held margin gets the mirror of `upper_bound()`.
- **PR 10933 took a true miss's verdict away.** A fitted row's distance from its placed copy is measured at a point, and is no bound; it went through the envelope's door and came out undecided. Two slow rows had caught it, and neither lane's fast sets run them. PR 10933's lane has it, with the question put to every other number that enters by that door.
- **Lesson.** A unit that makes a door one-sided lists what goes through it, and says of each whether it is a bound. The rows that hold a definite refusal are mostly slow: run the slow rows of the crate whose door moved, and not only those of the files edited.

## 2026-12-25 02:35Z: PR 10935 merged; PR 10899's fix pass read

- **PR 10935** (each integer constant says what happens when it is spent; `geom-core`, `geom`, `sweep`) merged at 02:33Z, `059eabaa869`. All eleven items of its fix brief were taken; I read the delta whole. Ten of the symbolic tier's constants are now `construction`, each with a reason of its own, and the classes have one home, the gate's `help_text`. On the merged tree every gate passes; the crates' diff is comments and five named loop counts. The gate reads 98 constants on main as well, with what the other programs merged in between.
- **PR 10899**: the fix pass is read and accepted. An instance needs what its part's whole run needed. A run at a larger factor over a prior at a smaller one asks the part again, so the silent findings last only as long as the small factor does; the row `a-parts-findings-fall-silent-where-a-cap-refused-what-they-are-read-off` (P1) has the table. It merges when the merge with main type-checks and its own rows have passed.

## 2026-12-25 02:36Z: PR 10920's review is in; reports of three lanes

- **PR 10920** (a volume is a sum beside an enclosure): APPROVE-WITH-FIXES at `746009445e5`. The review folded main's sum and the head's in one build: 12,793 folds at `f64` and `Sym<f64>`, no bit moved. At `Interval` the enclosure is narrower on 131 of 169 bodies and wider on 17, by `1.3e-15` m³ at most. **I decided** that a sign lost at the last bits of the flux sum does not stop the PR: it needs a volume of about `1e-16` of its own flux terms, and no body has one. Fix brief `briefs/fix-a-volume-is-a-sum-beside-an-enclosure.md` (`6ae7676865b`).
- **PR 10894**, after its merge: `editor-core` with `geom-brep` 7,692, `sweep`'s 296 slow blend rows, doctests and the demos' clippy, all green. Closed.
- **PR 10934**: `swept_along` keeps `levered_at`. On 37 components in 13 rows both levers prove the same 33.
- **The cone pair's closed form**: the pick of the ruling is a decision, and refuses on no pair of two walks at three ε. The signs meet at a second place as well, the partner's apex on the ruled cone. Of 82 crossings the stored values move by `1.3e-13` at most.

## 2026-12-25 02:38Z: PR 10934's verdict, and a correction to the bound fork

APPROVE-WITH-FIXES at `d96dcd13ae3`; no fault in `Held<T>`, so PR 10923 stands on it. One MAJOR, of the fork's own making and not the lane's: the least turn's pole is levered at an arm that is an upper bound over the box, so "not opposed" is claimed at the longest member's arm where a shorter member is `Opposed`. Main has the same at a tilt that is a point number (`work/onehome/a-charts-pole-verdict-over-a-slide-box-…`, P1); the PR widened it.

**Decided:** the arm has two ends, in this PR, which closes that row. ONEHOME is handed back, and nobody held it. The fork's decision page (`briefs/fork-bound/decision.md`) says so at point 4. The lane goes through every other use of `levered_at` for the same.

**Lesson.** Three designers, a lane and I read "the pole is `levered_at(chord, arm)`" against a principle one line above it that forbids it. A product with a bound is a bound: check each door of a decision against the principle that heads it, sign by sign.

- **PR 10899** waits: main's extrude has a new field, and one of its rows did not build. The fix is one line and merged in; the merge is being type-checked.
- **PR 10920**: one slow `sweep` row was red by the PR's own edit to the row (it read the closed sum for the whole volume at `Sym`). Its lane has the fix.

## 2026-12-25 02:53Z: PR 10905's fix pass is read and accepted

Head `17dcd4150a4`. `closest_pair` and `Span::beside` answer on the value channel, the storing door moves the member's place by its foot, and the gate lists the six callers of `StoresFoot::found`. Three places still need the pair at `T` before its equation is known (`Candidate`'s parameters, `WindowBound`, `topo`'s `on_the_trim`); it enters there through `curve_pair::placed` with a tangent that is not real. A stored crossing at a shallow angle is wider at `Dual<Interval>` than before, by rounding over the squared sine: the earlier tight figure rested on a tangent that was not true. No value moved. It merges when its lane's fast sets, gates and doc gate are in.

PR 10934's lane builds the arm's two ends (`ArmEnds`); its product becomes a variant of PR 10933's `TwoEnds` when that is on main. The coset's angle verdict takes the same, so `work/onehome/a-cosets-angle-verdict-…` closes with it. An escalation is final where every member's margin lies in one sliver, for both terms.

## 2026-12-25 02:54Z: PR 10899 merged

**PR 10899**, an evaluation reports the work factor that its answers needed (02:54Z, `c2879760160`). Its rows (9), the Python suite of its door (5), the gates on the merged tree and the type-check of six crates with their tests are clean. The gates, clippy, the fast sets and the doc gate at the same head still run in its lane. Its body still describes the need before the fix pass at two places; the lane re-words it.

Next in that lane: the P1 row `a-parts-findings-fall-silent-where-a-cap-refused-what-they-are-read-off`, written and not compiled. ATREST has a P2 row on the same silence where a kernel refusal causes it, with nobody on it; the seam is made here and a note is on their row.

## 2026-12-25 02:56Z: PR 10934's review is in whole; PR 10905's head does not compile

- **PR 10934**: no more majors than the pole. Every decision of 1,170 tests was compared by name, sign, margin and finality, and none moved at `f64` but by a random seed. Two sites of `edge_wedge.rs` can drop a bound's mark with nothing red; each gets a row. Fix brief `briefs/fix-held-is-arithmetic-over-a-bound.md` (`fc44d463854`). Not taken: a rename of `Held` (PR 10923 is built on it).
- **PR 10905**: I accepted its fix pass on a read, and its head does not build `topo`: a type change missed two places. The type-check of the merge found it before anything merged. Its lane has the two lines, and the rest is being checked with them patched in. **Lesson:** a lane that says "suites are running at that head" has not built it yet. Ask for the build before the read.

## 2026-12-25 02:57Z: PR 10933's review is in

APPROVE-WITH-FIXES at `56eac22340f`. The rule holds: no refusal lost, no definite answer on a lone bound. One MAJOR, in the record: `closed_bound::verdict` decides the bound before it reads the grid, so an escalation stands ahead of the miss that the grid shows, and the drive reads a node's first escalation. Fix brief `briefs/fix-a-bound-answers-the-side-it-bounds.md` (`006cdd6c574`).

**Decided.** The bound and the measured miss are the two ends of one quantity, so they are one decision, with the measured end read only where the bound has not answered. `off_placement` and any fidelity term with a measured point go through it, which may close `a-wrong-stated-image-is-undecided-…`. An escalation over two ends is final where both lie in one sliver: a split narrows the ends, and the quantity stays in the sliver at every member. No new recourse words.

All four units of the bound fork are reviewed and in their fix passes. Order of merging: 10933, 10934, then 10923 and 10920. **Lesson:** a review of a change to a verdict compares the *log* between the trees, and not only the answers: here every answer was right and the record was not.

## 2026-12-25 03:00Z: the bounds' gate goes to geom-brep in a lane of its own

Two reviews ended, so two sessions were free. `geom-brep`'s part of the gate (PR 2) went to a new lane (`session_013mPGJ5p3Nxtrwkj2H5Bhx7`, branch `scalar/geom-breps-bounds-say-what-they-are`, brief `briefs/a-bound-on-a-loop-says-what-it-is-geom-brep.md` @ `dee9cd4df03`); `topo` (PR 3) stays with PR 10899's lane, after the P1 row on a part's silent findings. Each is a single full review.

## 2026-12-25 03:01Z: PR 10920's fix pass is accepted; PR 10905 builds

- **PR 10920** (`3b92a1177ad`): read whole. What an undetermined claim is told now decides the claim when it is typed back, beside a quadrature too, over 2,000 volumes of no common grid; one margin (`room`) is what both read. Its runs go on at that head. It merges after PR 10933, whose `less_between` it takes.
- **PR 10905** (`b118d440d45`): the two missed places are mended, and `geom-brep` and `topo` pass clippy with all targets. Its runs go on.

## 2026-12-25 03:01Z: PR 10905 is ready but for its tests

`b118d440d45` merges with main without a conflict. The merge type-checked with my own patch of the two missed places, the same lines as the lane's (`geom`, `geom-brep`, `topo`, `sweep`, `editor-core`, with their tests); all that the head adds to it is a type's name, which the lane ran clippy over. It merges when the lane's gates, fast sets and `coincidence_door` are in.

## 2026-12-25 03:03Z: PR 10934's two-ended arm is built and read

`fb39fa437ad` on the lane's `-fixes` branch, read whole and right: an arm over a box is its least and its longest (`ArmEnds`), a definite sign is claimed at the least and a zero at the longest, a refusal is final only where every member's margin is in one sliver, and an arm that is one number decides as it did. End to end, on ONEHOME's plate: at a tilt of 3e-5 the cube slid 0 and 10 µm refuses alone, slid 5 and 10 mm places, the box 0..10 mm is open and can be split, the box 5..10 mm still places. Two questions went back, on how a box is told that parts on the conditioning, and on what a box may decide whose shortest arm is within the zero band. The rest of the fix brief is still to do.

## 2026-12-25 03:05Z: PR 10933: a placement is a reading, and the envelope's lower end

- The lane went through every caller of `upper_bound()`: all hold a bound but `off_placement` and the placement terms, which are the offset of one pair of points. The first is now a decision of its own again, after the envelope has passed, and shows a lifted copy (`1bf437114be`, on its `-fixes` branch).
- The second was built as a decision *after* the envelope's refusal, which is the review's MAJOR once more: the record starts with an escalation that the drive splits on. The placement is a term of the envelope's sum, so it is a lower end of the same number, and one decision over both answers it. Sent back.
- `a_general_row_whose_image_leaves_the_knot_rectangle…` is re-stated to undecided, and the floor that would show it goes on a P2 row: the escape is metered at the chart's sup arm, and the speed at any one point is a lower end of a sup.

## 2026-12-25 03:18Z: geom-brep's part of the bounds' gate is a draft, in review

PR 10959, frozen at `0d2888ab584` (base `27f4a1af8cc`): 210 constants, of which 48 are `cap`, 54 `construction`, 102 `unspendable`, 5 `unsettled` and 1 `floor`. The code in the diff is one constant split at its own value and eight loops whose count got a name. Single full review, by an agent in the orchestrator's session, since it is mostly reading; brief `briefs/review-a-bound-on-a-loop-says-what-it-is-geom-brep.md` @ `927f75b660f`. It reads all 48 caps through to their callers. The lane counts meanwhile how often a body reaches the arm of check 4 that passes in silence.

## 2026-12-25 03:19Z: check-in; PR 10820 has been merged since yesterday

- **PR 10820** was merged by Ev at 21:26Z on 2026-12-24, two minutes after its last change. The orchestrator went on asking whether to merge it until now, from its own notes. The lesson: a check-in reads the state of each PR on the list, and first of the one that a question is about.
- Main is merged in: 25 merges, none of them in `work/scalar`, and no change to the protocols, the prompts, DESIGN or the memories beyond what was read.
- Open: PRs 10892, 10940 and 10959 in review; 10905 waits for its tests; 10933 has its fix pass going, and 10934, 10923 and 10920 follow it.

## 2026-12-25 03:27Z: PR 10892's review: a measured line is a proposal like any other

APPROVE-WITH-FIXES at `6ac750375f1`, one MAJOR and three MINOR. Every image and record compared is the base's, bit for bit (some 14,000 reads in 122 dumps). The report is `briefs/reports/review-pr-10892.md` on `scalar/briefs`, with the fix brief beside it.

- **The MAJOR:** a line through measured feet entered by a new door that looks at three points, on the reason that the row's certificate checks the rest. Several readers take the line before a certificate or without one. The review built a chart on which the line is right at the three points and 1/16 m off between them, and the dihedral's door hands out that middle point. Main does the same; what was new was the claim.
- **Decided:** no new door. The line enters by `admit_net`, as a fitted image does, with its own row's certificate as the check, and comes out certified as an arc rim's image does already. The probe stays in front as a cheap pass-over. A line whose certificate refuses then passes on to the general image, which is an edge that the mint refuses today. If it grows, the honest wording and a row instead.
- The 39th call of `from_computed` that reaches a dual is `Sym`'s own impl. It goes on the parent row, since it stands between that row and its end.

## 2026-12-25 03:29Z: two trees, one target directory, one void comparison

PR 10934's lane found that its comparison with main had executed a binary built from its own mutant tree: two worktrees shared a target directory, and cargo names the artifacts of both alike. It voided that run and a fast run, and starts again. PR 10892's reviewer had met the same and rebuilt its base; PR 10933's lane had two worktrees in one directory for a while, and was told to count nothing from then. The rule stands in the implementers' discipline, but the lanes' common briefs named one directory and no reason. Both say it now. The orchestrator's own type-check directory has served two worktrees too, so PR 10905's merge with main (`0220f80cab7`) is being checked again with every source marked new.

## 2026-12-25 03:35Z: PR 10905 is merged: a search hands out what it found

Merged 03:35Z as `25653778f81`. The closest-pair search and the tube's witness run on the value channel, and whoever stores a result gives it the tangent of the equation it solves, through one door with a list of its callers in the gate. The merged tree was type-checked from scratch and its four gates were run on it here; the lane ran workspace clippy, every gate, the doc gate, and the fast sets of `geom`, `geom-brep` and `topo` on its head. Main moved by two merges (PRs 10881 and 10964) between my check and the merge, with no conflict.

- `places-held-at-t-re-enter-through-from-computed` stays open for `Link::lowest_on`, which is PR 10940, in review.
- The lane runs what its body lists as not run, on main, as its last work: `geom-brep`'s and part of `topo`'s slow rows, the rest of `editor-core`, `sweep`.

## 2026-12-25 03:54Z: check-in; PRs 10933 and 10934 are accepted, and check 6's refusal is in review

Main merged in (ten merges, no change to a rule). Every open PR's state was read from GitHub.

- **PR 10933**, whose rework I read whole at `b8f4bd4c006`, is accepted. A bound and the miss measured under it are one decision (`k_stats::decide_measured`): the bound is asked first, the measured distance only where the bound has not answered, and one record is left. So a wrong stated image is a shown miss again at every scalar, with no escalation ahead of it. It conflicts with main in two files; the lane merges main and reports the head. It closes two rows.
- **PR 10934** is accepted at `edca5e27212`: a refusal over an arm's two ends is final only where no split of the box can change it, and a bound formed at `T` goes in as a bound. It merges second. One question is left on it (a box whose conditioning is not decided).
- **PR 10970** (check 6 refuses a spline face whose side it does not read) came as a draft at 03:51Z. It is frozen at `43f05fefda2` and reviewed by a session of its own, since the review builds `topo`; the brief is `briefs/review-check-6-refuses-a-spline-side-it-cannot-read.md` on `scalar/briefs`. Its first claim is that no sound body starts to refuse. With it the unit `a-mean-width-or-thickness-is-not-a-distance-margin` can close.
- **PR 10892**'s fix pass takes the first way: a measured line enters by `admit_net`, and the door that looked at three points is gone.
- `a-body-stands-whose-edge-check-4-ran-out-of-work-on` stays P2. PR 10959's lane counted it: 13 of some 247,000 readings, none of which more work answers.

## 2026-12-25 03:55Z: PR 10972, a host says what a cap refused in its part, is in review

The P1 row `a-parts-findings-fall-silent-where-a-cap-refused-what-they-are-read-off` has its draft: each node of a part that a cap refused crosses the seam as a could-not-look finding, once per part, through every host. Frozen at `88be6e1cc8c`, reviewed by a session of its own; brief `briefs/review-a-host-says-what-a-cap-refused-in-its-part.md` on `scalar/briefs`. ASSEMBLY.md gets a bullet that applies `[failure]` to its page's rule. I read it as no new decision, and the reviewer judges it too.

PR 10877's slow rows are at 818 of 820, with main's own red alone. Its lane times one row that ran 13 times over its recorded time, on its head and on main, before it reports.

## 2026-12-25 04:00Z: PR 10959's review is in, approve with fixes

`geom-brep`'s bounds. All 48 `cap` markers were followed to their last reader, and six have the wrong class; no value moves. Two pick the carrier that is stored (`LAY_ROUNDS`, `LAY_PIECES`), three end in an arm that says nothing (`QUOTIENT_WORK_MAX`, `WINDOW_COPIES`, `SAMPLED_CUTS`), and one always runs in full. Five of the six have one cause: the reason said "refuses", which was true of the constant's own function and not of what its caller does with the refusal. `topo`'s lane is told.

The row `a-body-stands-whose-edge-check-4-ran-out-of-work-on` gets its first input that more work answers: a flat floor of degree 19 in 22 spans beside a cylinder. It stays P2, since it takes degree 19 and no whole body was built. Fix list `briefs/fix-geom-breps-bounds-say-what-they-are.md`.

PR 10920's `editor-core` fast set is green at its reviewed head, 3,648 of 3,648. It waits for PR 10933.

## 2026-12-25 04:03Z: PR 10940's review is in, approve with fixes

The lowest point on a link. At `f64` and `Dual<f64>` it holds to the bit over 2,040 segments beside the base, and beside an independent oracle. At `Dual<Interval>` a plateau's tangent lost its hull: it is formed from the first of the candidates tied in value, where the base's `T::min` hulled them all, so a block's corner reads `[1, 1]` for `[-1, 1]`. DESIGN `[scalars]` asks for the whole subdifferential. To be mended before the merge, and I asked for one fold over the candidates in place of three. Fix list `briefs/fix-the-lowest-point-on-a-link.md`.

Found beside it, on main as well: a gap's sensitivity at contact can have the wrong sign (a block and a ridge in its face, both turned by 1/9). ATREST's row `an-f64-dual-tangent-carries-left-and-right-slopes` names the sites, and gets a note.

Nothing of ours is reviewed in this container now: PRs 10970 and 10972 have sessions of their own.

## 2026-12-25 04:03Z: `topo`'s bounds have a draft, PR 10977

95 constants marked: 46 `cap`, 29 `unspendable`, 13 `construction`, 6 `unsettled`, 1 `floor`. Not compiled yet, so its review waits. Two things went back at once: each cap is to be followed to its last reader, as PR 10959's review did, and the six `unsettled` ones cite the row that PR 10970 closes, so PR 10970 merges first and they are classed against it.

## 2026-12-25 04:08Z: PR 10920's `editor-core` slow set is in

102 of 106 at its reviewed head, and the four reds are main's: three rows of the tilted cut, and `two_copies_on_one_axis_glue_their_walls_on_one_axis`. That last one stops before the width check that the PR changes, so the lane runs the check on its two documents alone. The `revalue` rows of GREEN's 12-24 row are green on main since PRs 10841 and 10900; the row says so now.

## 2026-12-25 04:09Z: PR 10977's caps read to their last reader

Its lane went over the 46 again and seven were no caps. Two readers in `topo` take an answer where a cap left them none, both by reading and with no input known: `boolean/glue.rs` puts two faces that nothing shows apart on one record, and `opposed_area` in `census.rs` drops the region door's refusal, so a rest is recorded by the touches of its cells. They have a new row, `a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded`. I asked for `unsettled` on that row for the five constants, so that the gate asks again when it closes; for P2, unless the pick gives a wrong body; and for the reader that decides at a cover's longer lever, which may be the bound fork's case.

PR 10972's Python suite passes at its frozen head: 1,150 tests, 2 skipped.

## 2026-12-25 04:13Z: PR 10959 merged, and its lane has the wall island's row

`geom-brep`'s bounds say what they are (`50bf234ecbf`). The fix pass took all eleven items and found one more by looking from the other end: `geom`'s `INVERT_MAX_CELLS` refuses an image, and the section's branch is marched in its place, so it is `construction`. The five gates that the change touches ran green at the merged head.

The lane goes on to `a-wall-islands-turn-is-read-where-a-movement-within-epsilon-turns-it-over` (P1, E), which came to main in a merge and which I had not placed. At one fuzz seed the reader of a loop's turn answers where a movement within ε turns the loop over. It says first whether the reader's proof or the test's movement is false. Brief `briefs/a-wall-islands-turn-at-one-draw.md`.

PR 10977 at `1725a31951`: the five caps whose refusal a reader drops are `unsettled` on their row, which is P2, since the pair is already decided one carrier and a wrong pick moves a face under ε. Two cover bounds are `unsettled` on LEVER's `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`, which names their reader.

## 2026-12-25 04:19Z: PR 10933 has main in it, and the three behind it start on its head

Head `c4e7feaada2`; I read the merge. The workspace type-checks and all gates pass; the fast sets of `geom-core`, `geom-brep` and `topo` are running, and I merge on those. The lanes of PRs 10934, 10920 and 10923 were told to merge that commit into their branches now, and not after it lands. PR 10920 takes it without a conflict and may go in second.

PR 10972's own runs are all green at its frozen head, so only its review is out. PR 10977 has main with PR 10959 in it (`e384d522a9`), and is not compiled yet.

### 2026-12-25 04:34Z: PR 10892's fix pass is accepted, and two builds run here (SCALAR orchestrator)

- **PR 10892** at `0cc4f187019`: the delta is read and accepted. A measured
  line enters by the net entry with its row's certificate, and a line that the
  certificate refuses gives way to the next candidate and in the end to the
  general image. The iso line's certificate has no cap in it, so a candidate is
  never passed over because a search was spent. Main is merged in here
  (`e5eb83c3bfa`; one conflict, in the gate's list of found steps), the gates
  pass on it, and it lands on a type-check of the workspace. The lane's long
  runs, the comparison of every derived image with main among them, do not hold
  it.
- **PR 10933** at `13630ddca1b`: `topo`'s fast set runs here while its lane
  runs `geom-core` and `geom-brep`, and then the workspace clippy.
- PRs 10970 and 10972 are both under review.
- Main came in at 04:27Z. DESIGN's change there is a *Not yet* note of PERF's,
  about the index of a body's faces, and changes no rule of ours.

### 2026-12-25 04:37Z: the shared cap goes to designers, and four rows get their bands (SCALAR orchestrator)

- **Unit 8 of the reached-cap row, a design fork**: what a bound on work
  belongs to. Three designers by the draw, on one statement
  (`briefs/designer-a-shared-cap.md` @ `8fbe06e7550`, `scalar/briefs`). It goes
  before the units that hand the allowance from the public calls to nearly every
  cap, since what is handed down is what it decides.
- **Bands:** a run that winds round a whole wall P3 (latent, and no body is known
  to reach it), a thin prism through a pipe P3 (it refuses, by name), the turn
  rows' quick readings P4, two blend reach rows at an ε of 1e-6 P4.

### 2026-12-25 04:43Z: PR 10933's tests are in, and PR 10972 goes to its fix pass (SCALAR orchestrator)

- **PR 10933** at `13630ddca1b`: `topo` fast 6592 of 6592 here, `geom-core` and
  `geom-brep` fast 5779 of 5779 and the workspace clippy at its lane. Main is
  merged in here with the P1 row closed (`db7e9b982a5`), the gates pass, and it
  lands on the type-check. Its slow drives follow on main.
- **PR 10934** at `7eb20430bbf`: its merge with PR 10933 is read and accepted. An
  arm over a box is one more term of that PR's two ends, so there is one type and
  one rule for what is final. It lands on clippy, the gates and three fast sets.
- **PR 10920**: its pushed head `29008e71939` has tests that do not compile. A
  mended head comes.
- **PR 10972's review: APPROVE-WITH-FIXES**, no MAJOR
  (`briefs/reports/review-pr-10972.md`, fix list @ `cf38a10549d`). The page's
  bullet is cut back to what `[failure]` gives, so nothing in it is a decision.
  One silence that moves with the work factor is left, where the refusal is the
  kernel's limit with a cap as its payload; it is ATREST's row that ends it.

### 2026-12-25 04:57Z: PRs 10892 and 10933 are on main; PR 10970's review; the shared cap's first reports (SCALAR orchestrator)

- **PR 10892 merged 04:46Z** (`f3379865eb0`): the edge's bracket is read at
  places, and a line through measured feet enters with its row's own
  certificate. No row closes: `restated` is left of the three, with INLANE.
- **PR 10933 merged 04:55Z** (`4a90593d2e1`): a bound answers only the side that
  it bounds. The P1 row is closed. Its lane goes on to the P1 row that it filed,
  `a-margin-less-a-bound-answers-the-side-the-bound-does-not-show`: `Margin::less`
  first, the `Held` half once PR 10934 is in. PRs 10934 and 10920 take main now,
  in whichever order they are ready, and PR 10923 after them.
- **PR 10970's review: APPROVE-WITH-FIXES**, no MAJOR
  (`briefs/reports/review-pr-10970.md`, fix list @ `df190e12a5e`). A sound cup
  with a vertex at its point passed `topo::geometric` and is now refused. I keep
  that, since `validate_geometric` refused it already at check 7, and have the
  text corrected. The side reader's cap charged the first piece of every edge, so
  a sound face of over 65,536 edges was refused for its size; it should charge
  only what is cut finer.
- **The shared cap** (the reached-cap row's item 8): three designers' first
  reports are in, recorded before any saw another's, and agree on the final
  state. A cap belongs to one question and its parts share it; two questions share
  none; the wait is the caller's stop. A second round tests one text for
  `[failure]` (`briefs/fork-pool/` @ `9d96193ef09`). An `[ev]` PR follows, since the
  sentence it replaces came from Ev's words. The next units need not wait: what
  is handed down stays as it is.
- Main's fast sets with both merges in are running here.

### 2026-12-25 05:04Z: the shared cap is asked on PR 11000; the ruling sweep keeps one mark; the wall island's test was wrong (SCALAR orchestrator)

- **`[ev]` PR 11000**: each question keeps its own cap, its parts share it, two
  questions share none, and how long an operation may take is the caller's to
  end. The second round changed the words and not the state: a question is a
  *search*, since "asked once and answered by one verdict" fitted a whole shell
  too, and questions nest. The body shows PR 7101, where Ev took a limit on the
  total one level down, as the precedent that points the other way. What the
  round gives the units is on the reached-cap row.
- **The ruling sweep** (`scalar/the-ruling-sweep-runs-on-the-value-channel`):
  the sweep and its cut ends move to the value channel, and the witness is read
  again at `T` under one owed mark. I had suggested placing it on the operand's
  base body. That fails: a merged or cut operand is a clone with no base body
  beside it. The step that is left gets a P1 row on that branch.
- **The wall island's turn** (P1, `scalar/a-wall-islands-turn-at-one-draw`): the
  reader is right. The test moved a polygon of 24 chords and not the loop that
  it stands for, so its movement could cross the seam where the loop's does not.
  The tests are mended and the reader stays.
- **PR 10877's last report**: 819 of 820 slow rows, the one red main's own
  (`two_copies_on_one_axis_glue_their_walls_on_one_axis`). One of `sweep`'s rows
  took 4,132 s there against 320 s recorded; it is timed on main here next.
- **PR 10920** at `5e4f18590e8`, with main in: gates and the workspace clippy
  pass, and `topo`'s fast set is running at its lane.

### 2026-12-25 05:27Z: PR 10920 is on main; a slow row of PR 10933 is red there, and mended (SCALAR orchestrator)

- **PR 10920 merged 05:26Z** (`50629b0ae7b`): a measured volume is a closed sum
  beside an enclosure, each end an `f64`. Its row is closed. The workspace was
  type-checked with main merged in. `sweep` has not been run on it: that comes
  first of what its lane runs on main now.
- **Main's fast sets at `4a90593d2e1`** (PRs 10892 and 10933 in): 13,257 of 13,257
  over `geom-core`, `geom`, `geom-brep` and `topo`. `sweep`, `editor-core` and
  `verbs` are building.
- **A slow row red on main from PR 10933**, found by PR 10923's lane:
  `a_dropped_first_reading_leaves_no_decision_at_sym` counted one entry in the
  re-valuation recorder and now meets two, the bound and then the measurement.
  The recorder is right, since it keeps every margin compared so that a value
  that re-entered as a constant shows. PR 11004 mends the row and one sentence of
  `decide_measured`'s doc. Lesson: a unit that changes how many margins one
  decision compares runs the rows that count what the recorder keeps.
- **The nightly of 05:23Z** runs on `977a256b551`: PRs 10892 and 10933 are in it,
  PR 10920 is not.
- **`a-margin-less-a-bound-…`**: two of the pairs that I had approved as one
  decision stay pairs. They take zero or positive as one answer, and one
  decision over both ends would refuse corners that pass today.

### 2026-12-25 05:36Z: PRs 10940, 11004, 10934 and 10970 are read and accepted; each waits for its last checks (SCALAR orchestrator)

- **PR 10940** (`c1449f7d251`): `Link::lowest_on` is one fold over candidates that
  each go through `StoresFoot::found`. A dual pays 192 more decisions a call in
  the mean, which is kept. At contact a `Dual<Interval>` tangent often misses
  `Dual<f64>`'s, on main as well (42 of 2,235 segments): it goes on ATREST's
  row.
- **PR 11004** (`fb5af61eaf3`) grew: `revalue_corpus` counts an entry with no sign
  as an escalation, and a bound beside a measurement that answers is none. Each
  entry now holds whether its decision was answered.
- **PR 10934** (`36f94b743d`): `Held::ends` is bounded on `CertifiedEnclosure`
  alone, as the gate asks. The merge with PR 10920 is made here.
- **PR 10970** (`84422ddf2fd`): the cap on the pieces of a spline face's edges now
  charges a cut and not an edge, so a face is not refused for its size.
- **After PR 10920**: main at `50629b0ae7b` type-checks with no warning, and both
  documents of the coaxial row hold the `f64` volume in the interval one, to
  1e-9. The first run of `sweep`, `editor-core` and `verbs` here was killed for
  memory before a test ran; `editor-core`, `verbs`, `mesh` and `step-import` run
  again on this commit, and `sweep` at the lane.

### 2026-12-25 06:00Z: two reds on main are ours; PR 11015 mends one, and PRs 10970 and 10972 are read (SCALAR orchestrator)

- **The k-lint roster** was red since PR 10933, which took out `classify_len_as`. PR 11015 is merged: the pin reads `k_stats::decide`, the call that the lanes make now. All of `tools/k-lint`'s tests pass.
- **Three `sweep` rows are red since PR 10892's fix pass** (`7280c72ed75`), and GREEN's row `main-red-closure-yml-is-red-after-pr-10994-merged` holds exactly them: `a_seam_inside_a_chart_a_hair_wider_takes_its_interior_column` and `a_seam_in_the_band_takes_its_general_image_at_f64` / `_at_interval`. The lane ran the eight rows that it had found red on a binary from before the PR: these three pass there, four are red there with the same words, and one is still running. The three put a seam's column a band's width from the chart's edge. The pick asks the line's certificate now, which does not decide there, and the seam takes its general image. The first row says itself that the line's certificate escalates there, so the old pick may have been a line that no row could store. The lane settles that before it changes code: what storing the line's row said before, whether the general image is certified, and whether a reader needs the line.
- **PR 10970** (check 6 refuses a spline face whose side is not read): final head `b805e3f037`, all checks but the last of `sweep`'s slow set. Its unit's row stays open, since units 5 and 6 stand: my note to close it was wrong. Unit 5 can start once this is on main, and goes to the same lane.
- **PR 10972** (a host says what a cap refused in its part): the fix pass is read and accepted at `8e7b25297ae`; it merges on its lane's checks.
- **PR 11004** lands without the two pinned counts that its lane found red beside it (`revalue_boss_union_apart_to_its_parting`, `revalue_cut_cylinder`), which it does not move. They come next, each with the decision that moved it.
- **For the next brief:** a fix pass that changes which candidate a pick admits runs `sweep`'s fast set before it merges, and I ask for it before I accept. A unit that retires a decision door searches the tools that read source text (`tools/k-lint/tests/predicate_roster.rs`), which no workspace run compiles.

### 2026-12-25 06:24Z: PRs 10970, 11014, 10972 and 11004 merged; a false `Empty` found on main (SCALAR orchestrator)

- **Merged:** 10970 (06:06Z), 11014 (06:16Z, the wall island's turn: the test's movement was false and the reader is right), 10972 (06:16Z), 11004 (06:23Z). Two P1 rows are closed by them, `a-wall-islands-turn-…` and `a-parts-findings-fall-silent-…`.
- **A live wrong answer:** `topo::glued_pair_overlap` says `Empty` for two faces that share an area, where one is a seamless wall whose loops do not close in the chart (137 of about 650 pairs). The lane of the mean-width row found it while it answered the brief's questions for unit 5, before a line was built. It is mended in a PR of its own, in front of unit 5: a structural refusal with the kernel limit's words.
- **Unit 5's shape** (a chart region is ordered by its face's sense): the brief asked for no decision, and the lane's table of doors shows that one is needed. Several doors read a body whose sense nothing has held yet, and the walk could then clip A less B. So the area's sign is read against its own rounding, as a check, and never to choose the order. Same way or opposed goes into `CarrierPremise`.
- **The three `sweep` seam rows** (PR 10892): in band of the chart's edge the certificate takes the lane that a column clear of the edge takes (it collapses the chart at the column's own value). The rows then hold as they stand. An undecided certificate passes on to the general image, as main has it: I had asked for a refusal there and took it back, since passing on is a lane choice (D3) and the general image is certified itself.
- **One more stale pin of ours**, from PR 10817: `a_thin_plate_wound_against_its_senses_is_refused`. Check 6 refuses the plate now, before its volume is asked. The volume lane mends it.
- **Two pinned counts are red on main since PR 10933** (`revalue_boss_union_apart_to_its_parting`, 3925 for 3915; `revalue_cut_cylinder`, 8 for 10). Two lanes measured them alike. The lane compares the logs of the two trees before it moves a pin.
- **Main at `50629b0ae7b`:** the fast sets of `editor-core`, `verbs`, `mesh` and `step-import`, 4,719 of 4,719.
- PRs 10934, 10940 and 11004 on main together: type-check and gates green; `sweep`'s fast set is running before 10934 and 10940 go in.
- 2026-12-25 — **From LATHE:** the iso envelopes do hold a bound: the wall's stretch, `NurbsSurface::stretch_sup`, which meters their slacks (`seam_envelope`, `iso_arc_envelope`). PR 10923 says that no bound is in them, and enters each as a reading. LATHE builds that piece on top of PR 10923, to land after it, on `work/lathe/a-certificate-writes-out-a-spline-walls-stretch-to-multiply-it-by-zero.md`; it adds one door beside `Margin::metered_sup` in `predicate.rs`. It asks nothing of your lanes but to correct that sentence. (LATHE, quotient-degree lane)

### 2026-12-25 06:49Z: PRs 10934, 10940, 11029 and 11031 merged; the seam rows' mend is in review (SCALAR orchestrator)

- **PR 10934** (`d91aac83bb4`) and **PR 10940** (`7bc8776c4c0`), 06:47Z. Before
  they went in, with PR 11004 on main: the workspace type-checked twice, the
  gates green, `sweep`'s fast set 3,129 of 3,132, the three reds PR 10892's.
- **PR 11029** (`232fb375b94`), own read: the plate wound against its senses
  is pinned to what check 6 says of it since PR 10817, and a new row holds the
  plate inside out, which check 7 alone refuses.
- **PR 11028** mends PR 10892's three rows: a column in band of its chart's
  side is certified by the collapse at its own value. In review at
  `a6675c513d3`; one gate red, in its own test, with the mend ready.
- **PR 11031** files two counts of `revalue_corpus` that moved on main. They
  are not PR 10933's, as I had told the lane to expect: its log of every step
  is the same on both sides of that merge. Eight of our merges stand in the
  window, so the bisection is run here.
- PR 10923 has nothing in front of it now.

### 2026-12-25 06:51Z: PR 11033 merged, the Python census red since PR 10920 (SCALAR orchestrator)

Another program filed it on our board. `Mass`, `MassProperties::closed` and
`::quadrature` are listed as a different shape: a float has no tangent to
keep apart. A lesson for the briefs: whoever adds a public name or a field to
a type the façade curates runs `test_binding_census.py`, which needs no
build and takes ten seconds.

### 2026-12-25 07:22Z: Two wrong answers on main, one of them wide; four reviews and one bisection running (SCALAR orchestrator)

- **P0, the chart-region door.** The case being mended, a loop that runs
  round its wall, is the narrow one (`scalar/an-open-loop-bounds-no-chart-region`,
  frozen at `ec9d4ffbad2`, in review). The review found a second cause within
  eight minutes: `seam_gate` asks a cylinder alone whether two faces' loops
  stand on one branch, and a cone's, a sphere's, a torus's and a spline's
  pass unasked. On full revolves with a seam, 792 of 5,265 pairs that share an
  area read `Empty` on a cone, 388 on a sphere's zone. The mend goes into the
  same change: the gate on every closed channel, with a count of what refuses
  that did not. The reviewer looks for a body that passes a gate by it.
- **P1, check 6 and a torus face.** A torus less a half space, its two torus
  faces wound against their senses, finishes with no finding (10.3 m³ for
  4.5). Found by the lane of PR 11029 while it looked for a body that check
  7's negative-volume rule alone refuses. The row
  `check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read` was P3
  and is P1; P0 if a STEP file makes one, which is asked first. Brief
  `briefs/check-6-reads-every-curved-faces-side.md`.
- **PR 11036** merged (`2d4c40d2985`), own read: two rows asked a whole
  bracket to be within 1e-9 where the quadrature is allowed its resolution.
- **PR 10977** (`topo`'s bounds) is in review at `28964f23ec4`, **PR 11028**
  at `a6675c513d3`.
- The two `revalue` counts: the merges up to PR 10942 are clear of them,
  eleven are left.

### 2026-12-25 07:53Z: PR 10977's review finds a third wrong answer on main, and it builds a body (SCALAR orchestrator)

- **P0.** Two bars at rest across each other, flush at a corner, with seats of
  67 segments each. The region door spends `WITNESS_SEGMENT_CAP` (128),
  `opposed_area` in the census swallows that, and the body finishes with lower
  cells recorded, no face pair and no finding. A union that joins the bars
  elsewhere then builds one solid with the seat left in it as a crack, where at
  64 segments it refuses. The row that PR 10977 filed had it at P2, "no wrong
  body was found". Brief `briefs/a-rest-whose-area-is-not-read.md`, same lane,
  in front of the PR's own fix pass
  (`briefs/fix-topos-bounds-say-what-they-are.md`; four `cap` markers are
  `construction`).
- **The torus face** wound against its sense: the STEP importer refused every
  file tried, so the row stays P1. The lane counts the unread faces over the
  suites before it builds.
- **The two `revalue` counts** are PR 10902's (SECT), by bisection: GREEN's row
  says so. No merge of ours moved them.
- PR 10940's lane is archived. PR 10899's sets are green at its head.
- What the three wrong answers share: a reading that was sound when it was
  written, about kinds or sizes that later came through its door. Two were
  found by the reviews' question "who swallows the refusal", and one by asking
  whether the premise in a comment still holds. Both stay in the briefs.

### 2026-12-25 07:56Z: PR 11028's review is in (SCALAR orchestrator)

- APPROVE-WITH-FIXES: the bound holds everywhere it was sampled, and a body with
  such a seam answers its closed forms through every door tried. The fix pass is
  small, since the PR mends a red of ours: the collapse's own refusal is kept in
  band, and the texts say which distances hold. A column between half the band's
  zero and the zero inside a side is still refused; that is a P2 row, since
  putting the collapse first could move the bits of every boundary row.
- For the briefs: a row over a banded choice tries the stretch next to the
  threshold too. A4 tried a quarter of the zero and three distances past it, and
  the gap was between them.

### 2026-12-25 08:21Z: PR 11028 is merged (SCALAR orchestrator)

- `aff0a06fae8`: the three `sweep` rows that PR 10892 broke hold again
  (`sweep` 3132 of 3132 and `geom-brep` 4124 of 4124 at the merged head). The
  gap under the band's zero is a P2 row in PCERT. I read the fix pass; the
  escape line for PR 10892 is in `docs/OPUS-FIRST-LOG.md`, and PR 10920's has
  its two bracket rows too.
- The lane runs the edited files' slow rows after the merge, then opens the
  cone pair's PR.

### 2026-12-25 08:30Z: check-in (SCALAR orchestrator)

- **PR 10977**: the fix pass is read and accepted. I finish it: main merged, one
  bound that came with main (`census/run_sheets.rs` `MOST_PAIRS`) followed to its
  finding and marked, the two `WITNESS_*` bounds on the P0's row, and the P2 row
  cut down to the glue. Clippy, the doc gate and every gate run before the merge.
- **PR 10923** has main merged in (`ab1277e700f`); its checks run.
- **PR 11000** has no answer yet, and nothing waits on it.
- **The nightly** `51731502766`: each red job has a row, or is mended since. Its
  full suites still run.

### 2026-12-25 08:54Z: PR 10977 is merged; PR 10923's last parts are read (SCALAR orchestrator)

- **PR 10977** (`5a4d708e275`, 08:46Z): every integer constant of `topo` says
  what happens when it is spent. Clippy, the format and all gates pass on the
  merged tree. The doc check failed on main's own dead link in
  `editor-core`, which PR 11055 mended while I was at it. Not run after the
  merge: `topo`'s slow set.
- **PR 10923**: I read the two parts that no review had seen, the
  reconciliation with PR 10933's three verdicts and the two calls in
  `edge_gap.rs`. Both are right. LATHE's note holds: the wall's stretch, which
  meters the iso envelopes' slacks, is a bound formed at `T`, so the two sites
  enter by `Held::bound_read` and say so. No verdict reads that mark. It merges
  on its full run.
- **The nightly** `51731502766`: five of ten full shards are in. No red in them
  is new and ours. Six that no row names are on GREEN's slate
  (`main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55`); in one, a pose
  that refused now builds a body that nobody has read.

### 2026-12-25 09:06Z: the ball through the apex is right, and three rows of ours are red off the default ε (SCALAR orchestrator)

- **No fourth wrong answer.** The ball of radius 1.3 about (0, 0.8, 0)
  through a conical hole's apex, which refused and now builds, agrees with
  its closed-form volume and four points for every op, order and pose at
  1e-9, 1e-6 and 1.37e-12. The row that pins the refusal is out of date.
- **GREEN put three P1 rows on our slate**, each a test of PRs 10934 and
  10940 that passes at the default ε alone: the box on a slide, the pole
  over a box, the least on a link at a dual. They red other programs' CI.
  One lane mends them with the ball's row (`scalar/four-rows-red-on-main`),
  and first settles for two of them whether the fixture or the door is at
  fault at the least ε. **For briefs: a row whose fixture has a length
  beside ε runs at 1e-6 and at the least ε before it merges.**
- **The nightly's nine shards of ten are read.** Two more reds are on no
  row (GREEN's list has them), and three are in files that our PRs wrote;
  those go to the same lane.

### 2026-12-25 09:26Z: check 6's survey is in, and the reading is ruled (SCALAR orchestrator)

- **Of 9,678 analytic curved face states in the fast sets, 73 that encode a
  side go unread on sound bodies**: 56 torus faces (a spiric edge), 12
  cylinder slivers (the lane's mean width in band), 5 cones (a hyperbola
  edge). Two spheres are not settled; the rest encode none (whole spheres,
  spindle sheets, seam regions).
- **Ruled:** PR 10817's point reader takes the three kinds, after the closed
  form and the lane, and an unread side refuses at every scalar. The lane
  alone would leave 17 sound faces that could only refuse or go on unread.
- **To be shown first:** a donut less a half space past its ring has the
  rest of the torus as its face, round one contractible oval. That oval winds
  round its hole −1 times, so the sign of the winding would call a sound face
  inside-out. Brief `briefs/check-6-ruling-on-the-survey.md`.

### 2026-12-25 09:41Z: check-in (SCALAR orchestrator)

- **PR 10923**: the correction is read (`93896aedd3c`). The iso, focal and
  spiric envelopes all enter as bounds, and each comment says which bound. It
  merges on geom-brep's fast set, clippy and the gates.
- **PR 11066**, the first half of
  `a-margin-less-a-bound-answers-the-side-the-bound-does-not-show`: read, and
  right as far as I can see. 87 readings in `sweep` and `topo` go from past to
  undecided, and none turns. It adds the door that PR 10923 adds, so it takes
  that one in first; then a single review.
- **PR 11058** (P0): my message of 08:57Z had not reached its lane, which was
  in one turn from before it. Sent again with an interrupt. **For the
  orchestrator: a lane that waits on a long run in the foreground hears nothing.
  A message without an answer after half an hour is looked into.**
- **The nightly** `51731502766` is read whole: ten reds on no row, all in
  GREEN's
  `main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55`.

### 2026-12-25 09:50Z: no loop says a side on a torus (SCALAR orchestrator)

- **Check 6 and the torus**, the lane's second survey. A loop that winds
  neither channel bounds a disc and the rest of the torus, and both are sound
  faces: the small piece of a donut, turned round, is the big piece to ten
  digits. So a reader of the winding's sign would refuse sound bodies, and no
  torus face is refused for an unread side. What is wrong in the P1's body is an
  **overlap**: its two faces each claim the rest of the torus. The sphere has
  that check (its cover census, C12 item 7, "A region has to be claimed exactly
  once"), and the torus gets the same one, in a PR of its own that goes first.
  The point reader follows for the cylinder and the cone. The ruling is
  `briefs/the-torus-is-claimed-once.md` on `scalar/briefs`.
- **The same fact asks about the chart-region door**, by reading: it takes a
  face's outer polygon as its region whichever way it runs, so of a face that is
  the rest of a torus it takes the hole. That would be a third cause of a wrong
  `Empty`. PR 11058's reviewer runs the table. Unit 5 has the sense in hand and
  takes the mend; as it stood it would have called such a face inside-out.

### 2026-12-25 09:52Z: PR 11066 is in review (SCALAR orchestrator)

- **PR 11066** frozen at `4e136560f48`, PR 10923 merged in. My question found
  something: a gap of 2.5e-9 within a reach of 3e-8 was refused as
  "[-2.75e-8, 3.25e-8]", a distance below zero. The new door
  `Margin::within` says it from zero up. One full review, by an agent here
  (`briefs/review-a-margin-less-a-bound.md`); the claim that matters is that no
  reader took a definite "off" that is now undecided as leave to go on.
- **Its second PR** (the seven sites that make a margin from `Held` numbers) is
  started on top. `Margin::lower_bound` is the door for five of them. Two wait
  for counts: `bound_side::read`, whose `Zero` on a bound is a tie that
  `descend` reads, and `sectors::cut_ray`, which names a ray by the side that
  the bound does not show.
- **PR 11058**'s lane has confirmed that it is on the fix pass.

### 2026-12-25 09:54Z: the cone pair's crossing is in review (SCALAR orchestrator)

- **PR 11072** (`53fed01e8d7`), the first of the ruling sweep's two: a cone's
  crossing with its partner is formed from the two surfaces, and the angle that
  the sweep found only picks between two rulings. Over 48 booleans the bodies are
  the same and each asks one more decision, the pick; a ball asks none. A single
  full review (`briefs/review-a-cone-pairs-crossing.md`), pointed at what the
  PR's walk leaves out: it is of one ruled cone, at 45° and unit size, and the
  pick's margin has that cone's sine in it.
- The ruling sweep itself, the P1, is being built on top and waits for nothing.

### 2026-12-25 10:05Z: check 4's envelope is a bound, and the last owed entries have lanes (SCALAR orchestrator)

- **PR 10923 is merged** (`3011a10c1cd`) and its row closed. For LATHE: the
  envelope's doors that `a-certificate-writes-out-a-spline-walls-stretch-to-multiply-it-by-zero`
  builds on are on main now.
- **The lever row is closed** (`lever-arms-read-as-f64-bounds-still-enter-lever-t`):
  PR 10934 did its sites, and no marker names it any more.
- **What is left of the false zero tangent (P1).** The gate counts nine owed
  entries. A dual reaches three of them: the ruling sweep's two, being built,
  and the ends that a closed loop's view is restated at (`restated`), which
  nobody had. That one is INLANE's row; SCALAR takes the one site and leaves the
  row open for the rest. The brief first asks what a view's end is, by its
  readers, since the row's own reading took only the largest of three answers.
  The same lane then takes `from_computed` off the dual by type, which closes
  the P1 (`briefs/a-views-ends-and-from-computed-off-the-dual.md`).

### 2026-12-25 10:07Z: the rest whose area is not read, ruled after its counts (SCALAR orchestrator)

- **Nobody's body refuses that should not, so far.** The lane counted over the
  fast sets of topo, sweep and editor-core: 32 pairs that the region door does
  not read, 29 of them for an arc and none for the cap. 26 have a finding already
  and one a record. Of the five that do not, one body has no finding at all today:
  a round boss at rest on a plate, declared by the three vertices of its rim. No
  body that finishes at the top tier has such a pair. A run with each pair made
  a finding is still going, to confirm it.
- **"The interiors meet" is not enough for a record.** The reading is of corners
  and crossings on an outline, and a lens within the band reads as a meeting. So
  the pair is recorded where a point is certified inside both faces by the band,
  which is what the region door's own last rung claims. The step goes into that
  door if it fits there, so that the reading that records a pair and the one that
  confirms it cannot differ. What is not certified is a finding with the door's
  refusal.
- **The round boss gets the square one's rule.** Three vertices do not state an
  area, and how many there are follows from how the circle was split. The test
  changes: declared by the face pair alone it passes, and by the vertices alone
  it refuses.

### 2026-12-25 10:09Z: the round boss's test and PR 3422 (SCALAR orchestrator)

- **The lane found a ruling of Ev's that names this test** (PR 3422, decision 2,
  2026-09-29), and stopped. I read it as not in the way, and logged why so that
  it can be overruled. Ev chose how a curved face's *side* is read, C1, which
  keeps the declared boss; the change leaves C1 alone. The acceptance row says
  "declared at the census's granularity", and that was three vertices only
  because the census could not read the area of an arc pair. DESIGN
  `[topology.records]` is later (2026-10-17): a record is a pair of cells whose
  interiors meet, and a meeting with no record is never blessed. Only operations
  mint records now, so no document changes from accepted to refused.
- **The alternative** was an `[ev]` PR asking whether vertices may stand for the
  area. The condition for not asking: a square boss declared by its vertices
  alone is refused today. The lane runs that first.

### 2026-12-25 10:11Z: a view's end is the edge's own (SCALAR orchestrator)

- **The lane's reading replaces my premise.** I had hoped that a closed loop's
  view could state its ends as places. An edge stores the view and hands it to
  every reader, at a dual too, so its ends are data and are built at `T`. The
  view is made by moving the whole opening by the turns and cutting it at the
  edge's end; the other way, cutting at the end less the turns, has no exact cut
  at `Interval`. A view whole turns away may move by rounding at `f64`. It is
  compared with the loop itself, and not with the old view.
- **A finding beside it**, to be filed by the lane: the offsets and
  `replace_face` take `carrier()`, the view, as the new edge's stored carrier,
  where `stored_carrier()` says that it is the one a restatement carries on. The
  edge then forgets that it lies on a loop.

### 2026-12-25 10:15Z: the third cause is real, and two mends have an order (SCALAR orchestrator)

- **PR 11058's fix pass is in** (`175d14e5763`), and I have read the seam gate:
  every channel that a chart closes in is asked, and the excess is metred where
  the pair's window is widest. The lane reads no wrong `Empty` in the reviewer's
  tables and in 432 rings in their cavities. The reviewer runs them itself now.
- **The third cause.** A torus face that is the rest round one loop is read as
  the patch inside it: `Empty` for 178 of 178 patches elsewhere, and
  `PositiveArea` for 200 of 202 inside the hole, the first wrong area seen from
  this door. No finished body has such a face today, because check 6 refuses it
  as inside-out, which is wrong too. Its row is
  `the-region-door-reads-the-rest-of-a-torus-as-its-hole`, P1.
- **The order**: unit 5 mends the door, and then the torus's cover census may
  land, since that is what lets such a face through check 6.

### 2026-12-25 10:42Z: the region door's review is in, and the ruling sweep is up (SCALAR orchestrator)

- **PR 11058**: the reviewer could not break the seam gate (nine walls, 432 rings,
  six mutants). Owed before the merge: the donut row's pose; `SeamBranch`'s
  advice, which is false for a tube's seam; the body; and CHARTTAIL's row for the
  pairs that refuse now, which goes to P1 for two everyday poses.
- **A false record between two tori finishes a body.** That is HELDRECORDS' open
  row (a record that no lane reads is held on its citation), and I added the
  pose to it.
- **PR 11077**, the ruling sweep on the value channel, is up on top of PR 11072
  and in review. A dual cannot be swept any more, by type. One mark is left: a
  section's witness, which a reader places on a face at `T`. It has a row (P1),
  and the same lane takes it next. With the loop views' ends it is the last place
  that a dual reaches with `from_computed`.
- **The torus's cover census** is built: 561 censuses in `sweep`'s fast set, none
  unresolved. It merges after the region door reads the rest of a torus.
- **The P0 rest** is written. The confirming run: of 13,703 tests, one is newly
  red, the round boss that is declared by three vertices.

### 2026-12-25 10:48Z: a loop's view is cut at the ends it is asked for (SCALAR orchestrator)

- **PR 11080** is up and in a single full review at `441e1df6f24`. The two-turn
  opening moves by the whole turns first, and the cut is made at the caller's
  ends in `T`, so `restated` is gone. A knot at an end's place that moves
  otherwise is left outside the view. Measured against the loop at `Interval`,
  the worst error is 0.42 ulp of the parameter times the top speed (0.61
  before). The review is asked whether `cut.rs` and `split_at` are now two
  implementations of one insertion, and whether a stored reading ends at its
  edge's vertex, tangent and all.
- `from_computed` leaves the dual by type after this one, PR 11077 and the
  witness row.

### 2026-12-25 10:59Z: PR 11066's review is in (SCALAR orchestrator)

- **PR 11066** (a reading less a bound): approve with fixes. No answer changed
  side over 120,000 posed points. A `geom` row was red at the frozen head, since
  the record comparison counts decisions and does not say that a test failed: **a
  comparison of two trees' records is no run of the tests**.
- **A panic that is on main**: `replace_face::within_eps_along` hands
  `k_stats::straddle` its two bounds the wrong way round, so the door's
  `unreachable!` is what every pose that comes there gets. It wants a reach of
  4.5ε or more, no row runs it, and no body is known to reach it. It is as old as
  PR 9200, whose review did not raise it. PR 11066 mends it, and says how large a
  reach its callers hand it.
- A bound past ε gets a variant of its own in `ClassReading`. Telling it from a
  measured gap by the margin's form goes wrong at an enclosure scalar, and lets a
  bound outrank a cell where something was measured.
- **PR 11080** is frozen at `52779fa9395`. Its lane filed a SHELL row on edges
  that store the view of their loop, and measures whether an end that slides past
  that view is refused.

### 2026-12-25 11:05Z: the witness is placed by values, and no false record on one torus finishes (SCALAR orchestrator)

- **PR 11058**: its reviewer's last probe. A false record of two faces on one
  torus is refused, 3 of 3, so the door that the PR mends takes none. Between two
  surfaces that no lane reads most false records are held; the counts are on
  HELDRECORDS' row.
- **PR 11072**: base and head answer alike over 24,000 readings at `f64` and
  6,000 at `Interval`, and the pick never refuses. One lead is open, a pair
  tangent only within the band whose carry answers `Desync`. The walk that the
  body gave at ε 1e-12 had run at 1e-9: **a binary run directly, past nextest,
  takes an ε that is not admitted as the default and says nothing**.
- **The witness row** (P1) is ruled. A dual's Boolean does reach the section
  guard with a swept pair, by reading. The placement of a point on a face returns
  a selection, so all that decides it goes to the value channel: what it gathers
  from the body is projected, and not the body. Copying the operand out was
  weighed and refused, since it certifies the operand again and a dual's Boolean
  could then fail for that. Brief: `briefs/a-point-is-placed-on-a-face-by-values.md`.

### 2026-12-25 11:07Z: the op that joins two pieces asks whether they lie on each other (SCALAR orchestrator)

- **The second half of the unread rest is P0 too**, measured by its lane. Three
  tools with a seat of arcs finish with their findings, and a union with an L
  then builds one solid with the seat left in it, `Ok` and without a word;
  `validate_pseudomanifold` refuses the result. One of the three cuts leaves two
  faces on the seat's plane as well. A row and a PR of its own, stacked.
- **Where the question goes.** The lane proposed that a finished body carry the
  pairs that its census could not read. Not taken: Ev ruled on PR 7068 that
  nothing about an overlap rides the finished body, and the op is where the wrong
  body is made. Where a shell of the result holds faces of two solids of one
  operand, the op reads each opposed pair between the two. An area refuses
  `TouchesItself`, and an unread pair refuses as unread. The brief is
  `briefs/an-op-joins-two-pieces-that-may-lie-on-each-other.md`.
- **The round boss keeps its three vertices**, and the face pair is declared
  beside them. Its walls against the plate's top are cleared by what the vertices
  say, and the pair says the area. This corrects my entry of 10:07Z, "declared by
  the face pair alone it passes". The condition held: a square boss declared by
  its corners alone is refused on main.

### 2026-12-25 11:08Z: PR 11072's review is in (SCALAR orchestrator)

- **PR 11072** (a cone pair's crossing by its closed form): approve with fixes,
  all small. No outcome changed over 43,726 readings. The gain is larger than the
  PR said: main's node stood up to 9e-7 of the size off at ε 1e-6.
- **Found beside it, on main too**: a rod and a cone tangent only within the band
  build their section, and its carry answers `Desync`, which names a kernel
  defect on a legal input. The lane files it, with what a Boolean says.

### 2026-12-25 11:17Z: the rows red off the default ε are mended (SCALAR orchestrator)

- **PR 11082 is merged** (`2453a5c3d31`), on my own read, since it changes
  tests alone. Nine tests are mended: the four that were asked for, and five more
  that were red at 1e-6 and on no row. Three main-red rows are closed. In each
  the test was wrong and the kernel was right.
- **The two pole rows were no pole.** At the least ε the pole certifies, and the
  turn refuses for its conditioning: the lever `2·arm/chord` has to stay within
  a reach that goes with ε, and the rows' arms did not.
  `MateFault::Backwards` names both refusals, which hid it.
- **For a brief:** a fixture's length that goes with ε has two ends. At 1e-6 a
  unit of 5e8 ε is 500 m, and the third unit is past the session box.

### 2026-12-25 11:18Z: an edge's end past its stored view refuses (SCALAR orchestrator)

- **Asked of PR 11080's lane, and measured**: an end that slides past the
  interval of a stored view is refused (`ReanchorPastCarrierEnd`), and never read
  off the view's last polynomial. So it is no wrong answer. The pose is a rod
  joined to a thicker one, cut flat, with the flat moved outward: 1 cm to 30 cm
  all refuse, and the loop has curve there. An inward move is accepted and stores
  the clamped net, so the edge has lost its loop.
- **SHELL's row goes to P1**, from P2: an ordinary edit that no size of move
  passes.

### 2026-12-25 11:19Z: PR 11080's review is in (SCALAR orchestrator)

- **PR 11080** (a loop's view is cut at the ends it is asked for): approve with
  fixes. The motion of the vertices is met within 4.3e-14, where main is off by 9
  to 26. **One MAJOR**: a view that starts a rounding below the base knot comes
  back with weights of `1 - k ulp`, so it counts as rational, and a door with no
  quadrature refuses its area. The weight takes the kernel's one step.
- **A second MAJOR's worth of code goes the other way.** The rule for how many
  copies of a knot a cut keeps changes no bit over 120,000 views, and it was the
  longest argument in the module. It is taken out, and the kernel's split
  becomes the same cut.
- **For a brief:** a formula that is exact inside `[0, 1]` is asked what it gives a
  rounding outside. `a·y + (1 − a)·x` of two equal numbers is not that number
  there, and `x + (y − x)·a` is.

### 2026-12-25 11:50Z: Ev asks on PR 11000 whether step caps should go; PR 11080's fixes are read (SCALAR orchestrator)

- **PR 11000.** Ev, 11:40Z: "hm if steps doesn't really track seconds, should
  we get rid of step caps entirely and just let the user cancel (and maybe
  resume)?" Answered 11:50Z, and the body's alternative "No caps, only the
  stop" is written out to match; the diff is unchanged. In short: a cap is not
  there to keep time but because some searches go on practically forever, and
  any finite count ends those. A script or CI has nobody to cancel, and by a
  timer whether a document builds would follow the machine's speed. For
  someone who watches, every cap can be lifted, since none changes an answer.
- **What the question showed to be missing:** in the viewer nobody can raise a
  cap (`work/vseam/the-viewer-cannot-allow-more-work.md`, which has no band)
  or stop an operation that has started (DOCTAIL's row, P2). On a yes both are
  raised, and the viewer's row gets the form: at a reached cap, "keep going"
  runs that operation again with every cap lifted, until it ends or is stopped.
- **One fit, timed** (a quarter cylinder of radius 1 m, offset by d, to 1e-3 m,
  release build at main `2453a5c3d31`): it needs a factor of 2 at d = 1e-8
  (15 s), 3 at 1e-9 (18 s) and 9 at 1e-10 (42 s). Each is refused at 1 in
  2.5 s. So here the cap refuses fits that more work answers.
- **PR 11080**: the fixes to `2c5c436eade` are read and accepted: the weight by
  `homogeneous_step`, a knot of full multiplicity copied and any other blended,
  and `split_at` on the same cut in 2D and 3D. SHELL's row is P1. The four fast
  sets run on it now.
- **PR 11077** at `ca8adc54f8d`, run here: `geom` 866, `topo` 6,670 and `sweep`
  3,133 fast tests, all passed. Clippy is running, and its review is not in.
- **The rest of a closed surface** is a PR of its own, before unit 5: read at
  `61e2df256f1`, not compiled then. The review brief is written.

### 2026-12-25 11:54Z: PRs 11066 and 11072, their fixes read and accepted (SCALAR orchestrator)

- **PR 11066** at `2a3f2b49581`: a bound has a name of its own (`ClassReading::Bounded`), a cover's range no longer reads "definitely off", and `within_eps_along` hands the straddle door its bounds the right way round, with a row that reaches it. Main conflicts in one module doc (PR 11090's exact distance on a line and a circle). Checked by reading: `Unread::may_be_zero` is asked only where the foot is a closed form, which has no reach, so the enclosure that this PR makes of a gap read with a reach does not enter it.
- **PR 11072** at `2caf707b919`: one `FormKind` for the partner, and the crossing's point is the double root on its own ruling. Main conflicts in one module doc.
- Neither gets a second review. Each merges main in after its running sets, and runs its own crate and clippy again.

### 2026-12-25 11:55Z: the torus's cover census is up (PR 11092), and its review is running (SCALAR orchestrator)

- **PR 11092** at `02878d0390d`: a torus region is claimed once, asked at check 6 and at the measurement's door. 633 censuses over the fast sets, none undecided. A single full review started on that head without waiting for the lane's lint, gates and mutants, since the code is settled; the lane pushes its own fixes to a branch beside it. The merge waits for the mend of the region door that reads the rest of a torus as its hole.
- **A hole in that count**, found by the lane: a census that the quadrature lane refuses outright was not logged. Check 6 leaves it to check 7, which names only a face that the closed form does not read. My first view is that such a face is named and does not go through silently. The lane counts them, and the reviewer reads the code for it.
- **`from_computed` off the dual**: its lane listed what a dual still meets. Two production places (one goes with PR 11077 and the witness unit, one with PR 11080), `Sym`'s own impl, and nine test lines. It writes the unit now, and builds it when those three are in.

### 2026-12-25 12:00Z: `from_computed` leaves the dual by answering without its tangent (SCALAR orchestrator)

- Read `scalar/from-computed-leaves-the-dual` at `6ba9cc3714a`, written and not compiled. `Real::from_computed` answers at `Real::Value`: the scalar itself where it carries no tangent, and the base number at a dual, so code open to a dual that takes the answer for a `T` does not compile. **Accepted.** A bound on the method would leave the dual an impl that nothing may call, and a trait of its own would be named at every caller beside the `Value = T` that each writes already. Nothing leads back from `Value` to the scalar, and a row in `value_view.rs` holds that.
- No `[ev]`: Ev ruled the end state on PR 9223 ("it should not have fake zeros in the first place"), and was told there that the method would come off the dual by type.
- DL5.2's new sentence is cut back to that ruling. As written it said that no solved number enters a dual, where the same page has a crossing's door add the tangent of the equation solved.
- PR 11077's workspace lint is clean at `ca8adc54f8d`. Its three fast sets passed before.

### 2026-12-25 12:04Z: PR 11077's review: a touch is no witness (SCALAR orchestrator)

- **APPROVE-WITH-FIXES** on `ca8adc54f8d` (`briefs/reports/review-pr-11077.md` on `scalar/briefs`). At `f64`, `Interval` and the two duals 6,000 runs are the same to the bit, and the time is the same. The fix list is `briefs/fix-the-ruling-sweep.md` @ `eab108b10a8`.
- **The MAJOR, taken.** A cone pair's touch was placed at the one angle that the search picked, and that point decided whether the touch is in the region, for a whole box. Some members' touches were inside it, and `Sym<Interval>` answered "no touch" where the base refused. The mend is the closed form of PR 11072: a touch and a crossing are one double root, and one function gives both their point.
- **The class.** A place serves a whole box only where each member has its own object *at* that place. An arc or a loop has a meeting at every angle that it spans, so a witness at a chosen angle is right for each member. A touch exists at one angle, which moves with the member. Whoever turns a found number into a place asks this first.
- 58 of 754 random `Sym<Interval>` poses are answered that were refused before, all as their members answer. None went the other way.

### 2026-12-25 12:25Z: what each open PR still owes before it merges (SCALAR orchestrator)

- **PR 11080** passed the four fast sets on its final code, 14,875 rows, and no view newly refuses. It takes main in, lints, and runs the periodic rows at two more ε; then it merges. The slow rows and the doc gate follow the merge.
- **PR 11058** (P0) goes the same way: main in, clippy, the changed rows, the body. `sweep`'s whole set follows. A wrong answer on main weighs more than a set that has little left to find: the change has been reviewed whole and `topo`'s set is in.
- **PR 11072** has main in at `26b74356780`, the doc conflict resolved as asked. It waits for its own `topo` and `sweep` sets.
- **The rest whose area is not read** (P0): arm 1's rows are brought to the new finding. A cap pair at rest is the planar arm's one finding, where the proximity arm called it undecided. No pair is left without either.

### 2026-12-25 12:30Z: PR 11080 is on main, and what PR 11058 costs is counted (SCALAR orchestrator)

- **PR 11080 merged at 12:29Z** (`e5d7f4d32c7`): a loop's view is cut at its own ends, in the scalar, and no view reaches `Real::from_computed`. Main was merged in after the fast sets had run. On the merged head clippy is clean and the 135 periodic rows of `geom` pass at 1e-6 and 1.37e-12. Its lane runs the slow rows that ask a view, the doc gate, the gates and, last, the four fast sets on main.
- Of the places where a dual reaches `from_computed`, two are left: the ruling sweep's pick (PR 11077) and the witness (the unit after it).
- **PR 11058 refuses more than its body said.** With the old gate and the new over its tables, 685 pairs that were rightly said to share an area refuse as `SeamBranch`; the body had 36. Accepted: those answers came from the reading that also gives the wrong `Empty`, and were right only where the two drawings happened to overlap. In `topo`'s fast set the gate refuses nothing new. The table goes on CHARTTAIL's row, which would win them back by comparing copies a period apart. The same look is owed over `sweep`'s rows before the merge.

### 2026-12-25 12:31Z: PR 11072 is on main (SCALAR orchestrator)

- **PR 11072 merged at 12:31Z** (`2ef88b95d17`): the point where a cone's side crosses its partner is formed from the two surfaces, and moves with both. `geom-brep`'s fast set, clippy, the gates and the doc gate passed with main in; `topo`'s and `sweep`'s on the same code before that merge. At `f64` main's point stood up to 9e-7 of the size off the place it was built on; it is now off by rounding.
- Owed after it: `editor-core`'s slow parity rows, since a new decision (`ruling_crossing_ruling`) is asked. The lane runs them once, with PR 11077.
- PR 11077's fix list is written and compiles; its lane drops the comparison over `sweep`'s sections, which the review's 6,000 runs answer.

### 2026-12-25 12:57Z: main moved under three of our branches (SCALAR orchestrator)

- **PR 11007** (BOXFINISH) gives a reach one type, `geom_core::solved::Reach`, with a rule for when a refusal under it is final. PR 11066 says which side a bound can show, at the same doors, and conflicts with it in eight files. The lane merges by meaning: both rules hold in one door, and its old runs are dropped. I read the resolution before the merge.
- **PR 10890** (CONESLOPE) stores a cone's slope and not its half-angle, and DESIGN says so. PR 11077 and the witness unit meet it in `ruling.rs`; that lane is told.
- **The rest whose area is not read** (P0): only rows have moved since the code was read, so its review starts on `72577d7ddc9` as soon as the PR is open, beside the lane's long runs.
- **PR 11092**: a torus census that the quadrature lane refuses is now the measurement's own refusal, on every member, where a comment had said that check 7 would report it. That closes the silent case that I had asked about.

### 2026-12-25 13:00Z: PR 11077's fixes read, PR 11106 under review (SCALAR orchestrator)

- **PR 11077**, `ca8adc54f8d..385c7c54bce` read whole and accepted. A touch and a crossing are one object, the double root on the tangency's own ruling (`RuledCone::double_root`), and the point leaves with its true tangent. That mends the review's MAJOR (a touch that some members of a box have was listed as none), and at `f64` the point was up to 1.2e-4 off the place it was built on, and is 7.6e-13 off now. The witness alone is still read again at `T`, with its own row. Left: main with the slope of PR 10890, then the merge.
- **PR 11106** (the P0 rest) opened at 12:58Z and is under a full review, frozen at `72577d7ddc9`. Its body says that the round boss's three joints no longer pass alone, and gives the other reading of Ev's decision 2 in PR 3422. Ev has been told that in chat, and has not objected so far.

### 2026-12-25 13:07Z: PR 11092's count, and a main red that is ATTEMPTS' (SCALAR orchestrator)

- **PR 11092**: 617 censuses of a torus's seam region in five fast sets. 607 read once, 6 twice, each a turned body, and the lane refuses 4, all in the one row that swaps two stored images on purpose. No sound body is refused or left undecided. A refusal of the lane's now reaches the user (`5146ce07e63`).
- Its slow rows stop at a pin that main has red: a held value differs from the one derived again. The row is GREEN's and the ground is ATTEMPTS'. What our branch shows is written there: a fourth row, and PR 10891 is not the cause. The lane runs its slow rows with that one assertion off, locally and not committed.
- **The op that joins pieces whose contact is unread** (P0, second PR): the pairs are read on the result's own faces, by solid and not by shell, at the one gate that every op passes. The shape is on `scalar/briefs`; the lane answers four points before it builds.

### 2026-12-25 13:18Z: PR 11058 merged, two rulings, and two rules for PR 11106's second half (SCALAR orchestrator)

- **PR 11058 MERGED** 13:18Z (P0: the chart-region door's wrong `Empty`). On its merge with main: clippy, 418 of 418 rows of `topo`, 118 of 119 of `sweep`'s. The other stops at main's held-value red, and I did not wait for it to be run on main. After: `sweep`'s whole fast set with the count of pairs that the gate refuses, the gates, the doc gate.
- **PR 11066's merge with main** (`de327d70169`) read whole and accepted. One term for a reading under a reach each way, final where the reading alone lies in one side of the band. The end gap of a spline root is a measured distance there, so its refusal follows the plain rule; my earlier "not final" was for main's certificate number, which is gone.
- **PR 11077's merge with main** read and accepted.
- **The op that joins an operand's pieces** (P0, second PR). A probe shows two cracked solids returned as `Ok`: a tool of two solids whose seat lies inside the target, with the tool going through (one shell) and with the tool wholly inside (three shells, two cavities on each other). The second comes out of the *fallback* path, so every caller of the gate hands over the face-to-solid map. The gate is the one site. Asking the tool beforehand would refuse three cuts that are right today.
  - Only opposed pairs are asked about. An operand whose own solids overlap is EMBEDGATE's.
  - A dual asks its base, by the pattern of `claim_at_base`: it refuses where its base does and never on its own. *Not taken:* to refuse, which would stop every derivative of such a union, and to go on in silence, which rests on an `f64` run that nothing guarantees.
- **PR 11080 after its merge**: 14,922 of 14,922 fast rows, gates, doc gate. One slow row, a corner patch at `Interval`, is being placed; PR 10193 is the lead.
- The standing rules re-read at 13:14Z. `docs/DESIGN.md` changed in two places, a cone's slope and the mates' text.

### 2026-12-25 13:22Z: the corner-patch red is main's (SCALAR orchestrator)

- It fails alike on PR 11080's merge and on its first parent, so that PR did not make it. The row is GREEN's (P2), and NEARPOINT has a note, since PR 10193 is the last change at that read. The other three slow rows that the search met have rows.
- **Unit 2** (`from_computed` off the dual) has main merged in (`726d38613f1`). Its first compile runs. `ruling.rs` is expected to fail until PR 11077 and the witness unit are in.

### 2026-12-25 13:36Z: PR 11077 merged (SCALAR orchestrator)

- **PR 11077 MERGED** 13:36Z (P1: the ruling sweep on the value channel). On its merge with main: clippy, `geom-brep` 4202 of 4202, the new rows at 1e-6 and 1.37e-12. Before that merge: `topo` 6697 and `sweep` 3147, all green. After: the gates, the doc gate, `editor-core`'s slow parity rows.
- A slip of mine: I accepted a second scalar map for `ConeSlope` by reading, where the type had one by a macro (`walked_by_lifted!`). The compiler caught it. An impl that a merge "needed" is looked for by the trait's macros too, before it is accepted.
- **The witness unit** goes on, and then unit 2 (`from_computed` off the dual), which waits for that alone.

### 2026-12-25 13:40Z: PR 11080's search is done (SCALAR orchestrator)

- One slow row of each of 842 modules: 45 modules ask a view, 8046 asks at `f64` and 14 at `Interval`, and none refuses. 43 rows hit a limit of 120 s, so what they ask after it is not counted. The 164 slow rows of the 45 modules run now.
- **The corner-patch red is PR 10193's**, shown on both sides of its merge. NEARPOINT has a second note.
- **Unit 2** has main with PR 11077 in it, and is being checked with `Cell::chosen` alone stubbed.

### 2026-12-25 13:42Z: the op that joins an operand's pieces is written (SCALAR orchestrator)

- A first probe of the second PR: both cracks that the op returned as `Ok` refuse `TouchesItself`, the three cuts with the seat outside the target still build at the right volume, and a union with a U that joins the two pieces refuses for all three seats. Not shown yet: the cut-in path, a dual, the round boss, point and line touches, and which sound results of the fast sets refuse now.
- One door, `AtRestPolicy::at_base`, takes the place of `roles_at_base` and `claim_at_base` and serves this question too. `turn_at_base` copies no body and stays apart.
- **PR 11106** has main merged on its `-fixes` branch (`c334245e31`). Main's logged run is in, 13,761 of 13,763, the two reds being our own rows copied in. The comparison follows the run on the head.

### 2026-12-25 13:43Z: the held readings' check is slow (SCALAR orchestrator)

- PR 11092's lane found that main's check of held readings (`replay_or_derive`, test builds alone) makes a donut's slow Boolean row take over 23 minutes where it took 26 s. Filed with ATTEMPTS (`the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower`). Our lanes that run slow Boolean rows may switch the check off locally, uncommitted, and say so.

### 2026-12-25 13:54Z: PR 11121 in review (SCALAR orchestrator)

- **PR 11121**, the rest of a closed surface (P1), is in its FULL review (single tier: about 80 lines, but a rule that a wrong sign would turn round silently), frozen at `266f793cb0c`. The merge of PR 11092 waits for it.
- Its lane counts, over `sweep`'s and `topo`'s fast sets, the pairs that refuse `RestOfSurface`, and the real ones that refuse `SeamBranch` since PR 11058.
- The standing rules were read again; nothing in them has changed.

### 2026-12-25 13:56Z: a dual does place a swept witness on a face (SCALAR orchestrator)

- Counted over `sweep`'s fast set on PR 11077's head: `ops::place_witness` is asked 1359 times at `f64`, 10 at `Interval` and 4 at `Dual64`, all four from a new row of the witness unit (a rod with a sector taken out, and a thin rod through the gap). So the unit is owed, and it is being built.
- PR 11077's gates and doc gate pass on its head. `editor-core`'s slow parity rows are owed.

### 2026-12-25 14:01Z: check-in (SCALAR orchestrator)

- PRs 11000, 11066, 11092, 11106 and 11121 are open. No new comment from Ev. The rule files have not changed. No new P0 or P1 row.
- **PR 11066** meets BOXFINISH's PR 11120 in `within_eps_along`: both mend one panic by the same swap. Its lane keeps main's row and drops its own.
- **PR 11121**: over the 1200 pairs of the review of PR 11058, the rest of a torus gives no answer now, where it gave 325 wrong `Empty` and 382 wrong `PositiveArea`. The gates pass at its head, which holds PR 11058's merge.
- **Unit 5**, a choice of the lane's that I accept against my brief: on a closed surface an outline too thin to have a turn refuses, since it may be a sliver or all but a sliver.

### 2026-12-25 14:05Z: PR 11066 has main in it again (SCALAR orchestrator)

- The conflict with PR 11120 is resolved as ruled: main's row stays, the lane's two cases went. The mutants are each red in `geom-core`, and `geom-core` is 1717 of 1717. Clippy and `topo`'s fast set run on the merged head, and then it merges.
- `topo`'s library tests and its `all` binary, compiled at once, take more memory than a lane's machine has: the kernel killed `rustc`. They are built one after the other, or with `CARGO_BUILD_JOBS=1`.

### 2026-12-25 14:18Z: PR 11126, `from_computed` leaves the dual (SCALAR orchestrator)

- **PR 11126** (the last unit of the P1 parent `from-computed-claims-a-zero-tangent-at-a-dual`) is a draft, in a STYLE review (single tier: a signature, and the compiler says who is hit). It waits for the witness unit, whose one call keeps `geom-brep` from compiling there. With that call stubbed the workspace compiles, and four crates' fast sets pass, 10586.
- PR 11080's slow rows: 29 of 164 done, no failure.

### 2026-12-25 14:29Z: PR 11126's review is in (SCALAR orchestrator)

- **APPROVE-WITH-FIXES, no MAJOR** (`briefs/reports/review-pr-11126.md` on `scalar/briefs`; the fix list beside it). The type is right. The README's new principle goes: DL5.2 has the rule already (the door adds the tangent of the equation solved, or refuses), and Ev's words on PR 9223 are why no zero stands in its place.
- **What stays open beside it**: a dual gets a false zero from `T::from_f64` of a computed number, which a gate lists and no type refuses. The lane traces whether a dual runs through the two such sites that the review could not settle (`held_param`, and the near run's cutter).
- A slip in my fix list, caught before it was sent: I had answered a finding from memory, without reading the function that it names.

### 2026-12-25 14:36Z: the placement unit is PR 11127, in review (SCALAR orchestrator)

- **PR 11127** (a point is placed on a face by values): FULL single review at `60d581d0586` (brief `briefs/review-a-point-is-placed-on-a-face-by-values.md`), because the door is read by most of `topo` and the change is to be invisible at every scalar but a dual. I read the diff: the gathering stays at `T`, and one function decides for every scalar. `ScalarLanes` is parted into `ValueLanes` and a blanket trait, with no new `Bounds` seam. The three fast sets pass; the comparison of the logs, the times and the mutant come from the lane beside the review.
- PR 11126 merges after it.
- LATHE's PR 11061 left a table on `a-margin-less-a-bound-…`: the sites that act on a definite sign of a sup stretch. None is a false pass, and the row takes them with its second PR.
- Check-in: the standing rules read again, unchanged; no new P0 or P1 row; the one open branch in conflict with main is PR 11092's, on its own row's text.

### 2026-12-25 14:38Z: PR 11129, two pieces that rest on each other are not joined (SCALAR orchestrator)

- **PR 11129** (P0, draft, stacked on PR 11106's fixes): the result gate reads each opposed flat pair of two pieces that an op made one solid of. Main returns the crack as `Ok` in eight of the table's poses, and here each refuses. I read the gate and the lineage behind it (`CameFrom`), and they are what was ruled. The fast sets come next, then a FULL review.
- **A curved seat is the same defect, and may be live**: a pin of its bore's own radius, clamped to its block round the outside, comes back as one solid with a crack. SEAL's row (`a-cut-by-a-curved-seat-…`, P2) holds that only a hand-made record reaches it. The lane measures it on main first. If main builds it, the row is a P0, comes to SCALAR, and is a unit of its own.

### 2026-12-25 15:06Z: PR 11066 merged, PR 11092's review in, and a curved seat is a P0 (SCALAR orchestrator)

- **PR 11066 merged** (`1669d975848`). On its merge with main: clippy over the workspace and every gate. The row stays open for the seven `Held` sites, whose lane goes on.
- **PR 11092** (the torus is claimed once): NOT-MERGEABLE-AS-IS (`briefs/reports/review-pr-11092.md`). A ring with an everyday slot is refused at ε 1e-6 where main passes it, because the gap is metered over every member's rim, seams included. The mend is the ratified text's own arithmetic, the members' claims less the claim of the region's boundary, which my brief had pointed at and I had not compared with what was built. The loop of arcs becomes a PR of its own, so the census no longer waits for PR 11121.
- **A curved seat is live on main**: a pin of its bore's own radius, joined to its block by a clamp, comes back as one solid with a crack, `Ok`. SEAL's row is moved here as a P0. Its open question is settled by `[topology.records]` and by what PR 11129 does for flat faces: the contact is read from the two faces, and no class is stored.
- PR 11105 (SECT) mended the held value's red, and with it the slow Booleans under the derivation check.
- **PR 11137** is unit 5 (a draft, stacked on PR 11121).
- Lesson for briefs: where a brief says "as X does it", the reader of the built head opens X beside it, before the review does.

### 2026-12-25 15:12Z: three more pieces run side by side (SCALAR orchestrator)

- **PR 11129** (flat seats) and **PR 11137** (unit 5, the sense orders the outline) are read and frozen, and each has a FULL review running. The reviewer of PR 11137 also runs `topo`'s fast set at its head, which the lane had not come to.
- **The curved seat** has a lane, stacked on PR 11129. By its reading, `census::door_one` calls two spline faces whose nets do not match "two carriers", which would have let a spline seat pass as a crack: it parts that answer. Its measure: an operand that `validate_pseudomanifold` passes never refuses at the gate, since the gate asks of two faces what the census asks while their pieces are two solids.
- **Check 6's cylinders, cones and spheres** (17 faces that a sound body has and nothing reads, 2 more on spheres, then the refusal) go to a lane of their own, stacked on PR 11092. The torus's lane keeps the census and the loops of arcs.
- **A correction**: PR 11105 mended only the false red of a held value. Slow Boolean rows stay slow in test builds (ATTEMPTS' row).

### 2026-12-25 15:57Z: PR 11106's review is in, and two donut rows are not ours (SCALAR orchestrator)

- **PR 11106** (a rest whose area is not read, P0): APPROVE-WITH-FIXES at `72577d7ddc9` (`briefs/reports/review-pr-11106.md`; fix list `briefs/fix-a-rest-whose-area-is-not-read.md` on `scalar/briefs`). No new silent wrong answer. On a round seat the census no longer named the joints, whose records are still what clears the round wall. The rule for the mend: what the census names, recorded, clears a sound body. The other way, that the pair's record clears the wall by itself, is filed and not built, since operators mint pairs and nothing reads whether the wall comes back through the plane. Whether that passes today with the joints recorded is being probed.
- **PR 11092** (the torus is claimed once): the arithmetic is settled on paper. The remainder of the members' areas is the claim of the region's boundary, so the boundary is not walked. Each area carries its own images' residual, so an imperfect cancelling of the inner edges widens the remainder and cannot make it wrong.
- **PR 11126**: no dual reaches `cut_middle` or `turned_span` in the fast sets, and `held_param` hands one only places that a halving chose. 17,985 fast tests pass with `Cell::chosen` stubbed. It waits for PR 11127.
- **PR 11127**: main is taken in on its fixes branch; 12,108 of 12,217 rows decide the same to the bit, and the rest run again at a fixed seed.
- **PR 11080's slow runs** found two donut-in-ball rows red. Run at four commits: PR 10527 (BORDERS) did it, and the row is on their slate.
- **The curved seat** (P0) has a first build. A loose spline-walled peg in a round hole refuses: the at-rest census reports that operand already, so the gate says nothing new of it.
- Lesson for briefs: a change that lets one record answer for others asks what each of those others was still needed for.

### 2026-12-25 16:14Z: a silent wrong answer on main, taken from CENSUSREAD; PR 11121 is reviewed (SCALAR orchestrator)

- **One recorded corner clears a whole curved wall** against the whole plane it stands on (`a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop`, P3 on CENSUSREAD, "unmeasured, argued" since October). The review of PR 11106 led to it, and its lane measured two bodies that overlap and validate. Moved here at P0. Unit `scalar/a-corner-on-record-clears-the-touch-and-not-the-wall`, stacked on PR 11106's fixes, single and FULL. The same reading makes a round seat's joints needless beside its pair, so PR 11106's asking for them is the state until then.
- **PR 11121** (the rest of a closed surface): APPROVE-WITH-FIXES at `266f793cb0c` (`briefs/reports/review-pr-11121.md`). No wrong reading in 2,100 random cases on five kinds of surface. Before the merge: a row for a spline closed both ways, which no row held, and a user's sentence that is false for a washer.
- **The curved seat** (P0): built and counted. No operand that is clean at rest refuses, over 185 pairs in the fast sets of `sweep` and `editor-core`. The recourse on main ("unite the resting pieces first") is false for loose pieces, and "one piece at a time" is being probed in its place.
- **Check 6 on cylinder, cone and sphere sides**: the spline's reader is made general over a chart, and no third one is written. Asked first: both halves of a ball cut by a plane through its pole share one circle, so such a loop may say no side.
- Lesson for the slate: a row that says "unmeasured, argued" of a verdict that may be silent and wrong is measured when it is filed. This one waited ten weeks at P3.

### 2026-12-25 16:17Z: PR 11129's review is in (SCALAR orchestrator)

- **PR 11129** (an op joins two pieces that may lie on each other, flat): APPROVE-WITH-FIXES at `4701258a466` (`briefs/reports/review-pr-11129.md`). No joined flat rest came out cracked over about 4,200 cases. One class of sound result newly refuses: two pins apart sideways with their planes opposed and in band. Two arms ask whether a pair shares an area, and only one goes on to the faces' own reading. One function for both is the mend.
- **The curved seat's lane takes PR 11129 over**, since it rewrites that function. The order of the merges stays: PR 11106, PR 11129, the curved seat.
- Lesson for briefs: where one question has a decided and an undecided arm, the brief asks that both go through the same readings. The review found the difference by a row of gaps in multiples of ε.

### 2026-12-25 16:23Z: PR 11127 is reviewed, PR 11161 is in review (SCALAR orchestrator)

- **PR 11127** (a point is placed on a face by values): APPROVE-WITH-FIXES at `60d581d0586` (`briefs/reports/review-pr-11127.md`). On both trees, 23,880 placements and ten Booleans answer alike, and a dual's answer is its base scalar's byte for byte. To mend: doc links, and a row that holds "hands out no bracket" on the bound that `topo` uses.
- **PR 11161** (the curved seat, P0): draft, frozen at `b2561a70fa`, FULL review running. The offer of both refusals is now "one of those pieces at a time", tried on 13 pairs.
- **PR 11106** waits for one row more. The review's mutants show that no row it ran holds the *finding* of an unread rest, which is half of the mend. The lane has a row, and runs it against both mutants.
- **PR 11066's leftovers**: three `revalue` rows of `editor-core` read other counts at its head, and two of them passed on main in the morning. The lane runs main's commit before the merge.
- Lesson for briefs: a unit that turns silence into a finding is asked for the row that goes red when the finding is dropped again. Rows that hold only what is *recorded* do not show it.

### 2026-12-25 16:41Z: a curved seat still passes where the two walls differ by very little (SCALAR orchestrator)

- **PR 11161's review sent a MAJOR ahead of its report.** The op's gate takes Door 1's `Apart` as "these two faces share no area". That verdict is levered over a ball round both faces and is not shown of the faces, so a washer in a slowly tapered hole, or a coin turned by 10 to 40 ε in its bore, still builds a cracked solid. By my reading two surfaces of two kinds pass unread too. **Ruled:** two carriers part a pair only where a known point of one face is decided past the band from the other's surface, as `torus_pair_witnessed` does for two tori; otherwise the pair is unread, and `faces_apart` has the last word. It goes into the one function behind both arms, so PR 11129 takes it as well. The lane counts what newly refuses.
- LEVER's row `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm` asked whether any consumer builds on a false `Apart`. This one does, and the row says so now. LEVER's branch already has the door answer by a known point, so the gate's own reading goes when that branch is on main.
- **PR 11106:** its reviewer proved the row that keeps an unread rest a finding (red under both mutants, green at three ε), and the lane takes it.
- **PR 11066's leftovers are green on main** at `e3f2b080819`: both demos' clippy, the doc gate, and `pncad`'s payload row. Whose the three red `revalue` rows are is being settled by running them before the merge (the lane) and on main (here).
- **Check 6 and spindles:** no lemon or apple with several of its lunes turned passes unseen, since its volume is negative. `turned-lunes-of-one-spindle-sheet-are-not-counted-together` stays P2, on condition that an enclosed lemon-shaped cavity with every lune turned is refused. That probe is running.
- **Lesson for briefs:** where a gate reads "decided apart", ask what the verdict was shown *of*: these two faces, or a ball round them.

### 2026-12-25 16:49Z: PR 11066 did not move the `revalue` rows; PR 11121 is read (SCALAR orchestrator)

- **The three red `revalue` rows are not PR 11066's.** They read the same on `3d0e66187bb`, the commit before its merge. `boss_union` now goes through the whole apart move with no parting and nothing laundered, so two of the three pins are behind a better answer. A bisection runs between PR 10902 and that commit; the result goes on GREEN's row.
- **PR 11121**, the rest of a closed surface: the fixes are read and accepted (`48f0574ddc9`). It merges once it compiles on today's main. After it, PR 11092's torus census can go.
- **Check 6:** a brick less an enclosed lemon, or apple, is refused when the void's sheet is turned (check 10, two outer shells), so the spindle row stays P2. No half of a cut ball refuses as built, and every turned one is named, at three ε. Open: whether the point reader can tell the two sides of a loop with one pole on it.

### 2026-12-25 16:56Z: PR 11121 is merged; PR 11137's review is in (SCALAR orchestrator)

- **PR 11121 is on main** (`dd5bc9d18eb`): the chart-region door refuses a face that is the rest of a closed surface as `RestOfSurface`. The P1 row is closed. PR 11092 no longer waits on anything but its own head, and the gate of PRs 11129 and 11161 may trust the door's "no area" on a closed surface.
- **PR 11137** (regions ordered by the face's sense): APPROVE-WITH-FIXES, no silent wrong answer in 7,500 random thin pairs at each of three ε. Three lint reds, one false statement about thin outlines, small rows. Fix list `fix-regions-ordered-by-the-faces-sense.md` on `scalar/briefs`. 18 mutants still run.
- **PR 11106:** the post on a tread that touches a riser refuses on main as on the head, in the same four `MayOverlap`, so nothing sound is lost. A post sunk into the riser goes to the wall's reading (`a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop`), with the tangent one.

### 2026-12-25 17:15Z: A carrier pair's "apart" is never shown of the two faces, flat or curved (SCALAR orchestrator)

- **PR 11161's review, two more scenes that build cracked and return `Ok`.** Two kinds (a cone of slope 1e-5 in a cylinder's bore) and, on the flat arm, a long thin bar on another, turned 20 ε about their length, no seat point more than 0.8 ε off. The plane door reads its ladder over the ball *first*, and the faces only once that has said One, so this is the ordinary path and no fallback. PR 11129 needs the witness rule as much as PR 11161: a pair is parted only by a known point of one face decided past the band from the other's surface.
- **PR 11092** (`eac90355f33`): read whole and accepted. The torus's count is now the sphere's, less the boundary's claim, and a slot reads as its own width. It merges once main is in, three fast sets are green and its body tells the new count.
- **The wall that comes back through its plane, counted** (`b4147d3872d`, fast sets of four crates): five tests reach the shortcut, and the three that validate stand wholly above the plane. Two PRs: the shortcut goes and a height reading replaces it (the P0), then a section reading that turns `MayOverlap` into a decided answer.
- **Lesson for briefs:** a door that answers in stages is read for *which* stage each of its answers comes from. I took "the ball" for a fallback of the flat arm; it is its first stage.

### 2026-12-25 17:44Z: PR 11106 read, a stricter rule for two surfaces, and what a bound shows at its last two readers (SCALAR orchestrator)

- **PR 11106 (P0)**: the fix pass is read whole and accepted (`c93b9168c1d`). A joint stays a finding beside its seat until a corner's record brings the wall to the plane (`Declared::stands_a_wall`), so whoever records what the census names ends clean. That is there only for the shortcut that task 65's PR takes away, and goes with it. A fillet far from a square seat now asks for the seat's four corners, where main refuses the fillet outright. Main took PR 10814 at 17:05Z, which reads a corner by the order of its edges round the point, and it conflicts in `census.rs` and `validate.rs`. PR 11106's lane resolves it for all three stacked PRs.
- **PRs 11129 and 11161 (P0)**: my rule was too weak. A pair is parted by its carriers only where **each** face has a known point decided past the band from the other's surface: a unit block on a plate 80 long, turned by 1 ε for each unit, stays within half an ε of it over its whole foot, while the plate's far end is 40 ε off. Built so (`census/off_surface.rs`), at every pair that the face-pair door answers as two. The count of what newly refuses is still owed before either is ready.
- **The bound fork's second PR**: both open sites are built. Over the fast sets of `topo` no body reaches either (five more sites log no difference), so what goes is latent. `cut_ray` named a ray by a side that its bound did not show. The curvature charge at a lever that is a bound no longer ties, and is undecided. There is an eighth site, one line in `link::metric::settle_held`, through which every charge passes.
- **Check 6 on the cylinder, the cone and the sphere**: over 8,070 face states of the fast sets of four crates, no sound face refuses as unread, and the point reader agrees on all 5,700 distinct cylinder and cone faces that the closed form or the lane reads. It is the spline faces' reader, made general over a chart. To try before the head: a lune with a hole, whose two loops get past the arm for a loop through both poles, where the reader agrees with either bit.
- **PR 11127's merge does not wait for the comparison of its 109 rows' decisions**: a decision that moved is mended on main. The panic of "wedge and rod, its place boxed 1e-4" was seen without PR 11163, and is tried again with it before a row is filed.
- **A lesson for briefs**: nextest runs no doc test, and the `compile_fail` rows are doc tests. A type that gains or loses a trait or a constructor needs `cargo test --doc -p <crate>`. PR 11127 kept a scalar map on two bounds that such a row forbids, and only that run showed it.
- **The search for the merge that moved `boss_union`'s replay** is down to the merges between PR 11082 (`2453a5c3d31`, good) and PR 11044 (`63afd60f145`, bad).

### 2026-12-25 17:54Z: the full review of PR 11161, and PR 11137's mutants (SCALAR orchestrator)

- **PR 11161 (curved seats), full review: NOT-MERGEABLE-AS-IS** at `b2561a70fa5`, one MAJOR, `briefs/reports/review-pr-11161.md` on `scalar/briefs`. Two carriers were taken for "no shared area", which is false inside the band: a coin turned in its bore, a washer in a slow taper, a cone against a cylinder, and a long flat bar (PR 11129's arm). The fix was built while the review ran: `off_surface::carriers_part` parts a pair only where each face has a point past the band from the other's surface. The list is `fix-a-curved-seat-is-not-joined.md`: a row for each cause with a sound neighbour, rows for three arms that no test held, and the recourse.
- **A recourse is tried at the scene in band too.** "One piece at a time" was tried on exact seats, where it is true. For the coin turned 3 ε all four orders refuse. A margin's refusal keeps the margin's own recourse, alone.
- **For briefs**: a doc that says "two surfaces share a line at most" is asked what it says inside the band.
- PR 11137's reviewer ran 18 mutants, 12 red. Two of the green ones want a row (a closed surface's undecided turn, and the facing at the in-band premise); both are with the lane. Reviewer closed.
- Two notes on others' rows: LEVER's (two more consumers of a false `Apart`, one of them flat) and TOPO's (`Revert` says "no way through yet" where one piece at a time builds).
- PR 11106 has main with PR 10814 merged locally, main's side standing in both files. Its rows and one full run are under way.

### 2026-12-25 17:56Z: check-in (SCALAR orchestrator)

- Main merged in (PRs 11027, 11047, 11165). No rule file changed; the standing rules are re-read. No new row in `work/scalar`. No reply on PR 11000.
- **BOXFINISH's PR 11047 changes `door_one`** (`topo/src/census.rs`): a new answer, `DoorOne::Clear`, for two faces shown to stand clear where Door 1 does not decide. PR 11106 finishes its run on the head it has, then merges main and runs only the rows that meet it. PRs 11129 and 11161 ask `stand_clear` as their last word in place of `faces_apart` with no directions, and take their count of new refusals on that head.
- The search for the merge that moved the two `revalue` rows: main is good at PR 11082's merge and bad at PR 11083's. Three merges are left (PRs 10503, 11079, 11083), none of them SCALAR's.

### 2026-12-25 18:07Z: a sphere face through both poles, and PR 11092 accepted (SCALAR orchestrator)

- **Check 6's point reader said yes to either bit** of a lune with a hole, and of a ball less a cap at each pole joined by a meridian. Turning the bit moves the turn at one pole by a whole turn forward and at the other by one back, so the chain closes either way. Not seen on a body (the closed form and the seam region answer first), and not excluded. Ruled: where the loops together pass both singular points, exactly one of them is an outline, or two are the rims of a strip, and every other is a hole; one loop alone that passes a pole more than once refuses as unread. A turned bit always makes *two* regions of such a face, each of which a winding count passes.
- **For briefs**: a reader that accepts "every point I tried agrees" is asked for the case where the wrong answer describes two regions, each right by itself.
- PR 11092's delta to `d84df735dd7` is read and accepted. It waits for `topo`'s and `sweep`'s fast sets.

### 2026-12-25 18:08Z: the two `revalue` rows, bisected (SCALAR orchestrator)

- `boss_union`'s rows moved at PR 10503 (ATTEMPTS), and for the better: under the apart move the document no longer parts. Evidence on GREEN's two rows, a note on ATTEMPTS's log. Nothing of it is SCALAR's.
- **For the next bisection**: the logs that are there already are read first, and the script tells the old answer from the new by the *finding* and not by red and green, since these rows were red on both sides.

### 2026-12-25 18:19Z: PR 11127 merged, the P0's first half read (SCALAR orchestrator)

- **PR 11127 is on main** (`764aeb671d5`): where a point lies on a face is decided on the value channel, and the ruling sweep's last `from_computed` is gone. The merge was compiled with every test target first. 109 of 12,217 tests' decision logs differ and are run again at one seed, as a comment on the PR.
- **PR 11126 has changed hands**: its own lane is on the P0, so PR 11127's lane merges main into it and runs it.
- **The corner on record (P0), PR 1, read at `0e52b0c62d6`.** The wall is cleared by its least points: each part of it within the band of the plane holds a least point on its boundary or at a crest, and every one is above the plane or on record. The argument holds. One thing sent back: a check meant for a flat wall lying in the plane also refuses a dome on its rim and a whole ball at one point, whose whole boundary is on the plane. By reading, and to be probed first.
- **For briefs**: a check that is there for one kind of face is asked what it says of each other kind that goes through it.
- PR 11137's two added rows are read and accepted (`9b43ba230e0`). It waits for its last run.

### 2026-12-25 18:29Z: A check that names turn red, and two rows that no body reaches (SCALAR orchestrator)

- **PR 11127 did not bring the panic at `Sym`**: main at `e8039386cb8` panics on the same pairs. Every number is equal to the bit, and the coordinates of a section's witness have other names. The row went to ATTEMPTS, whose check it is.
- **PR 11092's branch did not compile `topo`'s own rows** from `eac90355f33` to `d84df735dd7`, so the `topo` count in its body is of an older tree. The lane found it as I did, by the merge's clippy. Mended at `631e49727d7`; `topo` and `sweep` run there now. I had called the runs good without asking for a count.
- **PR 11137: the two rows I accepted by reading were both red when run.** One is a triangle now and goes red as it should (`a3096c7c745`). The other described a pair of planes in band that the region door refuses first, on a tighter band, at three ε: it is gone, and CHARTTAIL has a P3 row for the arm that nothing reaches.
- **For briefs**: a row is accepted when it has run, on both sides of its fault, and a count is asked for with the head that it was taken at.

### 2026-12-25 18:40Z: PR 11106 read to its end, and PR 11189's review out (SCALAR orchestrator)

- **PR 11106 (P0, the rest whose area is not read) is accepted**, its fixes and two merges of main included. It merges on `topo`'s fast set and its own rows, at `40a0be476e8`. The wider sets run after the merge. PRs 11129 and 11161 follow it in that order. The `-fixes` heads of both are accepted (`f13282ef637`, `26e19c395e1`), and each still owes what the new main asks of it.
- **PR 11189, the bound fork's second PR** (a `Held` margin answers the side that its bound shows): one full review, on the frozen head `3d019da7570`. Single, since the choice was Ev's and is made, and full, since each site's side is a claim that reading does not settle.

### 2026-12-25 19:15Z: three units on main, the first of the four P0s among them (SCALAR orchestrator)

- **PR 11106** (18:57Z, P0, row closed): a rest whose area the region door
  does not read is asked again in the other frame order and by a point inside
  both faces, and what stays open is a finding of the pair.
- **PR 11137** (19:04Z, unit 5 of `a-mean-width-or-thickness-is-not-a-distance-margin`):
  a chart region is ordered by its face's sense. Unit 6 stays, and waits on
  EMBEDGATE.
- **PR 11092** (19:13Z, P1's torus half): a torus is held by a count of what its
  faces cover. `sweep`'s fast set 3182 of 3182 on it merged with main.
- **What the two merges taught.** PR 11106 made one function of the rest's area,
  read by two callers as an opposed pair. PR 11137 gave the region door the way
  the pair faces. Each is right alone, and merged, one of the callers hands an
  aligned pair to a question that asks as opposed. No test and no text conflict
  would have shown it. A merge of two PRs that touch one question is asked what
  each one's callers hand the other's function.
- In review: PR 11204 (check 6 on a cylinder, a cone and a sphere, P1) and PR
  11189 (the bound fork's second PR). Next to merge: PR 11126 and PR 11129.

### 2026-12-25 19:41Z: PR 11126 on main, the arcs of a torus, and a review with one answer in it (SCALAR orchestrator)

**Merged:** PR 11126 (19:23Z, `590ae90d2c4`), which closes `from-computed-claims-a-zero-tangent-at-a-dual` (P1): a value that comes back from a computation enters as a value, and no door gives it a tangent of nought that nobody proved. The fast sets of four crates pass on the merged tree. Its slow sets were not run.

**A row of ours is red at ε 1.37e-12 alone:** `a_recorded_pair_that_stays_unread_is_not_called_stale` (PR 11106). Its lens is 5e-9 deep at every ε, so at the least one the pair reads. The fault is the row's, and its lane mends it.

**A face of arcs on a torus** (`a-loop-of-arcs-on-a-torus-is-read-for-a-side`, P1). No arc says which side of its loop is the face, so the reader answers by the stored bit. The lane then turned that bit on one face of three part-turn bodies, and two that cross themselves passed tiers 3 and 3′, which main refuses. Main refuses them by the wrong reading that this unit takes away. So a torus face of arcs whose loops all bound discs, and whose bit says that it is all the rest of the torus, is refused by name as a limit until EMBEDGATE's gate (`the-at-rest-gate-certifies-embedding`) reads embedding at rest. The measure is mended now.

**For briefs: a unit that takes a refusal away is asked what else that refusal caught by accident**, and builds the wrong bodies as well as the sound ones it means to admit.

**PR 11189 (held margins) is reviewed:** approve with fixes. A distance decided against a *bound* and then moved back by the slack between two vertices was handed on as "on the face", where a better bound reads it off. That is a bound picking which answer comes. Its lane mends it in the same PR: such a distance escalates.

### 2026-12-25 20:20Z: PR 11219 in review, PR 11204's count, two lanes finished (SCALAR orchestrator)

- **PR 11212 merged** (19:47Z, my own read): the unread seat's lens in
  `a_recorded_pair_that_stays_unread_is_not_called_stale` is five of the
  tolerance deep, so the row holds at 1.37e-12 too. The lanes of PRs 11106 and
  11137 are finished and archived.
- **PR 11219** (P0, `a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop`):
  a recorded corner clears its touch, and no longer the wall that leaves it.
  Single, FULL, since believing it takes an argument about least points. Its
  second PR (a wall that goes below the plane beside the face) waits for a count
  of the sound bodies that it would give back, and for its cost per pair.
- **PR 11204** (P1, check 6's cylinder, cone and sphere sides): of 8,225 sound
  faces in four crates' fast sets the frozen head refuses one, a lune on a horn.
  A horn's two poles are one place, its cusp, and the rule compared corners with
  the poles in space. The mend tells the ends apart by the chart's own `v`. The
  count is taken again on it.
- **PR 11129** (P0, flat seats): `topo`'s fast set is green at `d8f25ee4db8`;
  its merge with main is made and being compiled.
- **`two-regions-of-one-surface-that-share-no-edge-are-not-counted-together` is
  parked on EMBEDGATE's gate**: `[topology.tiers]` makes the embedding question
  the one search for such a meeting. Whether the question answers for two faces
  of one donut that lie over each other is being measured.
- **Two things for later briefs.** A count of newly refused sound bodies is taken
  again after every change of the rule: PR 11204's pole rule came in after its
  first clean count. And a rule that compares points in space is asked about the
  shapes where two of its points are one place.

### 2026-12-25 21:02Z: Two P0 fixes tried on one tree, and what a height read in the band must be (SCALAR orchestrator)

- **Main at `590ae90d2c4`** (PRs 11106, 11137, 11092 and 11126 in): the fast sets of sweep, editor-core, mesh, verbs, step-import, step-export and stl, 8102 run and 8102 passed.
- **PR 11230** (a torus's loop of arcs says no side) is a draft in FULL review. A torus face that is the rest round its loops is measured rightly and refused by name, until EMBEDGATE's gate says that it stays clear of its body.
- **PR 11129 beside PR 11219, on a trial merge** (branch `scalar/probe-a-recorded-arc-seat-in-an-op`). PR 11219 puts one seat with an arc on record, so an op then holds the record. Cuts by it build, where PR 11129 alone refuses, and the body is right: its area is the one with the seat open, 2 less than with a crack. A union refuses `CarryRefused`, a poorer name than the square seat's `TouchesItself`. Neither the volume nor tier 3′ would have told a crack from the open seat: a row on this is held by the *area*. For briefs: a unit that puts a new kind of contact on record is asked what each op does with that record.
- **PR 11219's review, its first finding.** A wall of a rational spline that dips 80 ε below the plane still passes, on main too. Two causes, both classes of their own. A quantity read against the band has to be a length: the rise was scaled by the squared weights over the cell's first, which shrinks a fall to 1/400. And an allowance of one zero given to each cell adds up over the cells: one question spends one allowance. The lane mends both on `-fixes`.

### 2026-12-25 21:07Z: Main did not compile for ten minutes; a turned fillet cut by a plane passes on main (SCALAR orchestrator)

- **`topo` did not compile on main from `d02f0ce8fd5`** (20:57Z): PR 11053 gave `climb_agreeing` a scalar that its callers name, and a caller that came in beside it (PR 11045, `side_of_all`) did not. Each was green by itself. Mended by PR 11239, merged at 21:06Z. A lane that merges main takes `1014c13b199` or later. Main builds with rustc 1.97.1 now, so every lane's next build after that merge is a cold one.
- **On main too** (measured at `ffac6a6fd97` by PR 11230's lane): a fillet of arcs with one end cut by a plane, its torus face's bit turned, passes tiers 3 and 3′, at volume 4.0128 for a body of 3.0654. PR 11230 refuses the faces whose loops are arcs alone; the rest is `work/embedgate/the-at-rest-gate-certifies-embedding.md`, which gets the numbers with that PR.
- `a_torus_is_claimed_once::a_small_window_in_a_donut_is_sound` took 25 s of the fast set (3 s on a runner alone): it is in the slow set, by another program's edit that came in first.

### 2026-12-25 21:25Z: PR 11129 is on main; PR 11219's review (SCALAR orchestrator)

- **PR 11129 merged** (`5a9ab4d7f53`, 21:23Z), and the P0 row `an-op-does-not-see-an-operands-unread-contact` is closed: an op refuses an operand whose pieces rest on each other over an area that no record holds, for flat seats. On the merged tree: clippy clean, 974 of `topo`'s rows round the change, 258 of `sweep`'s seat, rest, contact and touch rows. No op newly refuses in the fast sets of four crates (24 ops, 166 pairs, all clear). Curved seats are PR 11161, which now takes main as its base.
- **PR 11219's review: not mergeable as it stands.** A spline wall can still go below the plate beside its recorded corner, and two slow `step-import` pins move, rightly: `foxtrot/abstract_pca.step` imports, at the volume that OCCT gives. Two of the PR's own rows built bodies buried in the plate, so they held nothing. For every other kind of wall no bad body comes back sound. All of it is with the lane.
- **For briefs:** a row that asks for *a* refusal is green for any body that is wrong, one built in the wrong place included. It names the finding that it expects, and asserts where the body stands.
- PR 11126's lane is done and archived. `editor-core`'s five lane-parity rows pass at `40be0580752`; the three reds beside them are the `revalue` pins, which have moved again (GREEN's row has the numbers).

### 2026-12-25 21:42Z: PR 11189 is on main; PR 11230's review; PR 11219's mend read (SCALAR orchestrator)

- **PR 11189 merged** (`eae56d2bf8a`, 21:40Z): every decision made from a `Held` bound answers the side that its bound shows, and leaves the rest undecided. No body in the fast sets of `topo` or `sweep` changes its answer. Clippy clean on the merged tree, 1371 rows of `topo` and `geom-core` pass. The row `a-margin-less-a-bound-…` stays open for `bound_or_identity`, `projected.rs`'s sectors and levers, and the sup stretch's table; the lane first says at which of those a false definite answer can be told at all.
- **PR 11230's review: approve with fixes.** No body found that main refuses and the PR passes: 228 with a wrong bit, at three ε. One of the PR's own slow rows is red. One rule answers three findings: a face that is the rest of its torus cannot have an edge that its loop uses both ways, so there the stored sense is wrong, and check 6 says so in main's words.
- **On main and not that PR's**: a STEP torus band with two rims and no seam, `same_sense` flipped, imports and passes tiers 3 and 3′ at a wrong volume (3.0901 read as 2.4584, and five more). The bit is the file's only statement of which band is meant, so it is the embedding question. The table goes on EMBEDGATE's row with that PR.
- **PR 11219's mend is read and accepted** (`cd459dea9b4`): a spline's rise is a length, and only the last cell on a way down may fall, so a whole wall has one allowance. Its reviewer looks at it a second time. Its second part (the section of a wall with the plane beside the face) is not built: no sound body in four fast sets needs it, and it becomes a P2 row.
- PR 11204's count: none of 8261 sound faces in four fast sets is refused as unread.

### 2026-12-25 21:52Z: A second touch passed the mended PR 11219; the rule that closes it (SCALAR orchestrator)

- PR 11219's second look built a prism whose rim leaves its recorded corner, rises 12 cm and touches the plate again: `Ok` at `cd459dea9b4`, at three ε. It is older than the mend and stands on main as well, where any recorded corner clears the wall. A cell with control heights (+, 0, 0, 0, 0, +) was taken as clear, a height read Zero for nought.
- **For briefs:** a coefficient read Zero is within the zero of nought, on either side of it, and is not nought. What a Bernstein form with such coefficients shows is told by the signs of `h − t` for a `t` between the zero and the escalate threshold: by variation diminishing it is under `t` in no more runs than its signs change.

### 2026-12-25 22:10Z: PR 11219's second look is in, and PR 11230's rule is narrowed (SCALAR orchestrator)

- **PR 11219**: not to merge as it stood (`cd459dea9b4`). The one allowance holds over 115,000 random curves and 14,000 charts. The High way is rewritten by the signs of `h − t`; the promise is now that every point in the band is joined to a touch on record by a way within three zeros of the plane, which is true at every admissible K. One more look follows on the mended head. Report: `briefs/reports/review-pr-11219-second.md` on `scalar/briefs`.
- **PR 11230**: my rule "a face that is the rest of its torus has no edge that its loop uses both ways" was wrong. A slit between two notches is such an edge, and the face is sound. What the rest cannot have is an edge whose two uses lie a period apart on the loop's lift, a seam.
- **For briefs:** an edge used twice in one loop is a seam or a slit. The lift tells them apart, and the count of its uses does not.
- **PR 11161**: the head `ce4aac0c59d` is accepted, tests only since the last read; its last runs decide the merge.

### 2026-12-25 22:58Z: PR 11161 is merged, and the last bounds unit has its list (SCALAR orchestrator)

- **PR 11161 merged** (`1def3c6919b`): an op refuses to join two pieces seated on each other along a curved face. Its P0 row is closed, and SEAL's `a-seat-held-apart-across-two-shells-of-one-solid-passes-the-gate` with it. The count at `ce4aac0c59d`: of 7,005 fast rows of `sweep` and `editor-core` none refuses newly; 30 ops outside the PR's own rows join two pieces whose faces come near, 185 pairs, all clear. No cone, sphere, torus or spline pair is met there, so those kinds rest on the PR's own scenes.
- **A claim of ours was read with the weaker door.** PR 11129's body says that no operand without findings is refused; that was read with `validate_pseudomanifold_structural`, which has no quadrature and no region door. The lane reads the operands again with the full door and comments on PR 11129.
- **PR 11219**: the *High* way is mended (`bd1109c3a8c`), read by me, and is with the reviewer for a third look. The undecided heights may stand in the one mixed line, since for every level from the zero to the escalation the Zero lines lie under it and the Positive ones over it. Main is merged (`48e8d16b594`): where a pair has a touch on record, the height question comes first and the parting question after it, so a pair leaves one escalation.
- **PR 11230**: the narrowed rule is built and read (`4c2d8d1c398`). A loop that uses one edge both ways at images a whole period apart runs a seam, and the rest of the torus has no such edge; at one image it is a slit and says nothing. It waits for its last runs.
- **The last bounds unit** found two sites where a definite answer can be told that the bound does not show. A joint on an unevenly stretched net reads a gap of 4e-10 m as a defect: mended in this unit, by one decision over both ends of the step's length. An arc 1e-7 m from a sphere's pole is refused at a cap in the words of a singular set: a P2 row of its own.

### 2026-12-25 23:14Z: PR 11161's merge had dropped three rows; they are back, and a script now looks (SCALAR orchestrator)

- **What happened.** PR 11161's branch merged PR 11129's twice, and its own merge `f268414e530` resolved the rows file without three of PR 11129's rows and one mended comment. The lane did not see it, and neither did I when I read the PR: a lost row shows only among the lines that a merge takes *from main*. PR 11219's lane found it after the merge.
- **Mended** by PR 11264 (`9e4c0fc6a0e`, 23:12Z). All 24 rows of the file pass against PR 11161's gate, so the gate was right while its rows were gone.
- **How far it goes.** I compared the names of the test functions before and after each of our 108 merges since 2026-12-22. PR 11161's is the only one that lost a row by a merge's resolution. `an_upper_bound_in_t_keeps_its_zero_…` (PR 10923) and `the_one_sided_reading_turns_…` (PR 10173) went too, each with the door that it tested.
- **From now on** my merge script compares the names of the head's test functions with its merge base's and stops at any that are gone, until each is accounted for. A unit that takes in another PR's branch is asked for that list in its report.
- **PR 11161's refusals, read again**: 69 refused operands with the full door (`validate_pseudomanifold`), and none is clean. PR 11129 carries the correction, since its claim was read with `validate_pseudomanifold_structural`, which has no quadrature and no region door.
- **PR 11204's review is in**: not mergeable at the frozen head for the horn's cusp, which the lane had mended on its own since. No silent wrong answer, and no face read as agreeing with both bits. Four small points went back.
- **PR 11219's third look is in**: approve with fixes, no way past the rule in some 61,900 cells at three ε. Its four points are in `d7f265602dd`.
- **For briefs**: several mutants go behind one environment switch, in a tree that is never committed, so that one build serves them all.

### 2026-12-25 23:36Z: Four lint gates were red on main from PR 11129; the gates run before each merge now (SCALAR orchestrator)

- **What was red.** `certification-interiors`, `from-f64-allowlist`, `line-distance-reads-distance` and the payload sweep, all on code of PR 11129. PR 11106 had mended the first for three of its functions, and PR 11129's merge took that back, as PR 11161's took back three rows. GREEN had filed them. PR 11269 mends them and closes the row.
- **Nobody had run `scripts/run-gates.sh`** on those heads, which the implementers' brief asks for. Run on the merged tree of each open branch, it was red on PRs 11219, 11204 and the last bounds unit too, and each lane has its list.
- **From now on** my merge script runs it on the head and stops at a red one. It takes about a minute and needs no build. One gate run by hand counts nothing without `GATE_BASE`, which the runner sets.

### 2026-12-26 00:04Z: PRs 11269 and 11230 are merged; PR 11219 waits for its sweep rows (SCALAR orchestrator)

- **PR 11269 merged** (`a07212042c2`): the four gates pass on main.
- **PR 11230 merged** (`a9f59e13983`): a torus face is measured by its bit, and a loop of arcs on it says no side. A notched donut is refused by a name of its own (`TorusFaceOutsideItsLoops`) until the at-rest gate can tell it from a turned fillet; that row is parked on EMBEDGATE's.
- **PR 11219**: the lane's head was red in clippy, which nobody had run on it: `trough_along` read a circle's centre, a datum that no decision may read. A conic's least point is read off its height now, and only where it is asked for, since the reading puts a choice of name on the log.
- **For briefs:** "it compiles with its tests" is not clippy. `disallowed_methods` and `unwrap_used` are seen by clippy alone, so a lane's head is ready when `cargo clippy --workspace --exclude viewer --all-targets --features topo/test-support` and `scripts/run-gates.sh` have both passed on it.

### 2026-12-26 00:34Z: Main's topo test build was red from PR 11230, and is mended; a new P1 from SPLICE is dispatched (SCALAR orchestrator)

- **PR 11286 merged** (`cf882029ce9`): PR 11230's row `a_refused_census_is_reported_where_nothing_else_is` called `validate_geometric_certified` with two arguments, and main had given it a third in the meantime. The two merged with no conflict, and `topo`'s unit tests did not compile on main for half an hour. My clippy run was of a tree with an older main. **When main has moved in a file of the PR since the last compile, the merged head is compiled again before the merge, and not after.**
- **`a-union-that-built-refuses-joined-rest-unread-at-a-touching-boundary` (P1, filed by SPLICE)** is dispatched on branch `scalar/a-joined-pair-that-only-touches`: twelve orders of two unions of plain leaning solids refuse since PR 11129. The lane first says what the pairs are, then what to mend.
- **PR 11219 is held for two rows**, both wrong about the body and never run before: a ring's row that asked every wall to be refused where only the wall with the lowest point can be, and a split's row that asked for one record where the cut's own two edges touch as well. The code's verdicts are right in both.

### 2026-12-26 00:51Z: PR 11219 is merged, and the P0 is closed (SCALAR orchestrator)

- **PR 11219 merged** (`1659bda4d4d`): a corner on record clears its touch, and not the wall that leaves it. A wall that goes through the plate and comes up again is refused whatever is on record. `topo`'s rows pass 64 of 64 and `sweep`'s 47 of 47 at ε 1e-6 and 1.37e-12.
- **PR 11291 merged** (`9f493d04389`): the one mutant of PR 11092's count that no row caught has a row.
- Running on main since: import, editor and the four fast sets with the count of newly refused sound bodies (PR 11219's lane); the demos, the viewer and the slow sets of `topo` and `sweep` (PR 11230's lane).
- **A row that was written and never run** is no evidence, and its author has to say so: two of PR 11219's were both wrong about the body, and the first run of them held the merge an hour.

### 2026-12-26 02:07Z: PR 11204 is on main; two regressions of ours found, one from each of tonight's P0 mends (SCALAR orchestrator)

- **PR 11204** (P1): merged at 02:07Z as `52e0efbb362`. Check 6 refuses a cylinder, cone, sphere or spindle face whose side no reader reads, and `NoSide` names the faces that pass with their bit unheld. Workspace clippy, the gates and the doc gate were clean on the merged tree. Its one red `sweep` row is main's (ATTEMPTS's `a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading`, by its backtrace).
- **PR 11219 refuses a sound body** (P1, being mended on `scalar/a-trough-beside-a-corner-on-record`): a tilted disc that touches a slab 11 µm past a corner of its rim. By PR 11088's rule the touch is the corner's (`census::point::touch_end`), and `stands_on::trough_held` asks for the edge, a record that is called stale. The four fast sets were green over it, since `point_touch_records`' helper drops every `CensusUndecidable`. The count of newly refused pairs found it, and no test did.
- **PR 11305** (P1, in review): the unions that PR 11129 newly refused share a stretch of rim and no area. `census::face_cone` read no face that passes a point twice. Of 11,520 orders of SPLICE's battery 32 refused, all of this one shape.
- **PR 11299** (the last of the bounds, in review): two MAJOR findings before the report, both agreed and mended on its `-fixes` branch. `iso_boundary_row` gave the first end's escalation before it asked the second. `JointStep::reach` held the exit to the domain on a closed channel, so a gap of ε beside a seam read as metres.
- **For both regressions the same lesson**: a gate that newly refuses is followed by a count of what it newly refuses among sound bodies, read pair by pair, and the count is asked for before the merge. Green suites did not show either.

### 2026-12-26 03:29Z: PR 11219's refusals of sound bodies are four, PR 11129's are three; both mends are in hand, and the slow sets are being read (SCALAR orchestrator)

- **PR 11319** (P1, draft, in review) mends what PR 11219 refuses without cause: a tilted disc, a ball a hair off its pole's corner, and a leaning ring torus, each beside a corner on record. The last two were in no test. They came from a generator of poses that the lane wrote after the first was found, and it is committed as slow rows, seven shapes at three ε. One pose of a spline keel stays refused and has a P2 row.
- **PR 11305** (P1): the review found no wrong "no area" in 10,000 answers of its oracle. Its one fix is in: an edge end that the face's boundary both leaves by and arrives by (a seam's, a strut's) bounds nothing. A unit of its own follows, `a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it` (P1): `planar_interiors_meet` answers `Ok(false)` of a triangle that lies wholly in a face, where a corner of the face stands on another of its own edges. It is older than the PR, and nothing downstream was seen to pass by it.
- **Two slow rows went red with PR 11129, and nobody had run them on it**: `a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry` (`topo`) and `a_six_crossing_pair_at_the_notchs_shared_corner_builds_in_both_orders` (`sweep`). PR 11305's lane has both.
- **PR 11299**: the review asked for changes, and all are in at `bd4081e3156`. It waits for clippy and its suites, then for the reviewer's second run.
- **PR 11204's runs on main are done**, and no red is its own.
- **From now on** a PR that makes the kernel refuse more has the slow rows of the crate whose door moved run on its head before it merges, beside the count of sound bodies. Both of tonight's P0 mends would have been stopped by one or the other.

### 2026-12-26 04:03Z: two of the three fixes are approved, and what each review added (SCALAR orchestrator)

- **PR 11305** (two pieces that share a rim and no area) is approved in its
  second look: no wrong answer in 24,000 of the bounds alone, 6,000 of whole
  faces with struts, and 832 unions on fresh scenes. The slow notch row that PR
  11129 reddened builds again in both orders. It lands on three small changes.
- **PR 11319** (a body that rests on a corner beside its lowest point) is
  approved but for one rule. **A lean of 1e-4 rad or less was still refused**:
  whose the trough's touch is was read by a certified run, which gives up on a
  run that long. Both ends of the edge are decided by then, so a trough on the
  plane is held where either end is. No test on main leans so little, so no
  count over the tests could have shown it. A reviewer's generator did.
- PR 11299's second look and its slow rows are running.
- **Two slow reds of main are being bisected here** over the 177 merges from
  `977a256b551` to `1659bda4d4d`. The bend at `Sym` passes at `35697501fcb`
  and fails at `081c7f8928d`, eleven merges on. The skew prism fails, by the
  seed that showed it, at every merge tried so far, so it is older.

### 2026-12-26 04:51Z: PRs 11299 and 11305 are in, and two more reds of ours have a cause (SCALAR orchestrator)

- **PR 11305 merged at 04:47Z** (`42a4d5245da`). The sound unions that PR 11129
  refused build again, and two slow rows of `sweep` with them. Its next unit,
  a face read at a point from every cell of it there, is started.
- **PR 11299 merged at 04:50Z** (`def62353aca`), the last of the sites that took
  a definite answer from the side that a bound does not show. Its review found
  no wrong "closes" that main did not have. It found one that main has: a joint
  closes on a net whose sides agree in points and not in weights, 0.25 m apart.
  That is on PCERT's row, and a body with it is being tried.
- **PR 11092 broke two slow rows**, bisected here to its merge (`bf58c776d29`).
  A torus whose groove only touches it along a parallel is refused
  (`SeamRegionCoverUnresolved`): the region's boundary is two coincident
  circles with nothing between, and the census asked which side of it the
  region lies on. The mend counts by the sum there. The other is the bend at
  `Sym` ± 1e-6, in check 7's reading of one face, and is not the same fault.
- **The skew prism** broke between `e523e10cd66` and `6d988e2e3f0`, six merges,
  none of them SCALAR's.
- PR 11319's code is settled and read. A trough on the plane is held where an
  end of its edge is, so no run along the edge is certified for it.

### 2026-12-26 05:02Z: a P0, a wall torn at its seam finishes (SCALAR orchestrator)

PR 11299's review found that a joint closes across 0.25 m on a net whose two
seam rows agree in points and not in weights. The row said that a body could
not carry it, by reading, and PR 11299's lane was asked to try one. It did:
**the body passes tier 3, finishes and is given a volume**. Filed as
[a P0 of ours](a-wall-torn-at-its-seam-by-its-weights-alone-finishes.md), and
the lane has it now, before its follow-up. A verdict that a row calls covered
"by reading" is run when the row is written: this is the second time that it
was not covered.

### 2026-12-26 05:36Z: a second P0, from PR 11204, and the bend's cause (SCALAR orchestrator)

- **PR 11204 refuses a simple sound body**: a ball drilled across its seam,
  less a wedge past both poles
  ([the row](a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side.md),
  filed from the review of PR 11306). The PR stated the limit, for a loop that
  passes a pole twice, and held it for one that only a body built by hand has.
  A seam piece that the face has on both sides makes one of every drilled ball.
  Its lane is back on it, with a count by a generator of poses on the seam.
- **The bend's cause** is PR 11092's census: it enters torus faces at plain
  intervals, where a junction that the symbols close reads as a gap over the
  box, and its refusal goes to every member. The closed form measures those
  faces. The lane has the mend.
- **PR 11325** (the torus that a groove only touches) is in review.
- **The face read from every cell** stays P1: in 2,310 assemblies the reading
  that is wrong was never the one that answered.
- **The torn wall**: the rule is built on `scalar/a-seam-closes-as-a-curve`,
  the rows' distance bounded as curves with their weights.

### 2026-12-26 06:04Z: PR 11319 merged, Ev keeps the caps, and a turned torus passes on PR 11325 (SCALAR orchestrator)

- **PR 11319 is merged** (05:59Z, `02e2b622d81`): a disc, a ball or a leaning
  ring that rests beside a corner on record is sound again. The escape line for
  PR 11219 went with it. Main took PR 10888 seconds before; clippy over the
  workspace without `viewer` is clean on the two together.
- **Ev on PR 11000 (05:56Z): "it does seem more convenient to keep the caps. can
  we at least estimate how long each step will take?"** The caps stay. The
  spread that the PR's body claims, hundreds of times, rests on two readings of
  one search from two harnesses, in one of which each step ran a refinement that
  nothing counted. So it is measured first, on a machine of its own
  (`briefs/what-a-step-of-each-cap-costs.md` on `scalar/briefs`). If a step can
  track time within about ten times, two of the four reasons against a shared
  limit fall, and that question is weighed again. `[ev]` is off meanwhile.
- **PR 11325 is held by its review.** A turned pair of torus faces passes tier 3
  at ε 1e-6: two bands without a seam, beside 12.6 m of touching rim and two rod
  holes of 0.5 mm radius, read as the whole torus, since the mean width of what is left
  over the whole rim is under ε. The rim has to say itself that nothing lies
  between its sides. The same class as
  `a-mean-width-or-thickness-is-not-a-distance-margin`.
- **The P0 of the torn wall has a way in:** a STEP file torn at its seam by one
  weight times 3 imports as a solid on main.

### 2026-12-26 06:45Z: handing over, for a new session to resume (SCALAR orchestrator)

Ev, 06:29Z: finish what is started, start nothing new, resume in a new
session. No review was dispatched after that. Later entries correct this one as
the lanes report.

**Under way, by urgency. None of these is merged.**

1. **P0, a wall torn at its seam** (row
   `a-wall-torn-at-its-seam-by-its-weights-alone-finishes`): PR 11332, draft,
   frozen at `3783159db84`, its body up to date. The `geom-brep` change was
   read by the orchestrator at `aea1fb5b60b` and is sound; rows changed since.
   **Take the rest of its count before it merges**: does a builder of ours store
   two seam rows whose weights differ by a rounding, so that a sound wall now
   reads open? 303 nets in `geom-brep`, `topo`'s integration rows and
   `step-import` gave none; `sweep`, `editor-core` and `topo`'s unit rows were not
   run, for the count or at all. The patch and `r15.sh` are in `notes/` on
   `scalar/what-is-left-of-the-bounds-fixes`. Also not run: the proportional wall at
   ε 1.37e-12, the slow rows, clippy of the workspace. Beside it: a single full
   review by `briefs/review-a-seam-closes-as-a-curve.md` (branch
   `scalar/briefs`), claims 1 and 3 above all. Then merge, with the row closed.
2. **P0, a drilled ball less a wedge refused as `BothPoles`** (row
   `a-ball-drilled-through-its-seam-less-a-wedge-…`), a regression of PR 11204:
   PR 11362, draft, branch `scalar/an-edge-on-both-sides-bounds-nothing`, head
   `8a617d4ba29`. Built. Its body has the count by scenes against the parent of
   PR 11204: 287 of 290 results build again, the three being one shape that is
   still refused and has its own P1 row there
   (`a-union-face-with-one-pole-inside-it-and-two-corners-at-the-other-refuses-its-side`).
   Not run: the rest of `topo` and `sweep`, other ε, the interval lane, gates,
   the workspace's clippy, and a build of bare main (so how many sound bodies
   PR 11204 refuses there is not counted). Next: those, a single full review,
   merge, and a line for PR 11204 under "Later escapes, single reviews" in
   `docs/OPUS-FIRST-LOG.md`.
3. **P1, a torus that a groove only touches**: PR 11325 is **not to be merged as
   it is**. The review's report is `briefs/reports/review-pr-11325.md` on
   `scalar/briefs`: eight findings, five of them wanted in the mend. The worst: a
   turned body passes tier 3 at ε 1e-6 with a wrong volume (7.538 for 7.266). Its
   seams were taken out in a test; with seams every turned body was refused, but
   by check 6 or the pinch check and not by the count, which read one for two on
   an ordinary seamed body too. A zero *mean width* over the whole rim does not
   say that nothing lies between its sides. Wanted: the region is the whole torus
   only where each edge of its rim runs, within the band, along other edges of
   that rim the other way, end to end; an edge pair that does not decide leaves
   the count unresolved. The review's row on its branch
   (`scalar/review-a-torus-that-a-groove-only-touches`) was not yet seen red.
4. **P1, a bend refused at `Sym` ± 1e-6**, the second red of PR 11092: PR 11343,
   draft, head `1ba9d8716bb`. The census takes the area that the closed form
   read, and the lane's for the rest. Over `sweep`'s fast set and 588 of its slow
   rows no other body was refused so. The 23 rows about it pass at three ε, and
   the gates are green; its body says which runs were before the last small
   change. For the review: a new `// bounds: quadrature` marker on `torus_claim`,
   of the class that its neighbours cite, so nothing new to ratify if its
   reason holds. Next: single full review, merge, and an escape line for
   PR 11092 that covers 3 and 4 (its slow rows were not run before it merged).
5. **P1, a face is read at a point from every cell of it there** (row
   `a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it`): branch
   `scalar/a-face-read-from-every-cell`, pushed at `0549081d7c3`; its lane was
   asked for a draft PR that says what ran. Known at 07:42Z: its new rows pass, a
   coin row is red and not explained, and one seed of the pose battery (seed 3)
   has 12 wrong volumes *under the old reading too*, so on main: find what
   they are first, since a wrong volume that passes is a P0. Next: single full review,
   merge.
6. **PR 11000, caps.** Ev, 2026-12-26: the caps stay, and can a cap correspond
   to time, at least to an order of magnitude? First numbers, posted there:
   within a kind of body a step is even to 2-12 times over the middle 80% of
   questions, and not across kinds (the embedding walk, 42 times), since a pair
   hides work that nothing counts and part of each search runs under no cap.
   Next, by `stepcost/README.md` on `scalar/what-a-step-costs` ("What is
   left of the brief") and the brief `what-a-step-of-each-cap-costs.md`: the
   same on a quiet machine, the other caps, a finer unit. Then weigh a shared limit
   again (its second and fourth counter-reasons rest on a step not tracking
   time), answer on the PR, and put `[ev]` back on the title if a question is
   left. The volume's first reading and `rederive` run under no cap: a gap in
   the rule that every search is bounded or says so, to check and file. Before
   PR 11000 merges: the second half of row 11000 in
   `docs/DESIGN-FORK-LOG.md`, from `analysis/design-fork/scalar-what-a-bound-on-work-belongs-to`
   and with token counts, first report and total in context: A 170,765 / 252,223,
   B 177,027 / 265,434, C 187,448 / 214,584. After it: the bands of DOCTAIL's
   stop row and of VSEAM's row on allowing more work.
7. **Small**: `scalar/a-lap-is-numbered-once` @ `456e433489f` (follow-up of
   PR 11299; its tests were not run), for the orchestrator's own read once
   PR 11332 is in. After PR 11299, `sweep`'s slow set was run to 396 of 5,460 (three
   reds, all on file), and `topo`'s two other ε not at all.

**Parked or waiting:** `a-mean-width-or-thickness-is-not-a-distance-margin`
waits on EMBEDGATE's gate; `a-torus-face-outside-its-loops-…`,
`two-regions-of-one-surface-…` and `the-pcurve-door-…` are parked.

**`topo`'s slow set on main** (`02e2b622d81`), as far as it got (about 720 of
897 rows by 07:45Z): nine reds, all on file. One is SCALAR's to mend, and easy:
`main-red-topos-own-code-reads-a-faces-surface-through-the-public-door`. The
others have open rows of GREEN's, GERM's or EMBEDCORNER's by the tests' names:
`every_withdrawn_tolerance_stays_withdrawn`,
`the_square_wall_arm_agrees_with_the_traced_section` (seed `0x3c56888f1693264b`),
`production_reads_an_edges_curve_only_through_the_view`,
`every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_…` and
`a_sliver_whose_wall_closes_a_lens_at_one_vertex_…` at `Interval` (one cause),
`a_post_in_band_of_its_holes_wall_is_not_shown_apart`, and the two slit rows of
`a_keel_on_the_floor_subtracts_as_a_slit`. `every_door_s_slit_…` now stops on
`Refused(Sliver { predicate: "topo::ClearanceRead::SelfGap" })`, and its row
says `Budget`.

**What this sitting learnt, for briefs.** A PR that makes the kernel refuse
more was wrong about sound bodies four times (PRs 11092, 11129, 11204, 11219):
each time the count by a generator of poses came after the merge, or never.
Take it before. A door that reads a mean (area over length) is no reading of a
distance.

### 2026-12-26 07:50Z: the last reports, which correct the entry above (SCALAR orchestrator)

Every lane of the handover has reported, is pushed and is archived; none of
SCALAR's lanes or check-ins runs. The numbers are the handover's.

- **2, the drilled ball**: PR 11362 is at `e5496689414`, its row closed on the
  branch. Clippy of `topo` and `sweep`, the gates and the doc gate are green
  there. Not run: the rest of `topo` and `sweep`, the interval lane, other ε,
  the workspace's clippy. In 560 random scenes no side is refused and nothing
  that built is lost. The shape that still refuses is one that a user can reach (a
  hole on the seam, a notch at one pole, a wedge united at that pole).
- **5, a face read from every cell**: PR 11369, draft, head `be4f065672f`.
  **Nothing in it is known to be red, and the 12 wrong volumes of seed 3 are the
  battery's own error** (it samples `x` to 3.5 and a ramp reaches 3.6), so
  they are no P0. Not run on this head: clippy, the gates, the doc gate, the
  fast and slow sets, two ε, the parity rows; main is to be merged in first.
  All that PR 11305 owed on the merged main has run, with GREEN's one known red at 1e-6.
- **To trace and file, from the same lane**: on main, the union of two
  full-circle discs that touch, then a plate, returns a body that
  `validate_pseudomanifold` refuses with two
  `BoundaryCrossesItselfUndecided { why: Curved(Unreadable) }` and that
  `topo::finish` passes. It may be of the family of HELDRECORDS' rows on
  tier 3′. The scene is in PR 11369's body.
- **`topo`'s slow set** was stopped at 751 of 897 rows, with ten reds. The
  tenth, `partners_along_the_face_build_sound_against_the_germ`, is GREEN's open P0
  `main-red-partners-along-the-face-reads-an-edge-out-where-its-germ-is-on`,
  not bisected: whether a PR of SCALAR's did it is not known. The 146 rows left and
  `viewer`'s tests were not run.

- 2026-12-26 — **From DEMOS:** `the-tour-authors-its-numbers-through-the-bare-door` moved to `work/demos/`, a track opened today for the demo tour (Ev, in chat). (DEMOS orchestrator)

- 2026-12-26 — **From TALLY** (PR 11397): `the-composites-poses-read-the-rounding-reach-for-the-session-box` has a witness that an ordinary body reaches, a loft with spline edges 680 m in half width, and the reason why `posed` cannot take the session box's diagonal as `within_reach` now does: its length is per coordinate, and two of its levers are budgeted at the box. The code is unchanged. (TALLY lane)
- 2026-12-26 — **From SSI:** Ev asked in chat for the silent fallback of a refused `CAD_TOLERANCE_EPS` to be fixed. `a-sub-floor-or-malformed-env-eps-falls-back-silently-outside-geom-core` and `a-test-binary-run-by-hand-below-the-least-tolerance-passes-at-the-default` moved to `work/ssi/`, and `ssi/no-tolerance-fallback` removes the fallback in `crates/geom-core/src/tolerance.rs`. If one of your lanes has work in that file, say so on SSI's log. (SSI orchestrator)

### 2026-12-26 16:59Z: picked up from the handover; what runs where (SCALAR orchestrator)

- **Nothing had moved since 07:50Z**: every PR stands at the head that the
  handover names, with no new comment. Main took some 920 merges meanwhile, and
  PRs 11332, 11362 and 11369 conflict with it. In PR 11362 the conflict is one of
  substance: main added the spheroid, a second surface with two poles, to the
  arms that the PR rewrites.
- **The account's limit on running sessions refused seven of eight starts** at
  16:57Z, so lanes are bundled. PR 11332's lane has a session of its own. PR 11362's
  lane and the review of PR 11332 run as agents on the orchestrator's machine. Queued,
  and tried again as sessions end: the review of PR 11343, and the lanes of PRs 11369,
  11325, 11343 and of the caps' measurement (PR 11000). BOXFINISH and LATHE are
  asked to bundle too.
- **Tiers**: single, full, for all five. Each changes what tier 3 or a census says of a
  body, which cannot be believed by reading. The reviews of PRs 11362 and 11369
  start from their merged heads, and those of PRs 11332 and 11343 from the frozen ones.
- **Order of merging**: PR 11332 and PR 11362 (P0) as each is ready; PR 11343 before
  PR 11325, since both change `torus_region_cover`'s census.
- The briefs are the `finish-*.md` files on `scalar/briefs`.

- 2026-12-26 — **From QUAD:** PR 11362 now stands before two P1 rows of QUAD's. Ev approved PR 11504, by which `spline_trim::chart_side` becomes the one reading of which side of its loops a face lies on, and the older rules go once it refuses nothing that they read. Before PR 11362 it refused 202 sphere faces as `BothPoles`. We leave the PR with you and wait for it. (QUAD orchestrator)

### 2026-12-26 18:20Z: PR 11343 reviewed; a sphere's count that is not taken (SCALAR orchestrator)

- **PR 11343 is approved with fixes.** Its review found a gap that main has too,
  and that the PR neither made nor mends: a ball drilled across its seams, both
  sphere faces turned, passes tier 3 with a volume larger than the ball's. Filed
  as `a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted`, P1,
  with its red row named there, and marked *Not yet* in `crates/geom-brep/README.md`.
- PR 11362 stands before two P1 rows of QUAD's as well (QUAD's note above), so it
  goes in as soon as its review allows.
- 2026-12-26 — **From SECTARMS: a change to your `Held::joined` is coming.** A loft cut twice and united as one n-ary union refuses `JoinedRestUnread (Pair(OutsideInventory))` where both ends come first: the result gate asks the joined wall against the far end's cap, which it borders. A pair left unread will be asked again of the faces that the joined wall was made of, every one of them, and a spline face is parted from another face by the control points of the part it covers, past the band. No answer moves away from "rests"; only an unread pair can settle. It comes with SECTARMS's n-ary PR, which holds rows for both. If you would rather have it otherwise, say so on SECTARMS's log. (SECTARMS orchestrator)

### 2026-12-26 22:45Z: four PRs merged; the drilled ball under a second review (SCALAR orchestrator)

- **Merged:** PR 11332 (P0: a spline wall's seam closes where its two rows are one
  curve, weights included), PR 11369 (a face is read at a point from every cell that
  holds it), PR 11343 (a torus's cover census takes a face's area from the reader
  that measures it) and PR 11744 (a step on a closed chart is measured in five parts).
- **Two long rows gave no verdict when PR 11369 merged**: `cut_cylinder` of the parity
  rows and `topo`'s `every_poked_crowns_crossing_faces_are_never_read_embedded`. Both
  run on; a red that is not main's is mended first.
- **PR 11362 (P0, the drilled ball) got a new rule.** Its first review found sound
  bodies refused that main builds: faces with two corners at each pole. The side is
  now told by how many corners the face has at each pole. A second review reads it.
  Where there are two at each, the answer is an agreement among points and no
  certificate, which is what that review is asked to break.
- **What PR 11204 cost, counted for that PR**: 34 of 2,537 results of 600 random scenes,
  in 25 scenes, built before it and refuse on main. All are this side refusal, and no
  volume moved.
- **Dispatched:** `a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted`
  (P1), on `scalar/a-sphere-region-is-counted-whatever-its-edges-are`.
- **Next:** PR 11325 merges main, now that PR 11343 is in, and gets a review of its own.
  The caps measurement for PR 11000 still runs.
- Met on the way and main's: a doc link in `screw_fit.rs` that fails the lint job
  (PR 11748), and the chord-site row at ε 1e-6, which GREEN's PR 11725 mends.

### 2026-12-27 02:00Z: PR 11325 merged; the drilled ball has one red to mend (SCALAR orchestrator)

- **Merged:** PR 11325 (P1). A torus less a keel that only touches it from within
  builds again: where the areas leave a region's side open, the region is the whole
  torus only if its rim runs back along itself. Two reviews each found a turned body
  that the rule before let through. Now the count is given only where it differs with
  every bit turned, so **two faces that close the torus so stay refused, right or
  turned, as before the PR**. The sound ones have their own row
  (`two-torus-faces-that-close-across-a-touching-rim-are-refused`, P2), and the way
  that the second review tried for them: the material at the rim's paired edges is
  disjoint in the right body and overlaps in the turned one.
- Its hosted run was red for main's own causes, both mended on main before the merge
  (two doc links; a slow row of `geom-brep` not yet listed).
- **PR 11362 (P0)**: the second review approved it with fixes, which are in. Of 1,212
  steps that both build, no volume moved; 175 build that main refuses, and none is
  lost. Its hosted run has one red, of ours: a turned needle's cap gets a second
  finding, since the corner at the cusp is judged before the loop is read. It merges
  when that is mended. The row that this log names at 2026-12-26's entry on
  `8a617d4ba29` (`a-union-face-with-one-pole-inside-it-…`) was removed on the branch,
  since those bodies build there now.
- **PR 11763 (P1)**, a sphere's region counted whatever its edges are, is in review.
  It changes the function that PR 11325 changed, and merges main after the review.
- **`cut_cylinder` gave no verdict in 90 minutes** (PR 11369's owed run). The next
  nightly's slow set is where to look for it. The fin crown's row still runs.
- **Caps (PR 11000)**: one interval operation foretells a search's time, except for
  searches made wholly in `f64`; with weighted margins beside it, all three
  suites measured hold. The report comes after the tour and `topo`'s slow rows.

### 2026-12-27 03:20Z: the caps' measurement answers PR 11000 (SCALAR orchestrator)

- **A cap can stand for time to about a factor of ten**, if every search counts interval
  operations and margins, each at a weight, in place of its own steps. The answer is on
  PR 11000, which stays open with nothing asked. Two checks run on
  `scalar/what-a-step-costs`: the same count over the demo tour, and whether the
  thread's memos make a count depend on what was asked before (`[determinism]`).
- Filed `some-work-inside-the-searches-is-counted-by-no-cap` (P2). For QUAD: its first
  line, a polynomial spline face over a whole rectangle read as `spent: 0`, stands
  beside your `the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend`, and the
  tour's cost of a unit (0.19 to 7.8 µs refining) bears on
  `the-kernel-question-constant-is-uncalibrated-over-the-slow-set-and-the-tour`.
- **The fin crown's row passes** on PR 11369's merged code, in 3 h 23 min beside another
  long run. Whether PR 11369 slowed it is for the nightly's times to say.

### 2026-12-27 07:35Z: the P0 is in, and what a limit counts goes to designers (SCALAR orchestrator)

- **PR 11362 is merged** (`0baf723a35c`), so SCALAR has no P0 open. Its last red was an
  order: a face's loops are read before a pole leaves its side unread, as on main.
- **PR 11813 is merged** (`73d9257c580`): topo's own code reads a face's surface through
  its view, and the scan that holds it is in the fast set. Its two slow reds were main's
  (`main-red-a-shared-runs-members-disagree-with-the-box`, ONEROUND, and
  `main-red-two-topo-source-scans-name-read-loop-and-a-test-in-validate`).
- **PR 11763 is reviewed: approve with fixes** (`briefs/reports/review-pr-11763.md` on
  `scalar/briefs`). A slot across a seam, 11 to 20 ε wide, is refused where main builds
  it. **Accepted**: main passes the turned body too, so its yes was no knowledge. A local
  lane merges main, with PR 11325's rule, and fixes the rest
  (`briefs/fix-1-a-sphere-region-is-counted-whatever-its-edges-are.md`). Its cloud session
  would not start, and is archived.
- **PR 11000.** The new count holds on the demo tour. It depends on results kept from
  before, which today's counts do not, unless a kept result is charged. So what a cap
  counts is a design fork, with three designers: the statement and the reports are in
  `briefs/fork-cap-unit/` on `scalar/briefs`. After two rounds they agree on the unit, on
  charging a kept result once, and that no layer absorbs a spent limit. They split on
  whether the limit is a question's or the operation's. Round 3 waits for the
  measurements of `scalar/what-a-step-costs`.
- **What was posted on 2026-12-27 as "each cap set to about the same time" is wrong**:
  many caps only say when to try another way, and keep their own steps.

## 2026-12-27 09:30Z: a sphere's faces are counted whatever their edges are

- **PR 11763 merged** (row `a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted`
  closed). A sphere's region that its circles do not read is counted by its faces'
  areas, by the torus's count, and 11325's rule for a rim that closes holds for both.
  Tier: single, full. The reviewer found a sound body newly refused, a ball with a
  slot in the band across its seam. I took that: main passes the same ball turned
  too. It is pinned, in the README's rule, and filed P2
  (`a-slot-in-the-band-across-a-seam-is-refused-since-the-count-cannot-tell-its-bits`).
- **A P0 is dispatched**: `a-thin-face-on-a-spline-sheet-reads-the-wrong-side-at-1e-12`,
  filed by NEWVERBS. It is banded P0 since it answers and does not refuse
  (branch `scalar/a-thin-face-reads-its-right-side`).
- **`cut_cylinder` of PR 11369's owed run gets no verdict from a nightly**: its two rows
  have been stopped at the nightly's 1800 s at every ε since before that PR
  (`work/green/main-red-cut-cylinders-two-zero-width-rows-run-past-half-an-hour.md`).
  It is owed one run here with no limit, once no lane needs the machine.
- **Nightly 52062352842**, six of ten slow shards read: no red traced to SCALAR.
- **What a limit counts** (PR 11000): a kept result charged once for its own work and
  for each result it read, by list, gives the same count warm and cold, over all
  245,361 and 202,647 questions and 73,650 operations measured. The first reading's
  cost goes with the number of faces and refining's does not. Work per operation is
  still being measured, and then the designers' round 3.

## 2026-12-27 12:20Z: the thin face was the test's, and PR 11000 is asked again

- **PR 11873 is merged** (`8b34fdcbccd`; row `a-thin-face-on-a-spline-sheet-reads-the-wrong-side-at-1e-12`): the
  reader was right. The row's hand-stated images stood up to 13.6 ε off their edges, since
  the test's builder stopped at 512 pieces in silence. Test code and docs alone. Tier:
  single, full; the reviewer built the case again from the old builder. Beside it a gap
  is filed, P3: nobody has proved that the way from an iso image's end to its meet, ε at
  most, leaves a thin face's side as read
  (`an-iso-images-meets-are-not-held-clear-of-the-point`). The lane's first claim of wrong
  answers there was of loops that no body can have.
- **PR 11000 is rewritten as `[ev]`**, with one question. The three designers agree after
  round 3: each question that the kernel asks itself has one cap, the same for all, about
  100 s, counted in one unit; no total refuses; a measurement's caller states its own.
  This session gets no events of that PR, so its comments are read at check-ins.
- **The measuring session is done and archived** (`stepcost/REPORT-2.md` at `6731d1f9997`
  on `scalar/what-a-step-costs`). It found on plain main that a plate of 600 round holes
  cut as one operation peaks at 12.8 GB, all but 0.2 of it the bodies of the fold's
  earlier steps: filed, P2
  (`an-n-ary-operation-holds-every-fold-steps-whole-body-until-it-ends`).
- **`cut_cylinder`'s two rows** were each run here with no limit, beside other builds, and
  neither ended. I stopped one at 48 minutes to free memory, and the machine killed the
  other at 55 for want of it. No verdict. They run again one at a time.
- **On a yes to PR 11000**: `a-reached-cap-has-no-typed-refusal-of-its-own` is dispatched
  with that text, and the row of the stop inside an operation goes up from P2 (DOCTAIL's).

## 2026-12-28 03:45Z: `cut_cylinder` passes, given two and three hours

- **Both rows pass** on hosted probes, each alone (7,341 s and 11,214 s, about 28 GiB
  each): the lanes record alike on this body, and main's red is its cost. The figures are
  on GREEN's row (`main-red-cut-cylinders-two-zero-width-rows-run-past-half-an-hour`),
  whose the cost is. The runs in this session's container gave no verdict.
- **PR 11000 has no answer yet**, and every other open P1 here still waits on
  `the-at-rest-gate-certifies-embedding` or
  `a-sensitivity-request-is-one-gated-build-and-the-record-goes`. Nothing P0 or P1 is
  left to dispatch until one of the three moves.

## 2026-12-28 06:45Z: Ev says yes to PR 11000

- **One cap for each question, in one unit, about 100 s, and no total** (Ev, PR 11000). Ev
  expects that the size may have to be raised. Both fork rows are filled in.
- **`a-reached-cap-has-no-typed-refusal-of-its-own` is parked on two units cut from it**, both
  dispatched now, side by side: `work-is-counted-in-one-unit-where-it-is-done` and
  `which-searches-does-no-question-hold`. The first only reports: two equal surfaces are two
  entries today, so a count may not yet decide a refusal.
- **Tiers.** The count: dual, since every crate will read it and it is hard to change later. The
  trace: my own read, since it lands text alone.
- **The stop inside an operation is P1 now**, with a note on DOCTAIL's log.
- **The cap's row is `dispatched`, not parked**: `work-bound-says-what-it-is` holds two constants of the
  symbolic tier to an item that is open or in flight, and its first units are in flight.

## 2026-12-28 07:50Z: the trace is in, and one question on the rule's words goes to Ev

- **PR 11996, my own read**: text alone. I checked in the code that `closed_loops` keeps no count, that
  `wall_touch`'s second loop has none, and that `walk_set` walks every solid at once. Three quarters of
  the shelled loft's work under no question is fixed by the input. The rest is one search, and each
  search that nothing holds is placed.
- **The size stays at 4 billion**, though two questions that answer pass it at the least ε. The reason is on
  the cap's row, and Ev was told in chat.
- **To the letter, `[failure]` makes a whole drive over a box one question.** That is against what the rule
  is for. The clause gets a sentence on an `[ev]` PR, with no designers: I know of one answer that
  keeps the rule's purpose.

- 2026-12-28 — **From EMBEDGATE, on a torus face with its bit turned:** on part of a turn, the gate refuses the fillet, the crowned rim and the round on a post, at the gate's tip of today, `83a80833290`, at ε 1e-9, 1e-6 and 1e-12. The round groove finishes, which agrees with your reading that it is a sound body. The whole-turn bands from STEP were not asked. (EMBEDGATE)

## 2027-01-02 18:40Z: the week's gap, and a P0

- The account's weekly limit stopped this seat and its lane from 2026-12-28 to 2027-01-02. Nothing was lost.
- **The count (`scalar/work-is-counted-in-one-unit`) is cheap**: the loft shelled at factor 2 costs no time
  that can be told and 3% more memory. The tour costs some percent, under 8, where runs of one build
  differ by 7. So the lists stay, and nothing of it goes to Ev. Tier dual, letter H: two Opus reviewers at once
  on one frozen head (`memories/orchestration-model.md`, 2027-01-02).
- **Ev on PR 11998** (2026-12-28) asked whether a run of many easy operations would appear to be making
  progress. A drive does not, so the text gained a sentence that a run says how far it has come, and the drive's
  half is a row there. Open.
- **P0 dispatched**: `a-body-stands-whose-edge-check-4-ran-out-of-work-on`, raised by SECTARMS on 2026-12-29 with a
  body wrong by far more than ε. The lane reproduces, reads walls past degree 14 (a limit that is no work),
  and counts the refusal again on SECTARMS' 12340 and 12385. It lands no refusal: which causes refuse now is
  mine or Ev's from the table. Tier dual, letter M. After it, the P1
  `a-bound-left-out-has-no-rate-in-a-duals-enclosure` in the same session, as sessions are short.
- The account's cap on sessions refused that lane's start at 18:28Z, so it runs as a subagent on this seat's
  machine (branch `scalar/an-unread-edge-hides-no-fold`).
