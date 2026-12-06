## For Ev

**I now hold the other designer's order: the tape first, carrying the derivative second, the re-run with its check last (likely on the order).** Both of the other designer's points hold in the tree, and both are about your sketch.

**How many derivatives a number can carry.** The kernel's scalar must be a small copyable number (`Real: Copy`). Today's dual is `{ value, deriv }`, one derivative.
- A carrying scalar would be `Jet<f64, K>`: a base plus K derivatives, with K fixed when the kernel is compiled.
- A document with n > K parameters needs ⌈n/K⌉ full gated builds, so the gates run again on the same bits.
- Every operation copies K numbers, whether or not the document has K parameters.
- A tape identity is one small number whatever n is: one gated build, then n pushes.

**What the finished body's type says.** Your sketch ends in `(d, certify(b))`: a certified body with derivatives beside it.
- **The tape gives exactly that.** The finished body is an ordinary certified body. The derivatives sit in a table keyed by identities that only that body's numbers hold. A reader of the finished body sees no derivative and cannot mistake one for certified.
- **Carrying gives a finished body whose every number holds a derivative.** "The base is certified, the derivative is not" then lives in the scalar's rules (decisions and certificates read only the base), not in the shape. You ruled that a dual is never finished. Under carrying, the finished type is a body of duals, so the ruling holds by convention rather than by type.
- **What carrying gives a reader who wants derivatives:** each derivative is read straight off the number. Box enclosures of a derivative (an `Interval` base) and second derivatives (a jet of jets) come by nesting.
- **What the tape costs such a reader:** a lookup by identity. Each further kind of derivative is its own tape. No production code uses either kind today.

**The rule I would sign**, on the largest tour document and the dual corpus, each document at its own number of parameters n:
1. **The tape**, if the largest single step's tape is at most 2 GB, and one taped build plus n pushes takes no longer than one plain `f64` record plus n dual runs.
2. **Otherwise, carrying K derivatives**, with K set from the measured distribution of n, if ⌈n/K⌉ gated builds at K pass that same time test.
3. **Otherwise, the re-run with its check.**

## For the orchestrator
1. **What moved me:** the fixed K (`Real: Copy`, `Dual { value, deriv }`, checked) and the finished-type point. I withdraw from round 11:
   - "all n parameters at once" for arbitrary n;
   - "I now recommend it over the tape";
   - "against the tape: the same arithmetic, no tape memory". That held only for n ≤ K.
   My round-11 points that stand: no recomputation and no check under carrying, nesting free, and the poison derivative for numbers from concrete-`f64` code (both states).
2. **What each probe answer changes:**
   - **(a) Certificates:** `Real::Carries` holds `C` at `f64`, `Interval` and `Probe`, and `Uncertified` at a dual. The question is whether certificate records are typed `Certificate<T>` with scalar-typed numbers inside.
     - If they are, carrying needs certificates at `T::Value`, or else derivatives ride inside certificates.
     - Under the tape, identities inside certificates are harmless, as `Probe`'s are.
     - If certificates cannot be held at the base for either, both fall back to 3.
   - **(b) Wall time of today's dual against `f64`:** this prices one carried derivative and sets how fast carrying's cost grows with K. No many-slot dual exists today; `Dual` is one derivative.
   - **(c) Numbers entering from outside the generic scalar:** each becomes a poison derivative under both states. If one is on the path of a measured quantity, that sensitivity forfeits (E9). It does not move the order.
   - **(d) Distribution of n:** if the largest n in the tour and corpus is at most a small K (say 4), ⌈n/K⌉ = 1 and carrying's n-cost vanishes. Only the finished-type point would then separate the two. I would still lean to the tape on that point (likely), but Ev may weigh free nesting above it.
3. **Unchecked:** whether the gate's interior arithmetic is generic and would run at the carrying scalar. If it would, it should run on the value projection. The other designer flagged this too.
