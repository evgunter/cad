---
id: a-slanted-pairs-meeting-at-no-proved-angle-is-not-held
kind: issue
title: A slanted pair's meeting at no proved angle is not held to its spread
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `onecopy/walk-touch-spread` (PR 10371). A line and a conic, or two conics, that lie in one plane but for a slant within the band can meet at a root where no angle is proved (`Root::Unread`, `crates/geom-brep/src/curve_pair/pose.rs`, "A slanted pair in one plane"), and the meeting is `MeetingKind::Undecided`. The walk's undecided meetings are held to their closest pair (`Found::placed`). These are not (`Holds::Posed`, `crates/geom-brep/src/curve_pair.rs`), so nothing bounds how far two readings of one can lie apart.

**Holding them the same way loses a right answer**, which is why they were left. With every undecided meeting held, one test of the `curve_pair` suite changes: `meet_rows.rs`, `a_touch_parted_about_its_roots_meets_at_both`. A circle of radius `10⁻³` and a line `0.9·10⁻⁹` inside it and `0.9·10⁻⁹` above its plane meet at two roots, `1.34·10⁻⁶` either side of the touch, at the band `(10⁻⁹, 1.05·10⁻⁹)`. Each root is placed exactly, with no slack. The bound still finds no closest pair, since the gap's term (`2·G·K = 1.8·10⁻⁶`, the slant times the circle's curvature) is as large as the angle's square.

**A second kind joined it with PR 10332.** Two crossings that ring as one meeting are now `Undecided` (`Found::stands_for`), where the meeting was a `Crossing`. It is reported at whichever crossing was read first, and the two lie up to the band's escalation apart, so two readings of it can part by that much. A closed form's are not held either, by `meet` or by the in-plane door (`InOnePlane::meet`), which has no slanted pair but has these; the walk's are. This one is from reading the code and has no pose yet.

**No misplaced slanted one was found.** Circles of radius 3 to `10⁹` zeros and lines across them at slants up to three zeros, each read on five spans and in both orders, gave 18 undecided meetings out of 6,924. No two readings of one lay more than `0.99` zeros apart, which is near enough to one that a wider search may pass it.

**Done when** either a bound for a slanted root is held (its residual is a first harmonic, so its root's conditioning is in closed form), keeping that test green, or it is argued that two readings of one cannot part; and a meeting that stands for two crossings in one plane is held or refused.
