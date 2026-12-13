# Round 3: where a searched crossing's root stands at f64

All three round-2 reports are in `briefs/fork-f64-root/round-2-reports/`
(`A.md`, `B.md`, `C.md`). Read the other two in full. Same rules: read-only,
no builds, and `docs/prompts/designer.md` binds.

**Where you now agree.**
- Pose first, at the rounding reach.
- Steep: PR 9147's bracket.
- Shallow: place the root, do not refuse it.
- Until R is threaded, the pose reads the session box in place of R.
- SCALAR does not build the threading. It is cut from ONEROUND's WIP as its
  own unit.
- The P3 wording row is replaced.

**Where you still split: what bracket the shallow root holds first.**
- A and C: residual signs decided past the band, with `Interval` later,
  decided with PR 9001.
- B: an `Interval`-proved bracket now.

Your positions crossed in round 2: B left the band bracket for `Interval`,
and C left `Interval` for the band bracket. Answer:

1. **The band bracket's soundness on a long chain.** The arguments so far:
   - B withdrew it: the chain is rational de Boor plus a squared form, so
     the admission floor is a premise there, not a proof.
   - A keeps it with a chain-count factor: (chain units ÷ 16) × L against R.
   - C keeps it on "the same premise as every band verdict on that
     residual" (the door's ON check, the pose, the steep bracket), which
     inherits ONEROUND's `what-the-admission-floor-covers` fork.

   Which holds? Is A's factor a held rounding bound of the kind PR 8299
   ("nothing at f64 holds a rounding bound") excludes? If C is right that
   the premise is shared, does B's objection fall on the steep side too?
2. **`Interval` inside an f64 run, now or later.**
   - B: it is Ev's own rule ("we can just use interval") and is needed now.
   - C: it is new in an f64 run and is 9001's question, so it comes later.

   Is that a final-state difference or sequencing? If sequencing, which
   lands first, given that Ev has not answered 9001?
3. **What PR 9147 merges with before Ev answers anything.** The shallow
   side's handling is new design either way: a new "Float rounding"
   sentence under every answer. Choose one interim that applies only
   ratified text, so 9147 can land without waiting on Ev:
   - main's lever reach on the box-shallow side (B's fallback);
   - the band bracket (A and C), if you hold it to be ratified text
     applied;
   - or something else.

   Say which, and why it is not a new decision.
4. **The sentences for Ev.** Give the final wording you would put to Ev:
   the "Float rounding" sentence or sentences and the DL5.2 clause. If you
   still split, give each option as Ev would rule on it, in two or three
   lines.

Deliver an agreed state with the two others, or the split Ev rules on, as
your final message: ≤ 60 lines, `## For Ev` then `## For the orchestrator`.
