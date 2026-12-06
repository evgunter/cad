# Round 21: the probe's two facts are in, and Ev has spoken on time

Both of you hold one state after round 20: one build at a scalar that
carries a fixed count K of derivatives inside each number; each finish
copies the body's base values out as a base-scalar body and gates that
as any other; the derivative-carrying body is kept beside the certified
base and is never itself finished; DL1 unchanged. You left it waiting
on two facts. Both are in. Read them in full, on `boxfinish/briefs`
(`git fetch origin boxfinish/briefs`):

- **The map** (`probe/briefs/M27-map-note.md`, with
  `M27-report.md`): of 62 types that hold a stored number, today's
  value views reach 37; a derive over the record types covers the
  other 25 except one field, an edge's own certificate
  (`EdgeCurve.certificate`), which the copied-out edge would have to
  re-earn at the base.
- **The time bound** (`probe/briefs/M27-bound-report.md`; no
  prototype was built): a one-slot run's tangent share is 8 to 29 % of
  the run; bounding a four-slot run by base + 4 tangents, your time
  test's left side over its right is at most 0.81 to 0.91 summed over
  the dual corpus's 29 runs with n ≥ 1, about 0.5 on the tour's plate
  (n = 3), and over 1 on three of the 22 runs longer than a
  millisecond. The report says in which directions the bound can be
  wrong; the copy-out itself is not measured.
- **A case your time test did not price.** The test's right side is
  "one plain `f64` record plus n dual runs". `stackup::sensitivities`
  takes `of_record: Option<&Evaluation<f64>>`: when the caller already
  holds the plain build, today's request builds nothing at `f64` and
  costs an unseeded dual pass plus n seeded passes. In the state you
  hold, a request builds once with derivatives and gates the copied-out
  base whether or not a plain build exists. The probe is pricing this
  case now; from its corpus sums the gate alone (1.33 s) costs more
  than a dual run (1.18 s), so expect the state to be SLOWER than today
  there for n = 1. Answer for both outcomes; do not wait.
- **Ev, on PR 8350, in Ev's words** (2026-12-06):
  - 04:52Z: "this plan is promising! i assume this would preserve the
    ability to create bodies without derivatives if desired? (if the
    cost of derivatives is low then it's not obligatory, but it could
    be nice)"
  - I answered yes (a body without derivatives is the ordinary `f64`
    build), and told Ev of the unpriced case above: that for one or
    two parameters a request could cost more than today.
  - 05:39Z: "that seems pretty reasonable even if it does come out on
    the slower side"

Answer, `## For Ev` first and `## For the orchestrator` after, as
before (`docs/prompts/designer.md`, all of it, still binds):

1. **Do you still hold the state**, with the map as it is (one field
   re-earned, the rest generated) and the bound as it is? If anything
   in the three reports moves you, say what.
2. **Time, in the rule's words.** Your signed clause ends "…and if
   ⌈n/K⌉ such builds take no longer, summed over the documents with
   n ≥ 1, than one plain `f64` record plus n dual runs each", and both
   of you named today's arrangement as what stands if it fails. Read
   Ev's two comments. Say what the rule should now say about time, if
   anything, and what stands if a later measurement comes out slower.
3. **A request made when the plain build is already in hand.** Is
   what the state does there the final state you want? Say what is
   true of the code in that case under your answer (what is built,
   what is gated, what the caller holds afterwards and what relates it
   to the build the caller already had), as a final state and not by
   what it costs to change. If you see more than one coherent final
   state, lay each out.
4. **The text.** Write every clause that changes, in the exact words
   you would put on main, each with its file and clause: the rule;
   DL1, DL2, DL3 (geom-core's README); DESIGN `[scalars]` and
   `[topology.tiers]` if either moves. Start from
   `fork-replay-finish/state-1-text.md` (round 15's one text, with
   which sentences survive under each fallback). **Check each factual
   sentence you write against the tree and say where you looked**
   (file and item, by name): a sentence about what a type bounds, what
   a door runs or what a gate certifies is a claim about code. The
   next round hands each of you the other's text to sign or amend, so
   write it to be signed.
5. **What Ev is asked now**, in two or three lines Ev can answer from
   a phone: plain words, every term defined, each state said
   concretely (what is built, what is checked, what the caller gets).
