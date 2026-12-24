---
id: an-owed-roots-enclosure-is-as-wide-as-the-band-at-the-tightest-one
kind: issue
title: At Interval and ε 1e-12, a root solved for beside two found meetings encloses as wide as the band, and the pair refuses where f64 answers
status: open
opened: 2026-12-24
priority: P3
cost: S
---

Found while closing
`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots`.

Where two found meetings stand at one root, `unfound`
(`crates/geom-brep/src/curve_pair/pose.rs`) solves for the other
(`Range::roots`). At `Interval` a root crossed at a shallow angle encloses to
about `u·r/sin ψ`, `ψ` its angle from the crest, and at ε 1e-12 that is the
band's own size. **Measured**: an arc of radius 0.375 with a gap of 40 ε and a
line through it turned `1e-3`, at ε 1e-12: `Escalated` on
`PairWalkRead::PairGap`, the gap `[0, 4.8e-12]`. At `f64` it reads three
meetings. At a turn of `1e-2` both read three.

In 27,000 random near-closed arcs `Interval` refused 651 reads that `f64`
answered at ε 1e-12, 2 at 1e-9 and none at 1e-6. Nearly all of the 651 are
pairs that main answered with the crossing left out.

**A possible cure, not tried**: offer the reflection of a found meeting where
the solved root encloses wider than the zero, since it is linear in the found
angle. It stands as far off the root as the found meeting does off its own, and
on a thin ellipse it can ring onto a found meeting and hide the root
(`reflected`), so it needs that guard against every found meeting.

**Closes when** the line above reads at `Interval` at ε 1e-12, or this is
declined.
