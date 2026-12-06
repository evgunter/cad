---
id: the-post-battery-mint-and-p3s-spine-refusal-name-their-edge-on-no-row
kind: issue
title: The post-battery mint's size refusal and P3's spine refusal name their edge on no row
status: open
opened: 2026-12-01
priority: P3
cost: E
---

Two sites in `crates/sweep/src/blend/battery.rs` turn a size refusal
into `BlendError::ComputedSize { at: EntityId::Edge(edge), .. }`, and no
row reaches either through a request:

- `Link::minted` (`crates/sweep/src/blend/battery.rs:301`): the
  post-battery mint's `Unminted::Size`, a trim radius that is no size.
- `spine_regularity` (`crates/sweep/src/blend/battery.rs:735`): P3's
  `SpineMiss::Spine`, a spine decided `Positive` that is no size (an
  infinite `s`).

R1's last note on PR 7929: mutants X3b (`Link::minted` names
`EdgeKey::default()` for `Unminted::Size`) and X3c (`spine_regularity`
names `EdgeKey::default()` for `SpineMiss::Spine`), applied together,
survive all 3009 sweep `ci` tests. 15040 probe requests reached
neither site. The bare record's refusal at the mint is pinned
(`crates/sweep/tests/conic_sizes_are_decided.rs:226`,
`a_frustum_trim_on_the_axis_is_no_size`), and so is the token's
`Spine` refusal on `∞` (`geom` `surfaces::tests::the_spine_token_mints_on_positive_only`).
The edge each site names is pinned nowhere.

Both sites may be unreachable from a request. A trim radius reaches the
mint only after every predicate on its link has passed: the frustum's
plane trim is `fillet3_face_clearance`'s, decided before the band (the
row's doc). An infinite spine needs a ball centre at infinity, which
the finite request radius and the arms' finite feet do not give. Neither
is argued in full.

The fix is either a request-level row that reaches each site and asserts
its edge, or an argument, written beside the site, that the site is
unreachable. If it is unreachable, the site becomes a typed kernel-bug
refusal (`SurgeryInvariant`, as `Unminted::Unregulated` is) rather than
a `ComputedSize` told to the person.
