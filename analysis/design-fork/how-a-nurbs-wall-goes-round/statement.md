# The problem

A profile segment that has no surface kind of its own (a spline, or an ellipse
arc off the axis or tilted against it), revolved, sweeps an exact rational
`Nurbs` surface (`docs/DESIGN.md` `[surfaces]`). No door mints one yet.
`work/splinewall/the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits.md`
is the unit that will, for full and partial turns, with and without an end on
the axis.

**What has to be decided: what the body looks like round the turn.** That is
which faces and edges the revolve gives such a wall, and on what net each face
is stored, for a full turn and for a partial one of any angle.

## Why it is a question

- A circle has no polynomial parametrization, so the turn's net is rational,
  and which nets are smooth over how much of a turn is a fact of the
  construction.
- `docs/DESIGN.md` `[topology.conventions]` says where the kernel may add a
  cut to a face that its author did not write.
- Faces and edges are what an author selects, names and rounds, and names are
  meant to survive an edit, one that changes the segment's kind among them.
- What every other revolved wall does: `crates/sweep/src/revolve/full.rs` and
  `partial.rs` (module docs), and `crates/sweep/README.md`.

## Where to look

- What such bodies do in the kernel today, with the constructions that were
  tried: the "Result" section of
  `work/splinewall/measure-what-an-exact-nurbs-wall-of-revolution-does-today.md`,
  and the rows that it names. The probe is `crates/step-import/tests/ovoid_probe.rs`
  on the branch `splinewall/ovoid-probe`. The constructions there are what was
  measured, and not a list of the answers.
- What import does with the same surface written by another system:
  `crates/step-import`, and
  `work/exch/a-surface-of-revolution-is-refused-at-import.md`.
- Names: `docs/DESIGN.md` `[identity]`, and the name pages it links.
- The other sweeps that will mint exact nets of a turn or a curve: the loft,
  and the sweep along an arc.
