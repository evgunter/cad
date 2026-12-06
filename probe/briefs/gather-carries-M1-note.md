gather-carries M1: built on 62e53d57d8 as local commit 27e6095b32. NOT pushed; holding for the full findings.

Shape: no change to Replay or to what Assembled::keep owns, so no five-line note first.
- One door moves every kept verdict with its body: topo finish::moved_kept(sign, facts, source, iso). It moves check 7's runs (KeptSign::moved) and Tier3Facts::moved, with the reflection's side swap to mates on source.
- Its three callers: AtRestBody::moved_by (its inline move replaced), Assembled::keep (an arrival grafted at its motion), and Replay::moved_by. The replay's mover now destructures its fields exhaustively and moves ReplayedAssembly through ReplayedAssembly::moved -> KeptArrival::moved -> moved_kept, so a new field cannot be passed through unmoved.
- Reflections are handled, not refused. A mate missing on source is a typed MoveError::Map(TransformError::Corrupt).

Movers sweep (§5). Pattern: every construction of a value that holds kept verdicts (AtRestBody literals, Replay literals, ReplayedAssembly/KeptArrival, Assembled.kept) whose body differs from the one the verdicts were read on, plus every &mut of such a body:
- AtRestBody::moved_by: was correct; now routed through moved_kept.
- Replay::moved_by: the M1 defect; FIXED.
- Assembled::keep (graft at motion): was correct, proper motions only; now through moved_kept.
- Replay::assembled, Replay::of_assembled, the AtRestBody holding / at_the_bar_of / try_recite / named_tier_3_for_tests constructions: same body, no move.
- Assembled.body's two &mut sites: graft (keep follows it) and complete_in_place (pcurve rows only, no keys or geometry moved).
- LeafBody::moved_by for AtRestBody re-finishes its image from values (no kept verdict moves). FinishedBody/LeafBody::moved, mirrored and Held::moved_by, so wire_mirror and the twist, all reach the two moved_by above.
- map_scalar: no conversion of an AtRestBody, Replay or Assembled across scalars exists, so nothing kept crosses one.
- What the pattern cannot see: a body edited through Deref (none: no DerefMut on either type).

Rows:
- crates/sweep/tests/a_moved_gather_moves_what_its_arrivals_kept.rs, adopted from the reviewer's probe: at_f64_... and at_interval_a_moved_and_a_mirrored_gathers_ties_are_the_moved_arrivals. The Interval row covers a turn AND a mirrored ⊔ replay taken at a box scalar, and is red on fd79522365.
- Mutants: "a mover leaves the kept verdicts unmoved" (Replay::moved_by clones assembled) reds the Interval row. "The reflection's side swap skipped" reds the f64 row.
- AtRestBody's doc now says only what the types hold: carried to its own body, to its image through moved_kept, and into a ⊔ graft re-keyed.

Checks: clippy over topo, sweep and editor-core (--all-targets --all-features -D warnings) clean; doc-gate --workspace-pass ok; run-gates ok; work.py lint ok; the rows plus this unit's files plus a_moved_body_keeps_its_verdict plus product_finishes_once plus msolve14: 38/38.

Not taken: the reviewer branch's last probe, review_a_moved_gather_logs_one_vector_at_every_lane. Its own commit says it parts on fd79522365 AND under the derive mutant, so it is not the carry. At f64 a moved ⊔ leaf is finished again from values (LeafBody::moved_by for AtRestBody), while the box lane's taker runs finish_assembled. I'll take it with the full findings if it is in them. Nothing running.
