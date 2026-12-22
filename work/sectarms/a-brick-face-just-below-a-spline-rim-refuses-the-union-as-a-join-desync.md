---
id: a-brick-face-just-below-a-spline-rim-refuses-the-union-as-a-join-desync
kind: issue
title: A brick's face 1e-16 to 1e-10 m below a lofted cylinder's rim refuses both unions JoinDesync, a broken-kernel refusal
status: closed
opened: 2026-12-14
priority: P1
cost: M
refs: [a-spline-walls-rim-flush-on-a-plane-face-mints-no-carried-arc]
branch: sectarms/rimzero
pr: 9418
closed: 2026-12-15
---


Filed by the `sectarms/flush-rim-carried` fix pass (2026-12-14), from
PR 9303's review.

## What

The lofted cylinder (r = 1, h = 2, `lofted_cylinder` in
`crates/sweep/tests/spline_subtract_intersect_census.rs`) stood on the
brick `[−2, 2]² × [−1, dz]`, its bottom rim at `z = 0`. Both unions,
`O ∪ B` and `B ∪ O`, at the default ε (`1e-9`):

| `dz` | main (`1570d62a74`) | PR 9303 |
|---|---|---|
| `0` | `GermSectionUnbuilt { why: Carry(Unminted(WallRegion)) }` | builds, `V = 2π + 16` |
| `+1e-13`, `+1e-10` (top above the rim) | not measured | builds |
| `−1e-16`, `−1e-13`, `−1e-10` (top below the rim) | `JoinDesync { what: "a site lies on no component of its section" }` | the same |
| `±3e-9`, `±4e-9` | `Escalated { Coincidence(EdgeOnPlane, Moot), predicate: "curve_face_pose_plane_offset" }` | the same |

The review measured `−1e-13` and `−1e-10` on both heads, and `−1e-16`
and `−3e-9` on main.

`JoinDesync` is the join's rendering of a site the carried section
reads on no component (`crates/geom-brep/src/pair_section.rs:4610`,
mapped at `crates/topo/src/boolean/join.rs:3967`). The census counts it
as a broken kernel (`kernel_invariant`,
`crates/sweep/tests/common/op_census.rs:60`), not a typed frontier.

## Why it is read as a desync (not yet measured past this)

With the brick's top below the rim, the wall's bottom row stands
within the band above the brick's plane, on the side the wall rises
away from. The section's boundary pass reads that side clear, the
exact empty answer (`ssi::boundary::clears`, C3), so the section holds
no component along the rim. The join has meanwhile decided the rim
edge lies on the brick's face within the band (`EdgeOnPlane`), and
reads the rim's sites on a section that has nothing there. A tilted
brick (`3e-13` rad about `x`) puts half the rim on each side: there the
pass reports a `Side` region, and its row refuses at limb 3's side arm
(PR 9303's `CarryRefusal::SideRow`, typed), since the side arm holds no
stretch the pass reads clear.

## Why it matters

It bounds what "flush" means for
`a-spline-walls-rim-flush-on-a-plane-face-mints-no-carried-arc` (P0):
a rim exactly on the plane or within the band below it builds, and a
rim within the band above it refuses as a kernel defect. Both are one
pose within ε. The band decision (edge on the face) and the section's
exact answer (nothing there) disagree.

## What closes it

The two readings agree for a rim within the band of a plane face on
either side: the union builds, or refuses typed, never `JoinDesync`.
Which reading yields is a C2/C3 question (the side arm's clear test is
Ev's #3862 rule, ruled again on PR 4012), so a fix that changes either
reading goes to Ev first.

## Ruled and built (`sectarms/rimzero`)

Ev ruled on PR 9337: within ε a side's distance is decided Zero (D4),
and zero has no sign; the rim is the edge, certified by its distance
decided Zero, the wall's slope across it one-signed with a margin, and
no exact branch reading apart from it. The boundary pass reports the
rim 1e-16 to 0.9ε above the brick's plane as a `Side` region, its strip
clear or its cover within ε, and limb 3's side arm holds its row, so the
section carries the rim and the join reads its sites on it. Both unions
build closed at `V = 2π + 16`, below and turned
(`a_lofted_cylinder_within_eps_of_a_brick_builds_both_unions`, sweep's
census). Between ε and Kε the pose still escalates at the join's
`EdgeOnPlane`. A shallow wall whose exact branch lies within the band
of the rim but not within ε refuses `SsiError::SideCoincidence`, typed,
never `JoinDesync`
(`a_shallow_walls_rim_within_eps_of_a_brick_builds_or_refuses_typed`). The same wall's
seam ruling, ending on the rim, escalates at the edge–face lane's end
stretch once the brick stands `0.1ε` below the rim: the vertex is
read by where the ruling, continued, meets the face
([a-vertex-within-eps-of-a-face-is-read-by-where-its-edge-continued-meets-it](a-vertex-within-eps-of-a-face-is-read-by-where-its-edge-continued-meets-it.md)).

## Closed (2026-12-15)


PR 9418 merged (`0f3e8f91ec`). "What closes it" is met: the union builds
or refuses typed on either side of the rim, never `JoinDesync`.
`a_lofted_cylinder_within_eps_of_a_brick_builds_both_unions` (tops 1e-16,
1e-13 and 0.9ε below, and the turned brick) passed at the default ε and
1e-12 in the 2026-12-20 nightly (run 50585610945, at `3cee88e99a`);
`a_shallow_walls_rim_within_eps_of_a_brick_builds_or_refuses_typed`
passed at the default ε in the 2026-12-22 nightly (run 50980679397, at `3787c9bca9`, after PR 7537).
The shallow wall's vertex keeps its own row
(`a-vertex-within-eps-of-a-face-is-read-by-where-its-edge-continued-meets-it`).
