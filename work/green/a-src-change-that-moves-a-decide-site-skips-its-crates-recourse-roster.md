---
id: a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster
kind: issue
title: A source change that moves or adds a decide site skips its crate's recourse_roster census on the PR gate, so it reds main
status: open
opened: 2026-11-11
priority: P4
cost: E
refs: [6809]
---

Filed by PCERT's orchestrator (two main reds in one day).

## What

Each crate's `recourse_roster::every_decided_name_is_read_and_every_site_is_listed` (geom-core, geom-brep, editor-core; topo's `every_decided_name_has_its_door_and_every_site_is_read`) is in the slow set (`.config/nextest.toml`, the `ci` filter). The per-PR gate runs a slow test only when the PR adds or edits it, or names it in an added line. The census reads the crate's `src/`, though, so a PR that moves, adds or renames a decide site, and never touches the roster file, passes its gate and reds main at the next nightly.

On 2026-11-10/11 this happened three times:
- geom-brep, after PR 6755's forwarder rule: PCERT's PR 6531 (`spline_incidence_as` forwarding to a new helper) and sectarms' PR 6518 (a pose test's `decide(x, …)`). Fixed by PR 6809.
- geom-core: onehome's 6717 (the rigidity loop moved from `check_rigid` into `admitted_for_a_suite`). Fixed by PCERT's geom-core roster PR.

## Evidence: nightly 42965378060 (main `b2916558d9`), the same class beyond the rosters

Six more tree-wide source censuses in the slow set went red on main since nightly 42761779270 (`50cfcf499d`), each moved by a PR that never touched the census file. The shape is the same as the rosters': the census reads a crate's or the tree's `src/`, and the gate selects it only when the diff names it. `work/ciw/tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site.md` covers geom-core's; these reach editor-core and pncad-py too.

- geom-core `bounds_census`: PCERT's PR 6532 (`edge_nurbs.rs`'s `knot_lines`, a new sole `T: Bounds` door). Fixed by tint's PR 6818.
- geom-core `certified_endpoint_census`, three sites:
  - spiricarm's PR 6521 (`pcurve_cache.rs`'s `limb2_offset_sup` spindle grading, 2 reads);
  - spiricarm's PR 6509 (`props/quad/projected_edge.rs`, 1 asking read);
  - after the nightly, spiricarm's PR 6805 (`props/quad/rotational.rs`'s `piece_reach`).
  Dispositioned by PCERT's `pcert/nightly-slowset-reds`.
- geom-core `sym_rule_f_rows`: spiricarm's PR 6806 (a copysign mint site in `crates/mesh/src/walk.rs`, 0 → 1 between `eb319b9d^1` and `eb319b9d`).
- editor-core `node_standing`: onecopy's PR 6735 (`eval/mod.rs` 33 → 35 and `eval/parts.rs` 1 → 2 node-result reads, between `1ed46561^1` and `1ed46561`).
- pncad-py `prose_census` (`no_raise_site_composes_a_debug_rendering_into_its_message`): reads' PR 6555 (`crates/pncad-py/src/py/select.rs`'s `message`, a `Debug` rendering, at `a5e6a785`).

The fix above generalises: select every slow-set census whose walk reads a crate's `src/` when the diff touches that `src/`, not only the rosters.

## Fix

Have `scripts/ci-filter.py` select a crate's roster row whenever the diff touches that crate's `src/`. Each roster takes 2–8 s, so this costs one test per touched crate. The alternative is to move the rosters into the fast set if they can be made to fit the bar.

## Evidence: a slow-set behaviour row that guards another program's change (PCERT, 2026-11-11)

The same gap reaches rows that are not censuses.
`a_bending_carrier_on_a_spline_wall_takes_the_general_lane::a_stated_wrong_general_row_keeps_its_term_{f64,interval}`
guard PCERT's `a-minted-refusals-provenance-is-guarded-only-by-its-doc`
and sat in the slow set. PR 6815 changed
`geom_brep::certify`'s stated-image route, never named them, and
turned them red on main; only the nightly saw it (filed and fixed as
PCERT's `main-red-the-stated-wrong-general-rows-refuse-chart-image-unavailable-in-the-slow-set`).
This row's fix would not have run them either: 6815 touched
geom-brep's `src/`, and the rows are topo's, a downstream crate's. A
behaviour row in the slow set that guards an upstream crate's change
needs selecting by the paths it guards, not by its own crate. (The fix
moved the f64 row to the fast set, 0.352 s hosted; the Interval row,
0.467 s, stays slow.)


The same PR showed a second hole in "the PR that edits a slow test runs
it". `scripts/slow_set.py`'s `is_new` reads a row as edited only where an
added `.rs` line spells its leaf name. The fix rewrote the rows' shared
generic body (`a_stated_wrong_general_row_keeps_its_term::<T>`) and left
the two `#[test]` wrappers alone, so its first gated run (run
43019583177) selected 0 slow tests. Naming the rows in the generic's doc
made the gate select them.

## Recurrence, noted by PCERT's orchestrator (2026-11-11/12)

The class came back three more times in one sitting. Each time, geom-brep's `recourse_roster` went red on main after a merge, and PR CI never ran it:
- onehome 6717: a `rigid_motion.rs` site, mended by PR 6813;
- sectarms f0f80143: a test operand `x`, mended by PR 6842;
- band 72188539ad: two closures that forward their callers' names, mended on `pcert/roster-band-rows`.

Each occurrence costs a main red and a mend. The priority is green's call.

## Evidence: nightly 43371638371 (main `e36675c1`), six more

Each moved by a merge that never touched the census, each greened on `green/censuses`:
- topo `recourse_roster`: PR 6891 (`af389cfc0a`, `sectarms/spline-ring-winding`), three `IsoPiece::travel()` calls read as the declared `travel` carrier.
- geom-core `certified_endpoint_census`: CLEAR's PRs 6885, 6892, 6894 and 6905 (`clearance.rs` +3, `injective.rs` +16).
- topo `face_normal` fold guard: PR 6823 (`mesh/walk.rs`'s wrap strip) and PR 6894 (`injective.rs`'s corner quarter-turn).
- test-utils `hand_written_impl_census`: PR 6811 (`ee63af5d67`, `NodeFrame`'s `PartialEq`).
- editor-core `node_standing`: PR 6431 (`viewer/src/session.rs`), on top of PR 6735's two files above.
- While that PR was in review, PR 6907 (`280d7c0d87`, `clear/curved-corner-2`) added `present_plane_vertex` to `injective.rs`: 7 more endpoint reads and a third sanctioned `1.0` for the fold guard.

The gate self-tests are not this class: `reporting-margin-door.sh --selftest` went red when PR 6820 made `topo/src/validate.rs` a mint site that the clean fixture then overwrote.

## 2026-11-17: geom-brep again (ONEHOME)

geom-brep's `recourse_roster::every_decided_name_is_read_and_every_site_is_listed` reds on main `f50b58e2f3`: `certify.rs`'s two indirect `spec` sites moved from `mint_checks` and `run_checks` into `CheckSpec::of` and `CheckSpec::turn`, and the roster still listed the old functions. Found merging main into ONEHOME's `onehome/span-foot`; fixed by renaming the two entries (branch `onehome/recourse-roster-certify-spec`).

## 2026-11-21: topo, from PR 7143 (ONEROUND)

topo's `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` reds on main `5341f713`: "an indirect site not listed: surface_group.rs: read_identity#1(coaxial_margins(self.axis, circle)…)" and the same entry with `rim` "the census no longer finds". PR 7143 (`oneround/lever-doors`, merge `02804869`) renamed `CoaxialWith::holds`' argument from `rim` to `circle` in `crates/topo/src/surface_group.rs` and the roster kept the old spelling. Green on the merge's first parent `0ad2e0b5`. Fixed by re-spelling the one entry (branch `oneround/cone-probe-red`); the other six crates' rosters pass on that branch.

**2026-12-24:** a decide door takes a variant of a closed enum (`geom_core::decisions!`) and never text (PR 9460), and the census this row is about, `test_utils::source::predicate_census`, is deleted with every roster that ran it. A diff that adds or moves a decide site is checked by the compiler, on the PR that makes it. The other tree-wide source censuses this row lists are `work/ciw/census-source-reading-tests-leave-the-slow-set.md`'s, which moves each out of the slow set.
