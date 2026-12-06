## For Ev

**One state, one rule; I sign the other designer's round-12 rule as written (likely).**

- **The state.** A sensitivity request builds its own gated record once, at a recording scalar. Each of its numbers is a base value plus an identity. Every decision, gate and certificate reads only the base. The finished body holds no derivative. The derivatives along all n parameters sit beside it as rows of a table keyed by identity, filled during that build and nowhere else. There is no second execution, no check, and no dual scalar in any door.
- **Inside a step, by measurement.** The rows are filled either operation by operation, or by recording the step's operations and pushing the rows through them at its end. Either way, intermediates' rows are dropped when the step ends. Take whichever keeps the largest step's transient memory at most 2 GB; if both do, take the faster in total.
- **If neither fits:** the inline form, a fixed N derivatives carried inside each number.
- **If no scalar that carries extra data beside its base can certify at all:** the re-run with its check.

**DL1, replacing "A Dual never certifies — permanently":**

> A derivative never certifies — permanently: no certificate, verdict or decision reads a derivative, and none is counted as certified. A base carried beside derivatives certifies as its own scalar does; `CertifiedEnclosure` has no impl on any number whose derivative it would read.

## For the orchestrator
1. **Common ground:** your reading is right. The one thing I'd make explicit is that "no dual scalar in any door" makes today's `Dual` an implementation detail of the inline fallback only.
2. **Rule:** signed, `B-round-12.md` point 4, unamended. It supersedes my round-12 rule. My time test against today's dual runs drops; today's figure stays as a reference line.
3. **How a step's rows are filled:** engineering inside the unit that builds it. Both ways fill the same table under the same type and the same contract, and the measured rule in point 2 settles it. It is not for Ev.
4. **DL1:** the text above. It is Ev's to ratify, since the clause it replaces was written on PR 1146 and Ev's round-11 comment is what changes it.
