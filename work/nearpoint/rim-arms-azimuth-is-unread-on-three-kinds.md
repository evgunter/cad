---
id: rim-arms-azimuth-is-unread-on-three-kinds
kind: issue
title: props' RimArms carries an azimuth arm that only the cone's apex level reads, and RimArms::uniform/split are one constructor with swapped arguments
status: open
opened: 2026-12-09
priority: P4
cost: E
refs: [rim-arms-holds-a-level-arm-a-cone-never-reads]
---

Found by the review of VERDICT's PR 8812, which closed this row's mirror
(`rim-arms-holds-a-level-arm-a-cone-never-reads`, a level arm the cone
never read). After it, `crates/geom-brep/src/props/curved.rs`'s
`RimArms.azimuth` is read in one place: `cone_apex_level`'s call to
`require_rim_only_closed`. The cylinder (`RimArms::lengths(radius)`),
sphere (`uniform(R, …)`) and torus (`split(…, major)`) each build an
azimuth that nothing reads. `level_coincides_as`' doc says "the
azimuthal margins keep `major`", but no torus margin reads it.

Also: `RimArms::uniform(r, arm)` and `split(level, azimuth)` are the
same function with the arguments swapped. `uniform`'s doc ("level and
azimuth turn about the same radius") is not enforced by a signature
that takes two independent values.

The fix: give the azimuth only to the kinds that read it, and keep one
constructor.
