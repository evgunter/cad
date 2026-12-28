---
id: a-bores-rim-of-two-half-circles-is-not-seen-to-stand-at-its-radius
kind: issue
title: A bore's rim of two half circles is not seen to stand from its axis at its radius over a box: each half's crest is asked where the axis has no azimuth
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Every point of a circle stands from the circle's own axis at its radius. Where the rim is one closed edge, as a revolve
leaves it, `geom`'s cover reads that: `ArcWindow::at_crest` (`crates/geom/src/curves/boxes.rs`) answers the whole turn's
value without a question. Where the rim is two half circles, as the extrude of a circle leaves it, each half asks whether
its span holds the crest nearest the site, by a `select` on `min(π − h, A·cos h − (p·cos m + q·sin m))`. A site on the axis
has no azimuth, so `p = q = A = 0` and the question is an exact tie. Both answers are the radius there, and the tier keeps
the `select` as an unknown: it takes an arm on a certified sign alone (`SymOp::Select` in `crates/geom-core/src/sym.rs`,
which says that it does not fold equal arms).

**Measured** (2026-12-26), a ring of outer radius 0.75 extruded by 0.2, its bore's radius boxed at 0.25 ± 2.5e-4,
`topo::face_nearest` of a cap from the axis, less the radius: the distance's early form is a tree of `min` and `max` over
`select(min(…), 3/4, 3/4)` and `|r|`, and the difference is undecided over the box, on [-7.5e-4, 5e-4]. The same ring
revolved from its rectangle stands at `|r|` by identity
(`crates/sweep/tests/a_flat_ring_stands_from_its_axis_by_its_bores_radius.rs`).

**What it costs**: no document is known to turn on it. A plate with an extruded hole and a pin of the same radius was the
candidate, and it is held open by another question
(a ray from the pin's own seam along the bore's, which a PR of its own takes); no depth gap of it is open.

**Ways**, neither of these two tried. First: a circle's own axis stands at the radius from every arc of it, and how the rim was built
says that the line is its axis, so an arc's distance from it is the whole circle's, with nothing measured. Second, and more
general: a `select` whose two arms have one form is that form. That drops a decision that may have no value at some member,
so it needs the argument for why no member's own answer is lost.

## A third way, built and parked (2026-12-27)

**It cures the ring and costs 8 to 15% on drives with an extruded bore, for a zero that no document is known to turn on.**
It is branch `boxfinish/a-constant-function-atom-is-enclosed`, at `0b1c6c3c4cd8412380c2db0b56cdcddf76e77839`, reviewed by
nobody.

**The cause.** The question kept is `select(min(π − 2·|atan 1|, 0), r, r)`. A circle's half turn is written `4·atan 1`
(`circle_kernel` in `crates/profile/src/path.rs`), and `sym::signed::enclose_indet` in `geom-core` has no enclosure for an
`atan`, so neither the `min` nor the `select` takes an arm.

**What the branch does.** `enclose_indet` encloses `sin`, `cos`, `tan`, `asin`, `acos`, `atan` and `atan2` where the
argument is a constant. The argument is enclosed over an empty table of parameters, so one that reaches a parameter
declines, and no sign comes off the box (Ev, #3186 and #3283). The ring's caps then stand at the bore's radius by identity
at ± 2.5e-4, 2.5e-5 and 1e-6, where main leaves the first two undecided and reads the third as zero by its number.

| one build with a switch | without | with |
|---|---|---|
| a pin in a ring under a union | 2.86 to 2.89 s | 3.26 to 3.35 s |
| a pin sliding in a bore | 12.7 to 12.9 s | 13.8 to 13.9 s |
| a press fit in an extruded bore, refused in both | 121.0, 121.5 s | 132.3, 133.8 s |
| one-leaf replays of the plate, annulus, link, bracket and rounded pad | 0.80, 0.75, 0.87, 1.4, 2.6 s | the same, with the same receipts |

**Where the time goes**, by a count of instructions on the first: three quarters of the rise is reducing the forms that a
taken arm carries up into its parents, and a tenth is the enclosing.

**What else was found:**

- **Edges of the domain.** `acos` of a constant whose enclosure passes one, `tan` at a pole and `atan2` at the origin
  decline. Across `atan2`'s cut the enclosure is the whole turn, which holds the value on either side.
- **A constant that is zero and is not seen to be** (`atan 2 + atan 3 − 3π/4`) takes no arm.
- **The descent is not memoised.** The most atoms that one read visits goes from 162 to 1,721, on the press fit. Keeping
  each constant's enclosure for the leaf saved no time.
- **The ring alone, and with its pin assembled**, certifies in one leaf at ± 2.5e-4, 1e-6 and 1e-10 with and without it,
  and its record over the box is each of three members'.
- **With the arcsine branch merged in** (`boxfinish/the-sine-and-cosine-of-an-arcsine` at 9e166fc5a3d), `geom-core`'s rows
  and that branch's document rows pass.
- **Hosted**, the fast sets of `geom-core`, `topo`, `sweep` and `editor-core` pass.

**Rewriting `atan(±1)` as `±π/4`** gives the same three zeros, and `geom-core`'s rows pass with it. It is a rule for one
constant, and by reading it moves forms: `sin` and `cos` of a multiple of `atan 1` reach a `√2` form by rule D today, and
would become functions of `π/4`. Its cost was not timed. It takes the same arms, so I expect the same rise.

**What would bring it back**: a document that stays open at this question. The first named was PR 11851's press fit in an
extruded bore at ± 1e-3 of the bore's radius. Driven 2026-12-27 with the branch merged on main `fff221fe307`, it certifies in
one leaf with the branch and without, in 21.1 s and 19.5 s (two runs each). So it does not turn on this either.

**The second way above, by reading only.** I believe its argument can be made: a decision with no value poisons the
`select`'s number, which is asked before any form and refuses, and a poisoned form still poisons the node ahead of the
fold, so the fold forgets a question and loses no member's answer. It evaluates nothing. It does carry an arm up, the common one, as the branch does, so
the three quarters above are saved only on the `select`s whose two arms differ.

**Done when** the extruded ring of that test stands at its bore's radius by identity as the revolved one does.
