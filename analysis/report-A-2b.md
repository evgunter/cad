# Designer A, addendum to round 1: the scalar trace

I read your trace after sending my round 1 reply. **It changes no position there.** It turns one loose point into a requirement and adds one thing to measure. Everything below is read or inferred; I ran nothing new.

**1. `Dual<f64>`, with the `f64` record build before it, supports the door.** `ScalarLanes` at `Dual<f64>` forwards to `f64`'s body on the value part, so the sensitivity build takes the record build's answer by construction. My caveat that duals over `Probe` and `Sym` have no `ScalarLanes` impl costs nothing: neither is in your trace. [R]

**2. `Sym<Interval>` makes one logged verdict a requirement (likely).** I had left the decision log as something the row "owes a statement" on. It is more than that.
- `within_band` logs only its answer, with its stages detached, so that the log "is the same at every scalar that answers alike (the invariant a replay over a box is checked by, verdict for verdict)". On a refusal it puts the stage readings back. [R]
- The gap sweep logs through plain `decide` in every cell, and how many cells it reads depends on the scalar and the box. [R]
- So the new method should log one verdict (tangent or transverse), and splice the stages back on a refusal, exactly as `within_band` does.
- Today's sweep may therefore already break that replay check for a torus pair over a parameter box. [I] I did not test it; it is worth a row.

**3. The widening defect reaches a shipped path (likely).** If `Sym<Interval>` is reached in production, its numeric channel is `Interval`, and today's cell corners are values of `T`. They should widen at each halving there, as I measured at plain `Interval`. This is a reason for the change apart from the charges. [I]

**4. The one possible loss is also at `Sym<Interval>` (unsure).** Where a margin is undecided over a box, `Sym` can read it again through its expression and meet the two enclosures (E12's read door). [R] A sweep on the numeric channel alone gives that up, so a box decided today could refuse and be subdivided further. I expect little loss, because the sweep's margins are mostly long sums and roots over cells, but nobody has measured it.
- **Before merging:** run the parameter-box drive on a torus pair before and after, and compare the boxes decided and the subdivision depth.
- **If the loss is real:** the fix is inside the `Sym` arm, for example tightening the pose's inputs through that read door before the sweep. It does not reopen the door question or the README sentence.

**5. `Probe`:** it gets the same single logged verdict, so the demos lose this row's per-cell margin samples. Any K evidence read from those samples must come from somewhere else. [I]

**6. One calling function, `torus::swept`:** the lane method needs one call site. The raised bound still has to run up through its callers.
