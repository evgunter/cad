# Review brief — a dual pierces a spline face on the value channel (PR 9148)

**PR** 9148, branch `scalar/a-dual-pierces-on-the-value-channel`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`. The FROZEN HEAD is named in your prompt.
**Row** `work/scalar/a-dual-pierces-a-spline-face-on-the-value-channel.md`.
**Implementer brief** `briefs/a-dual-pierces-on-the-value-channel.md` on branch `scalar/briefs`.
**Ratified text**
- `crates/geom-core/README.md` DL5.2: a place is an `f64`, and a bound never becomes a `T`.
- DL5.3: code reached through the value view returns a selection, decided on the value channel.
- `docs/DUAL-DESIGN.md` DL1: a dual's value channel IS the plain-`T` run bit-identically.

**Tier** SINGLE, FULL (claims and style).

## Claims to falsify

1. **Every reader retyped to `T::Value` ends in a decision, and none builds stored geometry.** The PR body tabulates the reader families. Construction that reads the value channel drops the dual's tangent from what it builds, a DL1 breach in the tangent channel that no value-channel row can see. Find any such reader. The candidates to read hardest:
   - `CarriedSection::ray_along` ("the nearest ray": is the ray then stored or built on?);
   - `cone_apex_plane`'s nappe pick;
   - `Folded::of`;
   - `cone_classes`' `Cone::gathered`;
   - `recl.rs`' line cone;
   - the `without_tangent` conversions on `BoundSupport`, `ConicArc`, `FaceBend`, `FaceDatum` and `link::{Reading, Round, Fan}`: is any converted value later turned back into a `T` and built on?

   The PR names two construction readers kept at `T` (`build_sectors`' `Datum::Plane`, `pierce_apex_germ`); check there are no others.
2. **A dual answers as its base build.** Beyond the bump and ridge rows, run the dual corpus (`editor-core`'s `m10_di_dual_corpus`, `dual_slots_counts`, `e4_dual_door`) and any `topo` or `sweep` dual rows that reach a boolean. Compare a dual build with its base build on a body whose boolean pierces a spline face, if one exists at a reasonable cost. Report any row that moved.
3. **`cone_apex_plane`'s change does not move a non-dual build.** On main an undecided `a·g` turned the axis by the hull `[−1, 1]`; now it refuses `JoinDesync`. That reaches `f64` and `Interval` too.
   - Test the claim "a ruling makes the cone's half-angle with its axis, so `a·g` is never near zero on a valid cone" with narrow and wide cones at `Interval`.
   - Run the cone-apex boolean rows at base and head, and say whether any body now refuses that built before.
4. **`ScalarLanes::chart_arm` re-enters no bound as a `T`.** At `Interval` it is a `concrete` `from_f64` site: say whether it is exact, i.e. the arm an `f64` place. At `Sym` it goes through `from_computed`, with an `owed` marker. Run the gates (`scripts/gates/*`, the bounds allowlist, the from-computed marker gate) and confirm the marker is the right one and named in the lever row.
5. **The deletions are total.** `NurbsLaneOf::chart_point_normal`, `face_normal::spline_pierce_normal`, `PierceNormalRefusal` and `ChartArmRefusal::NoLane` are gone. Look for any user in `demos/*`, `tools/*`, `benches`, `pncad-py`, doc tests and the python stubs. Check also that nothing still documents `PierceLeverUnread { cause: NoLane }`.
6. **No golden, demo frame or K baseline moves.** Read the hosted run's step conclusions, not job names: the slow set, the demos tour walk, the closure tests. Run what the hosted run skipped and the change reaches.
7. **The filed rows are true and correctly homed.** The PR files `work/encl/an-interval-pierce-of-a-spline-face-reads-its-arm-over-a-reach-that-is-no-point.md` and `work/scalar/a-dual-seam-reads-no-spline-arm-where-its-base-reads-one.md`, and adds notes to two rows, one of them SHELL's. Reproduce the `Interval` `Poisoned` measurement (a point reach reads, a reach one hair wide refuses). Say whether each filed row states a defect in the code as it is, with citations.

8. **What the PR did beyond the row is right.**
   - `bound_side.rs` `ChartLever` (behind `sectors.rs` `charge_lever`) now reads the arm through the same `ScalarLanes::chart_arm` door, and the public `ChartArmRefusal::NoLane` is deleted. Check that the charge answers at a dual as its base build does.
   - The row `sectors.rs` `a_spline_face_with_no_arm_read_refuses_the_charge_by_name` was deleted. Say whether anything now pins the charge's spline-arm path.
   - `link.rs` `the_link_decides_only_through_its_doors` pins `cone_classes`' bound-side site by its text, and the PR moved the pin with the spelling. Confirm the fence it states is unchanged: a guard edited by the change it guards needs its mutant shown red.
   - `.config/nextest.toml`'s `ci` filter lost an entry.
   - The sweep's blind spot: lane holders threaded through parameters (`Option<impl NurbsLaneOf<T>>`). Find one the second pass missed.

## Context the PR does not carry

- Other programs' open PRs touch `vtxfac`, `join`, `insert`, `recl`, `slit` and `mod.rs`. Textual conflicts with them are not findings; a shared hunk whose meaning changes is.
- `face_normal::tests::no_source_file_folds_the_bit_by_hand` is red on main for files outside this diff (held by GREEN's row).
