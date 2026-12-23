# What a moved direction holds — round 3 (designer B)

Read: PR 9965 with its comments. Probes added: `probes/read_cost/` (Rust, outside the kernel),
`probes/probe6.py` (exactness), `probes/probe7.py` (the repeated turn).

**Recommendation (likely): take Ev's state.** A direction stores a vector as made and is read as the unit
vector along it. The argument, stated without the question: under the agreed state no stored value is ever
exactly what the type says it is, so the text needs "means the nearest", a rule for when to make a result
unit again, and an exception to that rule. Under this state every vector with a finite nonzero length *is*
a direction exactly, so the type's claim is one `f64` can hold and can check, and all three go.

**1. The state, kind by kind.**
- *Two types, and a frame's axis differs.* `Direction` is what is stored: a vector as made. Its read
  returns a *unit vector* (today's `UnitVec3`, now a value just computed and never a stored claim), which is
  what a signed distance or a line's point needs. A frame stays as PR 9007 approved: twelve numbers have no
  form in which every state is a rotation, so a frame is stepped at its mints and its axes are read as unit
  vectors directly. One principle, two means: store a form whose every state is valid where one exists.
- *A plane's normal, a cylinder's or cone's axis* are slots of that surface's frame in this kernel, so
  they follow the frame and this changes nothing for them.
- *A line's direction* is a `Direction`. Its point at `t` is `o + t·unit(v)`; a motion stores `M·v` as
  computed and keeps `t`. The same for a user's or a file's stated direction, and for a chord `p1 − p0`.
- *One derived in passing.* A cross product, or `c·u + s·w` on two axes, returns a vector. Whoever needs
  its direction decides that it has one (the pose decided before a formula divides, as today) and holds a
  `Direction`, or reads the unit vector once and uses it. Nothing asks whether the sum came out unit.

**2. What each scalar gains or loses.**

| | Stored | The read computes | Asked of the stored numbers |
|---|---|---|---|
| `f64` | the vector as made, exactly | `v/|v|`, rounded as any formula is | parallel, perpendicular, side: exact for stated vectors |
| `Interval` | a box; a lifted `f64` vector is a point box | one interval quotient | the same, on a point box |
| `Dual` | value and tangent as made | the quotient rule, exact for any path | signs of the value |
| `Sym` | the expression as made, no root | one root per read | identities with no root in them |

- *Held exactly that is not today* (measured, 100,000 small-integer vectors). A direction and a multiple
  of it: the agreed state stores different bits for 45.9% of pairs and a cross product that is not zero
  for 30.0%; as made, 0%. Perpendicular pairs: a nonzero dot for 70.9% against 0%. A file's one-decimal
  ratio triple read, written and read again: the stored unit moves in 48.9%; the stored vector never.
- *Lost at `Interval`*: a computed box the agreed state would keep is widened by the read's quotient (the
  2 to 3 times PR 9965 reports), at every read and not at three sites. A lifted `f64` direction loses
  nothing: its read is the enclosure the crossing computes today. *`Sym`*: a root at each read where a
  mint took one once; I could not size it (unsure).
**3. What it costs.**
- *The division* (Rust, 50 million calls). `Line::at`: 2.1 ns with a stored unit, 3.4 ns reading the unit
  each call, 2.4 ns as `o + (t/|v|)·v`. `(p − o)·d`: 2.0 against 2.3 ns. In a chain where each `t` depends
  on the last point: 5.2 against 5.4 ns. So about 1 ns a read, and a loop that reads one line many times
  reads its unit vector once. I ran no kernel profile (unsure where the hot reads are).
- *The unit vector held beside the vector* is one fact stored twice: every mover must keep the second
  in step, which is the rule this state deletes. Not recommended, and at 1 ns not needed.
- *Bit comparisons.* `injective::stated_parallel` and the sweep's still step ask "one direction, exactly"
  by equal bits. Equal bits would then mean "one stored vector", which is narrower. The exact question
  becomes askable: the stored vectors' cross product is exactly zero and their dot has a sign. It finds
  the 45.9% that bits miss today. Lines moved by one motion keep equal bits where they had them, as now.
- *Length out of format.* The mint decides it, as `UnitVec3::new` does today (`NonFiniteLength`,
  `UnderflowedLength`, `Degenerate`): a `Direction` is a vector whose length is finite and not zero, an
  exact fact at `f64` that a motion keeps (the stored length drifts 418u in 100 turns, read by nothing).
**4. PR 9965's two decisions.**
- *Decision 1 gets shorter.* "An operation whose rounding can shift the length makes its result unit
  again" goes, and its exception with it: every operation stores what it computed. So does "nothing
  measures how far off they are": there is no "off". A direction's image no longer needs an isometry to
  be a direction; only the line's parameter does, and its map is already typed. What stays: the meaning,
  the line's point, the parameter kept, the factor deleted with its readers.
- *Decision 2 changes form and keeps its point.* A door may take any three numbers, and the door decides
  that they have a direction. What no door can take is a claim that they are unit, because no stored
  thing is. `checked`, `held` and `stated` go as before, and so do `through_isometry`'s measurement and
  the typed reflection door I asked for in round 2.
- *The repeated turn does not move*: 427.8 worst for the agreed state and 427.8 for this one on the same
  400 lines (112.6 and 112.5 with the motion stepped). The miss is the motion's stretch against arc
  length, which both keep. The unit still waits for the motion step.

**5. The README section** (128 words):
> **A stored direction.** A direction stores a vector as given or computed, and means the unit vector
> along it. Every vector of finite nonzero length is therefore a direction exactly, and nothing
> makes one unit again: an operation that moves a direction stores the image it computed. A reader that
> needs the unit vector asks for it (today, the vector over its length at each read); a
> question that needs no length reads the stored numbers. A direction is made by deciding that a vector
> has one; nothing can claim three numbers are unit. A frame's axes are not directions: a frame means the
> rotation nearest them. A line's point at `t` is its origin plus `t` times that unit vector, so a rigid
> motion keeps its parameter.

**What would change my mind:** (a) a kernel profile showing reads of one line's unit vector that cannot
be hoisted and cost more than noise; (b) a `Sym` or wide-box `Interval` reader for which a root or a
quotient per read turns a decided answer into a refusal; (c) a wish for one rule across frames and
directions, which the agreed state has and this gives up. I weigh (c) below the exact type.

**Confidence.** The state over the agreed one: likely. Two types, the frame unchanged, the repeated turn
unmoved: sure. The `f64` cost: likely (a microbenchmark, not a profile). `Sym`: unsure.
**Not checked:** which of the roughly 184 struct fields holding a `UnitVec3` are stored directions and
which are values read once. The unit sorts them: a held unit vector that is later moved brings the
deleted rule back.
