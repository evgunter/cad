---
id: a-direction-in-the-plane-is-multiplied-on-and-never-read-back-to-unit
kind: issue
title: UnitVec2::turned_by and reflected_across store a product as a unit pair, and nothing in the plane reads it back to unit
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge]
---


`geom_core::UnitVec2` (`crates/geom-core/src/linalg/unit_vec2.rs`) holds
a pair of numbers taken to be unit. Two operations make a new pair by a
product and store it as unit: `turned_by` (an angle sum) and
`reflected_across` (`2(u·d)d/(d·d) − u`). Each is unit over the reals and
a few roundings off it at `f64`, and nothing reads the pair back to
unit, so a chain of them drifts a rounding at each step. The rule for a
direction of three numbers (`crates/geom-core/README.md`, "A stored
direction") is that the type stores what was computed and its one read
returns the unit vector along it. In the plane the same rule asks the
same change.

**What reads one.** `profile/src/path.rs` turns a leg's ray by each arc's
sweep and carries it to the next leg, so a path of `n` arcs multiplies
`n` times; `profile/src/stride.rs` and `sweep/src/swept.rs` take the
result as a director, and a line leg's far end is the director times a
length.

**Weighed with the three-number type, and left out of its change**: the
two types share no code, about 290 sites in 32 files name this one, most
in `profile`, and a `UnitVec2` also stands for an angle's cosine and
sine, which `turned_by` reads as a rotation. Whether that use keeps a
type of its own is the question to settle first. How far a long path's
end drifts has not been measured.
