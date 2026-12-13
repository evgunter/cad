FROZEN HEAD: `5d503e3cb0bdf3e82e5b9fe781a36d64e12231b4` on `boxfinish/anchor-place` (PR 9047). Review that commit, whatever the branch does later. The author reports hosted CI run 49061240232 on it with `gate ok` green; read it at the step level yourself.

Push your rows to `boxfinish/review-anchor-place` (no suffix).

The author's account is two texts. The FINAL REPORT was written on an earlier head (`35b3bb98cf`), before the author had read three rulings of the dispatcher's; the ADDENDUM, on the frozen head, carries them and supersedes the final report where they differ (the gate's shape; `rounding_bound`; the Sym measurement). Both are hypotheses to check against the tree.

===== FINAL REPORT (head 35b3bb98cf) =====
anchor-place — FINAL REPORT. PR 9047 (ready, not merged), branch boxfinish/anchor-place, head 35b3bb98cf (main merged twice; 7835's sentence is on main and cited, not edited).

HEAD: on the gate, every job is green except ONE row, and it is main's red. `sweep` torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance at default ε ("whole ball, δ = -1e-4 Union A·B: built across a crossing"). It runs only because I re-worded a doc comment in that file. I built main adff2f0b8a in its own worktree and target: same red, same message. It is filed: LATHE's a-whole-ball-sunk-into-the-donut-…-at-1e-6.md, whose 2026-12-12 section records this default-ε red. Its pin covers only 1e-6/1e-12. The fixture is Body<f64>, where the slide is unchanged. So `gate ok` is red on main's row only; whether to merge over it, or wait for LATHE, is your call.

WHAT LANDED (items 1–6):
1. chosen_point is gone: the trait default (real.rs), the Interval impl and its row (interval.rs), the Sym impl and its row (sym.rs), the SymNode::literal doc. The endpoint census for interval.rs goes 58/24 → 56/22. The three test docs are re-pointed (editor-core union_fold_face_face_touch.rs, sweep torus_touch_off_faces.rs, sweep volume_premises_door_bodies.rs).
2. The slide reads its own place. `surface_anchored_at(surface, at, place: Option<AnchorPlace<T>>)` takes mid_param+clamp per coordinate, only for a certified, finite, non-point bracket; otherwise it keeps the coordinate. That is Interval::chosen_point's logic, moved inside the slide.
3. The door. `geom_brep::AnchorPlace<T>` holds private fn pointers {bracket = certified_bracket, step = anchor_step}. Its one constructor is bounded on a sole CertifiedBounds. anchor_step is crate-private T::from_computed, registered as a place-step in from-computed-sites.sh. There is no Default (it would be a second constructor spelling).
4. The route to it: `AtRestPolicy::anchor_place()`. Interval and Sym<T> supply Some; f64, Probe and Dual return None. It is called at the AtRestPolicy sites (walk_set, face_flux, Round::certify) and in quad_lane's concrete-Interval closed form, then passed as a VALUE down face_flux_read→face_flux_about→closed_form_about→closed_form_of→face_anchored and into rounding_bound. All stay U: Decide. The AtRestPolicy doc now says "eleven doors", with this door named as the one not held through a …Of trait.
5. One Bounds ledger entry (real.rs bounds_allowlist, "2026-12-06 … anchor_place, the slide's place"). It covers necessity, decides-nothing, the same-set admission test, and the caveat that the slid origin's coordinates are not a stand-in for the anchor. It names rounding_bound as a live reader of them (as a lever), and says the entry plus the one call site hold the line, which Ev was told.
6. Numbers: f64, Probe, Interval and Dual are bit-identical to main by construction. Sym<Interval>'s value channel is bit-identical; its node is now its own unknown rather than literal(m), so a re-valuation through the slid origin refuses where main re-valued at the literal (flagged in the opening note; it is what item 3 asks).

ROWS FILED / ADDED:
- extent::anchor_rows::at_sym_the_slid_axis_point_is_on_the_axis_as_an_identity. Parametric Sym<Interval> cylinder: (c−o)×d decides Zero on all three components with the station as an atom. The value channel equals the slide from the anchor's middle given as a point. Mutation check (slide ignores the place): both anchor rows go red.
- Gate: bounds-allowlist.sh gains ANCHOR_PLACE_SITES, which pins production lines naming AnchorPlace::new or calling surface_anchored_at per file (topo/src/props.rs 3). The self-test plants a second-file caller (red), a 4th site in props.rs (red), and prose/comment/string/test (pass). Stated blind spots: a `use … as` alias, `<AnchorPlace<_>>::new`.
- Door census: AnchorPlace is a door value by topo/tests/certified_enclosure_impl_census.rs, so it is rostered (holds_the_anchor_place; wiring rows by fn_addr_eq at f64, Sym<f64>, Probe, Interval, the same set as FittedLane's). The slide reads place.bracket/place.step rather than destructuring (a pattern counts as a write there). The topo probe found this one; it's fixed and the census is 10/10.
- .config/nextest.toml: union_fold_face_face_touch::a_merged_face_far_longer_than_the_pair_holds_the_pass_s_line moved to the slow set (0.259 s on the gate's scale; file edited).

DEVIATIONS:
- (a) The gate row is a name-pinned list inside bounds-allowlist.sh, not a compound-bound file entry: the compound matcher cannot see a sole bound or a read through fields (said in the opening note).
- (b) The door is Option<AnchorPlace<Self>>, not a sealed …Of + NoLane (opening note; say if you want the …Of form).
- (c) The step lives in geom-brep, not geom::places: at_place is private to its fn and pinned; places.rs licenses a crate-private step.
- (d) The Sym row's first draft compared against the Interval run's value channel. That differs by a few ulps even with a point anchor and no place read (Sym's value channel through Frame::new), so it compares wide-anchor against middle-as-point instead.

RUN (CAD_TOLERANCE_EPS=1e-12):
- Named rows, local, all green: geom-brep anchor_rows; sweep parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew and ::a_tipped_rod_on_the_drums_seam_escalates_its_census_in_band; all 18 torus_touch_off_faces rows; editor-core a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line.
- geom-brep slow set (the complement of the ci filter), local: 4 reds, all on main's nightly 2026-12-12 1e-12 red list (window oracle pinned_red, node_rows 78° node, envelope_lemma_fuzz frame-cost pin, recourse_roster). The run was stopped at 429/502 (last 73 not run); nothing in geom-brep outside its own rows calls the slide.
- topo, hosted probe 49043477404, whole suite with the slow set: 5429 run, 5420 pass. 8 reds, all on main's nightly list; the 9th was the door census above, now fixed.
- sweep, hosted probe 49025851533 (topo+sweep): it hit the 180-min limit after 4203 sweep tests and never reached topo. 52 reds, every one on main's nightly list. The remainder of sweep at 1e-12 was NOT run.
- Also run: geom-core bounds_census + certified_endpoint_census green; every scripts/gates/*.sh green; bounds-allowlist --selftest OK; clippy -D warnings --all-features on geom-core/geom-brep/topo; demos/tour and demos/wild clippy clean.
- A transient gate red on certified_endpoint_census (topo/src/injective.rs 366 vs pin 364) came from main's drift; main re-pinned it and my second merge picked that up.

SWEEP: rg chosen_point over the whole tree finds history only (DESIGN-FORK-LOG, program logs, closed items). The one live item (points-are-chosen-out-of-a-box-values-enclosure) is re-pointed. Blind spot (a midpoint spelled another way): second pass with mid_param|midpoint|.mid()|bracket_mid near .map( and `0.5*(lo+hi)`/`(lo+hi)/2` over geom-brep and topo. Each hit is listed in the PR body. All are f64 seeds, stations or preconditioners (the kin row's class), concrete-Interval centred forms, or test oracles. Re-entry as a T is gated site by site by from-computed-sites/from-f64-allowlist.

TRACKER: ONEHOME's real-chosen-point-… row is closed (pr 9047), with a note in ONEHOME's log. The BOXFINISH kin row is re-pointed. The unit row has `pr: 9047` (status left to you). No new rows filed: every red found is already filed or on the nightly.

Cleanup: private target /home/user/anchor-place-target stays; the main worktree and its target were removed. No background jobs are running.

===== ADDENDUM (head 5d503e3cb0, the frozen head) =====
anchor-place ADDENDUM (your 20:02Z rulings, which reached me after the final report). PR 9047, head 5d503e3cb0: `gate ok` GREEN (CI run 49061240232, every job green; the LATHE torus row no longer reds the slow set on this head).

(a) GATE, re-shaped to PR 8965's rule (scripts/gates/README.md "What a census compares the tree against"). The rule allows no checked-in count, roster or snapshot. A named hazard item goes in clippy.toml `disallowed-methods`, and each site says why with `#[expect(clippy::disallowed_methods, reason = "<class>: <why>")]`. Done that way:
- `geom_brep::surface_anchored_at` and `geom_brep::AnchorPlace::new` are listed in clippy.toml.
- The three production sites carry `reason = "anchor_place: …"`: the Interval and Sym policies that mint the door, and topo::props::face_anchored. Both crates are `cfg_attr(not(test), deny(disallowed_methods))`, so a new caller with no reason reds in clippy, and a stale expect reds too.
- Mutation-checked: dropping face_anchored's expect reds, naming surface_anchored_at.
- My ANCHOR_PLACE_SITES list is removed; bounds-allowlist.sh is byte-identical to main.
- Two legacy censuses had to move. scripts/gates/system-libm-scopes.counts pins every disallowed_methods scope per file, so it gains `crates/topo/src/props.rs 3`; that file is itself a copy of the tree under 8965, filed on CIW (system-libm-scopes-counts-is-a-per-file-copy-of-every-disallowed-methods-scope). scripts/conic_centre_census.py counted every non-libm, non-mint disallowed_methods report as a conic-centre read; it now sets the two anchor-place paths aside as it does libm, with a self-test case.

(c) ROUNDING_BOUND:
- Named in the ledger entry and the PR body as the one existing reader of the slid origin as a point.
- Admissibility: its lever is sound at every place (it bounds the rounding of the closed form actually computed about that slid datum), but its number differs with the place, so it is NOT admitted by the sentence's letter: the place leaves the slide through it.
- Numbers unchanged. Filed work/boxfinish/the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point.md (P2, E). It cites ONEROUND's parked row a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes, which is on oneround/certified-role, not main. Note: on 9016's shape the lane-free arm, and so rounding_bound, is reached only at a dual, where anchor_place is None and no place is read. The row closes when 9016 lands (checked dual-only) or the parked row lands.
- Sweep of every consumer of surface_anchored_at/face_anchored and every caller of anchored_at:
  - closed_form_of→geom_brep::props::curved_face_holding: the flux about the slid datum, i.e. the operation's own result; it returns numbers only.
  - rounding_bound: the leak, filed.
  - quad_lane's lifted closed_form→closed_form_of: same as the first.
  - geom_brep::carrier_eq's coincidence verdict calls anchored_at at the extent's centre, with no door and no place read: not this door.
  - extent.rs rows (cfg(test)).
  No other reader.

SYM MEASUREMENT:
- Tour: `demo-tour certified` (release), branch vs its merge base ff5ac60ca9. Output identical line for line apart from wall-clock times: every verdict, leaf count and worst case, and `0 refused` on every row.
- The path is exercised: an instrumented branch build counted 22,928 place reads at Interval and 20 at Sym<Interval> in that run. So the 20 places that are now unknowns where main made literals moved no verdict and caused no refusal.
- editor-core's revalue_corpus runs at Sym<f64>, whose value channel is a point. The slide keeps a point coordinate, so no place is read there and the corpus cannot move by construction (not run separately).
- Result: no re-valuation refuses that main performed, and no result showed that differs by place. Nothing to stop on.

(b) accepted as-is. Scratch worktrees and tour targets removed; no background jobs running.
