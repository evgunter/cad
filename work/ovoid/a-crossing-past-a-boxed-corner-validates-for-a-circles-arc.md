---
id: a-crossing-past-a-boxed-corner-validates-for-a-circles-arc
kind: issue
title: A shallow crossing beside a shared corner reads NonSimple where a span decides it and Ok where none does, so the scalars disagree
status: open
opened: 2026-12-26
priority: P3
cost: M
---

A leg back over the arc it leaves, from a corner under ε off that arc, crosses it at
about `off / t` from the corner, where `t` is its turn from the arc's tangent. Until
then the two part by at most ε. That is **within the tolerance, however far along the
crossing is**: near the corner they share, two neighbours are within the band, and how
far that runs is not measured (`[topology.census]`). So `Ok` is right, and what is
wrong is that `Profile::validate` gives it only sometimes.

`candidates` (`crates/profile/src/seg.rs`) reads the crossing against both spans. Where
both hold it, the pair is a `Crossing` and the loop is `NonSimple`. Where one is
undecided, the corner settles it (`end_in_stretch`) and the loop is `Ok`. Which it is
depends on the scalar, the width of the box, and how near a full turn the arc is. None
of these is the geometry's (`[intrinsic.contingent]`).

**The loop.** An arc about the origin of radius 1.5, from phase −0.1 to 0.7; its end
corner moved out along the normal by `off`; a line back over the arc, turned inward by
`t` and `t` long; a closing line. The lobe is `off` deep.

| ε | `off` | `t` | the crossing, from the corner | `Interval` | `f64`, both ends |
|---|---|---|---|---|---|
| 1e-6 | [0.5, 0.9]ε | 30√ε | 17 to 30ε | `Ok` | `NonSimple` |
| 1e-9 | [0.5, 0.9]ε | 300√ε | 53 to 95ε | `Ok` | `NonSimple` |
| 1.37e-12 | [0.5, 0.9]ε | 300√ε | 1,424 to 2,563ε | `Ok` | `NonSimple` |
| 1.37e-12 | [0.5, 0.5]ε, [0.9, 0.9]ε | 30√ε, 300√ε | 1,424 to 25,640ε | `Ok` | `NonSimple` |

At 1e-6 and 1e-9 the boxes of no width refuse. `f64` disagrees with itself as well: with
the arc on the unit circle and 6.2 rad long, and `t` = 0.006, the same crossing is `Ok`
at all three ε, since the arc's span reads it in band.

**What a fix has to say.** A crossing that both spans hold, beside a shared corner that
stands within ε of both carriers and nearer it than the carriers' other crossing, is the
corner's too. `end_in_stretch` asks just that, of a crossing that a span leaves
undecided. Nothing wrong is accepted meanwhile: the fuzz row
`a_corner_that_reads_clear_hides_no_lobe_past_its_own_offsets`
(`crates/profile/src/seg_reach_fuzz.rs`) holds what validates to that bound.

**The bound for two arcs is up to 2ε, not ε.** Consistency lets a corner stand up to ε
off its own arc, and the settle up to ε off the other's, so with the corner between them
the arcs can part by both. A line starts at its corner, so beside one it is ε. Drawn
evenly over those offsets, about a fifth of the arc pairs that validate with a crossing
past the band have a lobe between ε and 2ε, the deepest 1.99ε.

An ellipse's arc goes through the planar reader, and was not looked at here.
