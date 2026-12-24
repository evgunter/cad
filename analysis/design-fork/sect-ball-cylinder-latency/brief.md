# The problem

A boolean of a ball with a cylinder takes 2.2 to 2.9 s in a release build at
the default ε. It is everyday geometry, and Ev called multi-second booleans on
it "unusable". The row names a target of about 0.5 s an operation as an
example, and nobody has argued for that figure or against it.

Each step that computed a thing twice has been taken out over the last weeks
(PRs 7173, 7193, 9957, 9707, 10138, 10303, 10297, 10528, and LATHE's
side-reading fix). What is left in ball ∪ rod is 27.1 × 10⁹ instructions, all
on one thread, and by our reading it is mostly the first computation of each
thing. The two rows still open elsewhere on this operation cannot bring it to
the target together.

**What needs deciding: what a boolean on curved faces should have to compute
before it answers, so that an ordinary one is fast enough to work with, and
what "fast enough" should mean.** The kernel's promise that an answer it calls
proved is proved is the context (`docs/DESIGN.md`), and as with any ratified
text you may question it.

# Where to look

- `work/sect/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md`:
  every measurement so far. The 2026-12-24 section is the current one; the
  older ones are history, and some of their stages are gone.
- The profile of ball ∪ rod, in your directory: `inclusive.txt` (every
  function by inclusive instructions) and `tree.txt` (callees of each).
  `bc_timer` is the timed program, with its source at
  `crates/sweep/src/bin/bc_timer.rs` (`bc_timer urod|drod|ustub|dstub`).
- The operation: `crates/topo/src/boolean/ops.rs` (`boolean_pipeline`,
  `gate`), `boolean_reduce_declared_strategy`, `join::bool_connect`.
- The largest stages: `geom_brep::pair_section::march_over_the_ball` and
  `ssi::one_arc`; `topo::validate::tier3_local_checks_marked` and
  `props::quad_lane::material_sign`; `geom_brep::contact::contact_over`.
- The rules on certificates: `docs/DESIGN.md`, `crates/geom-brep/README.md`,
  `crates/topo/README.md`.
- Other operations go through the same code. An answer that serves only this
  pair of shapes should say so.

The brief's claims are hypotheses too: check those that you build on.
