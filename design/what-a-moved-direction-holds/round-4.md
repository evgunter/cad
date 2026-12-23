# What a moved direction holds — round 4 (designer B)

Run on the kernel at `df09918427`: `probes/stated-parallel-probe.patch`, a scratch log in
`injective::stated_parallel`, under topo's suite. The rest is read from the tree.

**What moved me: my own half.** I return to the agreed state (likely). All three things I was asked to
find came out A's way.

**I can name no body on which stored unit vectors answer wrong or refuse and vectors as made do not.**
- *`injective::stated_parallel`.* Where the bits differ it does not answer wrong: `line_alike` offers the
  same plane and holds the second edge to the band, which decides it. A refusal would need unit vectors
  further apart than their enclosures are wide, or a band that cannot decide 1u of sine. Logged over
  topo's suite (4,796 of its 6,130 tests ran before my time cap): the reader is reached 3 times, all from its own unit row, by no body.
- *The sweep's still step* (`skin.rs`, `t.is_exactly(next)`). A mismatch composes a least turn of
  rounding size into a reference the code calls a selection ("no claim consumes the step's landing").
  Vectors as made would not help: two tangents of one straight span are computed multiples of each
  other, and their cross product is not exactly zero.
- *Others.* `dihedral_side`'s `l.dir == dir` compares an enum. A's `Curve3::same_content_by` asks "the
  same statement", and a mismatch costs a derivation. I found no fourth. So A's sentence stands on my
  half: no decision turns on the digits. My round-3 figures are true and measure what no reader uses.

**The fields.** About 188 fields or parameters hold a `UnitVec3`.
- *Stored and later moved, outside a line:* the editor's `Pose::Direction`, `Pose::Plane { normal,
  offset }` and `AxisLine { foot, dir }`, with the mate values built on them (`mate/coset.rs`,
  `mate/value.rs`, about 30 fields); the revolve's axis (`revolve/axis.rs` stores `motion.turn(dir)`);
  `swept.rs`'s axis and direction; and `topo`'s `Seat::turn`.
- *Values read once:* the rest, mostly axes read off a frame for one reading (`props/curved.rs`,
  `carrier_eq.rs`, `cover.rs`, `link.rs`, `separating.rs`).
- So "only a line's direction is stored alone" holds for a body and is false one layer up. Under the
  other state either `Direction` spreads to those forty-odd places, each read through a division
  (`Pose::Plane`'s `offset` is a distance along the unit normal), or `RigidMotion::turn` keeps the rule
  and its exception. My round-3 "the rule goes" was true only in the first form, the one whose
  `Interval` cost A measured.

**STEP.** No clause asks that a re-export match the file: DESIGN's "Persisted floats round-trip
bit-exactly" is about the kernel's own document. A frame already does not come back bit for bit.

**1. The agreed state, in the shape Ev describes**: a direction is an object whose one way out is a
read of the unit vector, and it is made unit when it is made. Likely.
- *Is my round-3 argument answered?* In part. "Every stored state is exactly valid" is still true only
  of the other state. But what I said it buys was three deletions and exact questions. The deletions
  need `Direction` wherever a direction is moved, and the exact questions have no asker.
- *The fact that would turn it is in A's half.* If no `Interval` or `Sym` row moves with the read
  dividing (a derived vector staying a vector until read) and the Boolean and the mesh take the same
  time, the other state costs nothing and its exactness is free. I would then take it, for everything
  and not for lines alone. On my half: a modelled body that refuses there. I did not find one.

**2. The principle.** Neither is a clause, and neither decides this.
- *"A type's claim is exactly true of what it stores"* was my reading of `[unrepresentable]`, and it
  reaches too far. The clause asks that a type remove a bad state before it is handled at run time.
  Under the agreed state nothing is handled at run time either: the field is private, every mint
  normalizes, nothing tests a length. Both states meet it.
- *"A value is put in its one form when made"* is nearest `[simple.conditioned]`'s "a stored form that
  loses digits is re-minted", which is about conditioning and does not say when.
- What bears on it is `[one-way]` with PR 9007: a frame is stored near what it means, corrected when
  made, and read as it is. A direction held the same way is one way for both: a reason, not a deduction.

**3. The section both would sign** (A's round-3 text with the line's parameter kept; 129 words):

> **A stored direction.** A direction is a unit vector, and reading it is the only way to its numbers. It
> is made unit when it is made, so no read divides, and nothing measures how far the stored numbers stand
> from unit length: a reader takes them as the unit vector along them, which `Interval` encloses. An
> operation whose rounding can shift their length makes its result unit again (today, over its length);
> one that rounds nothing stores what it computed, and an enclosure scalar keeps its box. A direction is
> made by normalizing a vector, or by a construction whose arguments make it unit; no door takes a
> caller's word. A line's point at `t` is its origin plus `t` times that vector, so a motion keeps `t`.

**Not done:** a body built to reach `stated_parallel` with unequal bits; sweep's suite under the probe.
