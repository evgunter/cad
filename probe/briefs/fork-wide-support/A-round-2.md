## For Ev

**Recommendation (likely): `Interval` is two things, and your doubt is right about one of them.** As certified arithmetic it is indispensable and works. As the representation of a value over a box it was never enough, and the kernel already stopped relying on it there.
- **Decision 1: yes to item 1**, read as "the expression is what a value over a box *is*; `Interval` is the arithmetic its ranges are computed in".
- **Decision 2:** E1's sentence "each leaf evaluates through the existing Interval `Real`" is changed to "through `Sym<Interval>`", with the reason stated.

The alternatives rejected are below.

**Terms.** A *box* is a product of parameter intervals B. A *member* is one point p ∈ B. Every quantity the build computes is a function v(p) on B.
- **Plain `Interval` as a box scalar:** each v is replaced by its range v(B), and every operation is enclosed over the product of its operands' ranges. That is the image of a product of marginals, not of B. It is your "support bigger than what is reachable".
- **`Sym<Interval>`:** each v is carried as a pair. One half is that range. The other is v's *expression*: the graph of operations from the parameter symbols, which is v as a function on B, exactly.
- **A *read*:** a sign, a validity check or a branch choice taken on v.

**What it was for** (sure; provenance checked).
- Your own words (#110): `Real` existed for tolerance analysis, with `Interval` "a quasi-stand-in for a uniform distribution". That intuition is the one dependency breaks: the range is a marginal's support, and marginals forget that two values share a parameter.
- The reply that became E1 was agent-written, and you accepted it in passing ("ok, that's reassuring"). It recast `Interval` as "the sound integration kernel for any input measure", with dependency "sound but loose".
- Your E12 opening: "make this parameter-aware so it's usable; that's the whole point". That is the admission that loose was not usable.

**Is it serving that?** As the box scalar, no (sure, measured).
- M10: a macroscopic box refused all of its mass.
- Plain `Interval` builds none of the inside/outside reader's bodies at any width.
- M22: ~35,000 of the tour's first drive's undecided asks were "invalid" divisors. Every one of them is valid and decided when read from the expression to first order.
- The driver already treats plain `Interval` replay as "the comparison lane, not the shipped one" (`drive.rs`). The shipped box scalar is `Sym<Interval>`.

**Every role `Interval` plays on main, and whether it is served:**
- **The arithmetic of every certified enclosure: served, no substitute** (sure). A first-order or normal-form enclosure of an expression is computed in outward-rounded intervals: coefficients, remainders, transcendental pads. "Sym" cannot certify anything without it; `Sym<f64>` decides nothing over a box.
- **The rounding certificate at a point: served** (likely). A zero-width box proves an `f64` decision is not a rounding accident: the nominal replay, `register_equal`'s exact witness, the point refuter.
- **The value half of `Sym<Interval>`: served as a cheap first reading** (likely; the measurement beside me says how cheap). It decides most reads at small widths, and it is the enclosure handed to values with no expression (opaque, frozen).
- **Values found by iteration: served as their certificate's arithmetic** (Krawczyk). They are still E12's frontier over a box.
- **The plain `Interval` box replay: not served, and its only consumer is the comparison lane.** I recommend keeping it as a test instrument and dropping it as a lane anyone certifies at.
- **Reported measures (E5 worst-case stackups): probably not served** (unsure; unmeasured). A measure's enclosure over a leaf is computed op by op, so a reported worst case is loose by the same dependency. A reported measure is a read and should go through the same door.
- **`Dual<Interval>`:** never certifies (DL1). Not checked whether anything drives it over a wide box.

**What "sym" is, and whether "interval or sym" is the right cut** (sure: not the right cut). `Sym` is not a rival scalar. It is the expression carried *beside* a value of another scalar, and `Sym<T>` evaluates everything in `T`. The real cut is between two inclusion functions of one exact object, the expression:
- the naive one (range propagation, the value half);
- better ones (first-order, normal form).

All of them are computed in `Interval`. So the honest answer to your question: `Interval` is well served as arithmetic and poorly served as a representation. Over a box, the representation is the expression, which is what `Sym` adds.

**Coherent final states:**
- **(i) Recommended.**
  - The box scalar is `Sym<Interval>`, and nothing certifies at plain `Interval` over a box of width.
  - Reads take the value's range met with certified enclosures of the expression (item 1, door not method; first-order first, as measured).
  - E1 and `[scalars]` say what `Interval` is for: the certified arithmetic, and the enclosure at a point.
  - Measures report through the same door.
  - My round-1 answer survives and is sharpened by this. It protected one exact copy of the dependence, held by the expression, and member containment given up only where the door answers. Nothing in your question removes either.
- **(ii) Rejected: drop the value half and evaluate every read from the expression.**
  - It is cleaner in one respect: the dependence and the range are not held twice.
  - It is worse in cost: the naive range decides most reads cheaply.
  - It also leaves nothing to hand to values with no expression.
  - It is reversible later if the measurement shows the value half decides little.
- **(iii) Rejected again: carry dependence in the value (an affine scalar).** A second, lossy copy of the expression; withdrawn in round 1.
- **(iv) Status quo: plain `Interval` as a co-equal box lane.** This keeps a lane whose answers M10, M14 and M22 show are mostly "undecided".

**Confidence.** The two-roles split: sure. (i): likely. Measures loose today: unsure.

## For the orchestrator

- **Provenance:** #110 is Ev's comment, with the agent reply that became E1 ("each leaf evaluates through the existing Interval Real"; "sound but loose"), accepted with "ok, that's reassuring". E12's opening is Ev's. I did not run `-S` on `[determinism]`/`[tolerance.epsilon]` and found no role there beyond the point enclosure.
- **The measurement is right, with three things missing.**
  - Report first-order decisions beside the form's exact zeros, or the table understates the expression.
  - Add the share of *time* in the value half against the door.
  - Add one row on a reported measure: its leaf enclosure against the member spread, on the plate's volume.
  - Which outcome moves me which way:
    - The value half alone deciding ≥ ~70% of reads at study widths keeps it as the first rung, (i).
    - The value half deciding little at study widths moves me toward (ii).
    - Measure enclosures many times their member spread make "measures through the door" a unit, not a remark.
- **Not checked:** consumers of plain-`Interval` box builds outside `editor-core` (`sweep`/`topo` tests may drive it). They would become test-only under (i).
