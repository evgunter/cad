## For Ev
One sentence changes. If the measurement comes in under threshold, the answer is the tape, outright. It does not come back to you as a choice. It reopens only if the probe finds a production use of box enclosures of derivatives or of second derivatives. The kept object is also a cleaner type under the tape (point 4 below).

## For the orchestrator
1. **Under threshold: I take "the tape, outright".** My "Ev still chooses" kept a dual in every door so that box enclosures and second derivatives would come free by nesting. No production code uses either, and `docs/prompts/designer.md` says not to build for an imagined case. The other reading was mine, and it was wrong on that ground.
2. **Memory: I drop the ratio.** A Boolean does a lot of arithmetic for a small result, so tape size against output body says nothing about fit. The bound is the absolute one alone: the largest single step's tape is at most 2 GB.
3. **Time, one sentence:** one taped build plus n pushes takes no longer than one plain `f64` record plus n dual runs. The 2× on the recorded build alone goes. Recording runs only on request, so the comparison of totals is the whole question.
4. **The bundle as a type.** Q0 changes this. `Body<T: Real>` cannot hold a tangent-only number, and nothing maps an edge record or a pcurve row.
   - **Re-run (Y).** The kept object can only be one of two things:
     - `{ base: Arc<AtRestBody<f64>>, dual: Body<Dual64> }`. Every value is stored twice, the base and the dual's value channel, and they are matched by the lower's check.
     - A parallel table beside `Body<f64>`. That needs new scalar visitors over every geom-brep record (description, authority, turn, locus, pcurve caches), kept in step with those types by hand.
     So Y's bundle is either two copies matched by a check, or a table matched by hand-written visitors.
   - **Tape.** The record is built at the recording scalar. A recorded number is its `f64` value plus the identity the tape gave it, stored in the body's own scalar: `Body<Rec>`, in the way `Probe` is a certifying scalar today. The bundle is `{ base: Arc<AtRestBody<Rec>>, d: Table<TapeId, [f64; n]> }`. The table is keyed by identities that only the base's own numbers hold, and it is filled in one place, the push.
     - Matched by construction: no number is stored twice, no visitor is needed, and nothing is compared. The step's internal tape is dropped; only the stored numbers' rows of the table are kept.
     - The same hole the other designer named: a number made by concrete-`f64` code (the offset fit) has no identity, and refuses typed "no tangent", as "cannot lift" does today.
   - **So the tape's bundle is plainly the better type** (likely). The numbers can only rule the tape out on memory or time; they can no longer make Y the preferred state.
   - **Unchecked:** whether `Rec` can carry `f64`'s certificates through `Real::Carries` as `Probe` does. Ask the probe lane alongside Q6.
