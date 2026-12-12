---
id: findings-at-rest-whose-words-break-the-concision-standard
kind: issue
title: the coplanar merge's at-rest refusals, the aimed pair's and the shell role's render past the at-rest concision standard: a stage prefix, a Debug dump or arena key, no recourse, no decision named, over 75 words
status: closed
opened: 2026-12-09
priority: P2
cost: M
closed: 2026-12-09
pr: 8269
---


Filed 2026-12-09 by the EMBEDCORNER gate-standing lane (PR 8269), from its closure run 48346020607.

## Finding

`editor-core::all refusal_concision_at_rest::every_at_rest_finding_renders_to_the_standard` (`crates/editor-core/tests/refusal_concision_at_rest.rs`) renders every sample of `topo::test_support::validation_error_samples()` through the viewer's five wrappers ("at rest", "finish", "leaf", "product", "checks, product") and holds each to `test_utils::refusal::problems`: 75 words, no stage prefix, no `Debug` struct, no arena key, exactly one recourse, and an escalation that says what it decided.

PR 8269 added samples for arms the gate-standing agreement row reads (`finish::standing_tests::a_finding_stands_as_its_ending_reads`), and these render findings whose words predate the PR and break the standard. The PR changed none of these sentences; its samples exposed them.

- **`ValidationError::MergeUndecidedAtRest`**, ten arms (`Band`, `GroupNotClosed`, `InputNotClosed`, `KeptBoundaryMixed`, `KeptBoundaryOffFace`, `Pcurve`, `PeriodClosure`, `PoisonedSurfaceDescription`, `ResultNotClosed`, `UnsupportedConfiguration`), rendered by `crates/topo/src/validate.rs:5212` (`refusal => refusal.write(f, at)`) through `MergeCoplanarError`'s own sentences (`crates/topo/src/merge_faces.rs:1231`–`1430`):
  - every one carries the stage prefix "merge_coplanar_faces:" (e.g. `merge_faces.rs:1347`, `Self::Band { error } => write!(f, "merge_coplanar_faces: {error}")`);
  - `KeptBoundaryMixed`, `KeptBoundaryOffFace`, `Pcurve`, `PeriodClosure`, `PoisonedSurfaceDescription`, `UnsupportedConfiguration` dump an arena key or a `Debug` struct (`merge_faces.rs:1272`, `1279`, `1284`, `1348`, `1379`, `1417`);
  - `InputNotClosed`, `ResultNotClosed`, `GroupNotClosed`, `PeriodClosure`, `PoisonedSurfaceDescription`, `UnsupportedConfiguration` state no recourse (e.g. "merge_coplanar_faces: input is not tier-2 (0 errors)", `merge_faces.rs:1231`–`1247`).
- **`ValidationError::OrientationUndecided { reading: OrientationUnread::Pair(_) }`** (`crates/topo/src/validate.rs:5547`), through the aimed pair's words (`crates/topo/src/side_reader.rs:190`, `PairPayload`): it names faces as `FaceKey(null)` keys, escalates without saying what was decided ("a ray aimed at face FaceKey … met face FaceKey and face FaceKey in band of each other"), and runs 87–95 words in the wrappers.
- **`ValidationError::ShellRoleUndecided { error: ShellClassifyError::RayInBand { .. } }`** (`crates/topo/src/props.rs:6824`): the same pair payload behind the shell-role wrapper, with the same three faults, 87–95 words.
- **`ValidationError::ShellRoleUndecided { error: ShellClassifyError::Props { .. } }`** (`crates/topo/src/props.rs:6929`): the nested volume sentence behind the shell-role wrapper runs 76–84 words.

## Fix

Re-word each at its home, not in the row: the merge's at-rest sentences without the stage prefix and `Debug`, each with its recourse; the aimed pair naming its faces in words and its decision (which side of the shell the material lies on); the shell-role wrapper short enough that a nested sentence fits. The row then passes with the samples kept.

## Closed

Closed in PR 8269 itself (R1's re-review made the red the PR's to fix before merging): each sentence re-worded at its home.
- The merge's ten arms (`merge_faces.rs`, `MergeCoplanarError::write`) drop the "merge_coplanar_faces:" label and every key. They end in the shared defect ending at a door (`InputNotClosed`, `ResultNotClosed`, `GroupNotClosed`, and `PoisonedSurfaceDescription` at rest), in "no way through yet" (`UnsupportedConfiguration`, `PeriodClosure`, which now stand row 2), or in the recourse they already carried.
- The aimed pair (`side_reader.rs`, `PairPayload`) names its question ("whether the two faces a ray aimed at … met stand apart is undecided") and no keys. `ShellClassifyError::RayInBand` renders the pair alone.
- The shell-role wrapper is "a solid's shells cannot be wound:", short enough for the nested volume sentence.
- `PcurveMintError::Unminted` names "a face", not its key.

The concision row passes with every sample kept.
