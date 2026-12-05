## For Ev

**Short answer.** Interval *arithmetic* is useful, and nothing replaces it. An interval *as the value of a quantity over a parameter box* is not useful, because over a box a quantity is a function of the parameters and an interval keeps only that function's range. So the dividing line is not interval against sym. It is a *number known up to rounding* (an interval does that well) against a *function on the box* (the expression `Sym` carries is that function, and interval arithmetic is how its range gets enclosed).

**Terms.**
- *Box* B: a product of parameter intervals. *Member*: one point p ∈ B.
- *Expression*: the graph of operations `Sym` records from the parameter symbols, so v(p) is known as a function, except where a value was found by iteration (an *opaque atom*).
- *`Sym<Interval>`*: the box scalar on main. It holds an op-by-op interval (its *value channel*) beside the expression. "Sym" in your sentence is that pair: it contains `Interval` and does not compete with it.
- *Read*: a place where a value is consulted, either a sign decision or a validity check.

**What `Interval` was for, and whether it serves that.**
- *Your words (#110):* `Real` existed for this feature, and an interval was "a quasi-stand-in for a uniform distribution", i.e. the carrier of a parameter's uncertainty through the build. E1 then re-cast it, in agent text you approved, as "the sound integration kernel": each leaf of the box is evaluated at `Interval`.
- *Over a box, alone: not served (measured).*
  - Before the symbolic tier, a macroscopic box refused all of its mass (M10-3).
  - Plain `Interval` builds none of the moving-cap bodies at any width (M14).
  - Every repair since has had to recover, at the site, a correlation the interval dropped. Your PR 7835 remark names exactly this.
  - Within `Sym<Interval>`, the expression is what certifies. The interval is the cheap first try.
- *At a point (rounding): served, and sym adds little.* An enclosure of one real is the right object there: the finish's certificates, the roots the kernel admits, a measure's enclosure. The nominal escalations (22% of 11,028 builds) come from badly posed divisors, ties and gates, not from `Interval`.
- *As the arithmetic in which an expression's range is enclosed: indispensable.* The normal form, a first-order reading, and an opaque atom's own bracket are all evaluated in interval arithmetic.
- *`Dual<Interval>` over a box* (sign-definite clearance derivatives): the same dependency loss applies. Unmeasured.

**Decisions I would ask of you.**
1. **Over a box, a value is its expression; every read encloses the expression's range over B by any certified method; plain `Interval` is no longer a box scalar.**
   - The driver's tier-off mode (a box leaf at plain `Interval`) goes. It exists only to reproduce the pre-E12 driver, and `[simple.checks]` forbids keeping a mode for a check's sake.
   - Site re-spellings made for the box's sake go with it.
   - This is item 1 as asked, with its reason made explicit.
   - *Rejected:* keeping plain `Interval` as a box lane. It needs the per-site repairs forever, and it is measured useless at study widths.
2. **State `Interval`'s role as two things:**
   - the certificate for one real number at a point;
   - the arithmetic that encloses a function's range.
   E1's "each leaf evaluates through the existing Interval `Real`" and E6's "replay at `T = Interval`" become "each leaf evaluates the expression, enclosing reads in interval arithmetic". *Rejected:* removing `Interval` from the box path entirely. Its arithmetic is the only enclosure method there is.
3. **Not yours to decide (engineering, on measured time):** whether the op-by-op value channel stays as an eager cheap first read, or every read is enclosed lazily from the expression.
   - With 2(a) settled, the value channel's one unique property is no longer a promise anything relies on. That property is that it contains each member's own `f64` result.
   - Evaluating the expression op by op *is* that channel, so the two final states return the same enclosures. They differ only in when the work is done.

**Where my earlier answer stands.**
- *Survives:* reading the expression at every read, for validity as well as sign; a door that names no method; no second, affine copy of each value.
- *Lost:* one argument against an affine value channel, that it breaks containment of each member's `f64` result. Your 2(a) removed that. What remains against it is that it would be a lossy copy of the expression kept in step by hand.
- *Unchanged:* values found by iteration are opaque to every option here (E12's frontier). A free choice computed from moving values is a separate rule (`[scalars]`), and `chosen_point`, already merged, still needs your ruling.

Confidence: the line between a point and a function: sure. Decision 1: likely. Decision 2 as worded: likely. `Dual<Interval>` over a box: unsure, unmeasured.

## For the orchestrator

- **Provenance.**
  - "quasi-stand-in for a uniform distribution" is Ev's own comment on #110 (2026-07-26).
  - "sound integration kernel for ANY input measure" is agent text from that thread, which Ev answered "ok, that's reassuring". Approved in passing; not asked for.
  - I did not re-run `-S` on `[simple.conditioned]`'s "the Interval lane exists for what must account for it".
- **The measurement is right; three additions.**
  1. A column for reads decided by the expression's enclosure beyond the exact zero (form and first-order), so the door's share is visible.
  2. Split "undecided" into a true crossing (both signs at members) and dependency loss (one sign at every member).
  3. The same reads at plain `Interval`, where it still builds.
  - **Which outcome moves which way.** A large value-alone share at study widths supports keeping the eager channel; a small one points to lazy enclosure. Neither moves decision 1. Dependency-undecided near zero at plain `Interval` would undercut decision 1; I expect the opposite.
- **Unchecked.**
  - Whether any non-test consumer drives plain `Interval` over a box of nonzero width outside `drive.rs`'s tier-off. If one exists, it needs an owner before decision 1.
  - `Dual<Interval>`'s use in `editor-core/src/clearance.rs` over a box, which deserves one row.
