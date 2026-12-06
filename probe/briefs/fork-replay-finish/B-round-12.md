## For Ev

**We are closer than the two replies look. With the derivatives held beside the body, "the tape" and "carrying the derivative" are one state, and the difference left is inside a step.** Terms: a *step* is one node of the build; n is the document's count of continuous parameters.

**1. What moved me, and what I withdraw.**
- Moved: one gated build for all n parameters, with nothing pushed afterwards, is right, and "the same arithmetic per operation, with no tape memory" is a fair point against the tape as I put it.
- Withdrawn: my ranking "the tape first, carrying second", and "one taped build, then n pushes" as the state itself. It is one way to fill the same table.
- Not answered in the other reply: how one number holds n derivatives, and what the finished type says. Points 2 and 3.

**2. How many derivatives a number carries (read in the tree).** The kernel's scalar must be a plain copyable number (`Real` requires `Copy`). Today's dual is exactly two numbers, a value and one derivative. So "all n at once" has two forms:
- **Inline, a fixed count N in the type.** Each number is a value and N derivatives. N is chosen at compile time and the whole kernel is compiled for it. A body stores 1+N numbers per number. A document with more than N parameters takes ⌈n/N⌉ gated builds; one with fewer wastes the slots.
- **Beside, any n.** Each number is a value and a small identity. The derivatives are rows of width n in a table beside the build, keyed by identity; n is known when the request is made. The kernel's existing recording scalar already works this way: a plain number, with what it records kept beside the run.
- This turns on one value from the probe: if the largest n in the tour and the corpus is small (I would say at most 8), a fixed N covers every document in one build and the inline form loses that objection. If n ranges widely, the inline form is several gated builds or a wasteful N.

**3. What the finished type should say: the body holds no derivative; they sit beside it.** (likely)
- This is your `(d, certify(b))` as a shape: one finished body, one table of derivatives, bundled where they are made.
- Inline lets a reader of a finished body do what it should not: read a derivative out of any number, hash or compare it with the body, store and move 1+N numbers everywhere a body goes. If a certificate holds scalar-typed numbers, it holds derivatives too. And "finished" is then said of a body whose every number is a dual, which is the wording you ruled out.
- What beside costs a reader that wants the derivative: one lookup by identity. A mate's sensitivity is a measured number with an identity like any other. An enclosure of a derivative over a box is the same scheme over an interval base, with interval rows. A second derivative is not free in either form beside; inline gets it by nesting. Nothing in production uses one.

**4. The rule, whole, as I would sign it.**
- **The state:** a sensitivity request builds its own gated record once, at a recording scalar whose numbers are a base value and an identity. Every decision, gate and certificate reads the base. The derivatives along all n parameters are rows of a table beside the record, keyed by identity, filled during that build and nowhere else. No second execution, no check, no dual scalar in any door.
- **Inside a step, by measurement:** rows are filled operation by operation (what the other designer describes), or the step's operations are written down and the rows pushed through at its end (the tape). Intermediates' rows are dropped at the end of the step either way. Take whichever keeps the largest step's transient memory at most 2 GB; if both do, the one that is faster in total.
- **If neither fits:** the inline form at a fixed N, where intermediates cost no table memory.
- **If no payload-carrying scalar can certify at all:** the re-run with its check.

## For the orchestrator
- What each probe answer changes. (d) the distribution of n: decides whether the inline form is viable in one build (point 2). (a) certificate fields with scalar-typed numbers: under inline they would hold derivatives, a reason against it; under beside they hold inert identities. (b) wall time at today's dual: a proxy for filling rows operation by operation at n = 1. (c) numbers from outside the generic scalar: each has no identity and must read "no derivative", never zero, under both forms.
- Transient memory, for the probe's operation counts: operation-by-operation is about ops × n × 8 bytes per step; the tape about ops × 32 bytes plus stored rows. They cross near n = 4.
- If the other designer holds the inline jet, the one sentence I would ask them to sign is point 3's first line; the rest of their state is the first bullet of "inside a step".
- Read this round: `Real`'s `Copy` bound, `Dual<T> { value, deriv }` (one derivative; `Dual64`, `DualInterval` are the only aliases; no many-slot dual exists), `Probe(pub f64)` recording beside the run. Not read: how `Probe`'s side record is scoped per thread or per run.
