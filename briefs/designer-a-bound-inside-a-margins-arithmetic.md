# Designer brief: a certified bound that has to take part in arithmetic at the scalar

Read `docs/prompts/designer.md` in full first; it binds you. This brief states a problem and not its answers. Work read-only: do not push or comment anywhere, and do not read any branch under `analysis/`. Main is `origin/main` (fetch first). Another designer, and other lanes, are at work: each has its own container. A measurement that would decide something goes in your report by name, unless it is a quick one that you can run.

## What happened

The kernel's generic code runs at a scalar `T`: `f64`, `Interval`, `Sym` (an expression that remembers its inputs) or a dual (a value with a tangent). A rule says when an `f64` may become a `T` (`crates/geom-core/README.md`, "Numbers in and out of a scalar", DL5.2). Its first row is about **a bound**: a floor, a lever arm, a hull bound, some number that was proved at `f64` or `Interval` to be at least, or at most, a quantity. "Decides at `f64`, or carries it as an allowance of the margin. It never becomes a `T`."

Ev has said why, on PR 9223, of the zero tangent that a dual reads off such a number: "either that parameter is some quantized thing where the derivative really is 0, in which case presumably it'd be fine to map it, or it should not have fake zeros in the first place".

An allowance is `Margin::less` (`crates/geom-core/src/predicate.rs`): a margin read at `T`, less one bound. That served about a hundred sites. **Some 17 are left where it does not**, because the bound does more than come off a margin once. There it is a term of a sum with several, or a divisor, or a factor, beside numbers that are honestly `T`, or it is one end of a pair that is itself stored in a `T`. Each still enters by `T::from_computed`, marked `owed`, and one by `from_f64`:

    git grep -nE "owed\((lever-arms|projected-hull|volume-bracket)" -- crates

They stand on three tracker rows, which were filed apart and each say that they cannot go on without an answer of this kind. Read all three whole:

- `work/scalar/lever-arms-read-as-f64-bounds-still-enter-lever-t.md`
- `work/scalar/projected-hull-bounds-are-operands-of-t-arithmetic.md`, group 3
- `work/scalar/volume-bracket-ends-are-t-fields-built-from-f64-bounds.md`

They name ways out, by the lanes that stopped there. Take those as evidence of what was seen, and not as the list to choose from. It is also open whether the three are one question.

## The question

What is a certified bound, once it has to take part in arithmetic with numbers held at the scalar? What should be true of the code that holds one, combines it, stores it and decides on it, at each of the four scalars? And what does that make of the rule's first row, of `Margin`'s doors, of `Lever<T>`, and of the fields that hold such numbers today (`PcurveCertificate::envelope`, `VolumeEnclosure`)?

A site may turn out to want something else, and the question may dissolve there. Say so, site by site.

## Evidence

- **The doors:** `crates/geom-core/src/predicate.rs`, `Margin` (`of`, `over_lever`, `sign_of`, `less`, `bound`, `levered_at`), `Allowance`, `HeldBound`, `Lever`; `Real::from_bound`, `from_place`, `from_computed` in `real.rs`, with what each means at each scalar.
- **The three hardest shapes,** as the rows give them:
  - check 4's envelope (`pcurve_cache/projected.rs`, `projected_envelope`, `EnvelopeTerms::total`): the bound is a term, a divisor (`r/(r − incidence − d)`) and a factor, and the total is stored in the certificate, read by its bracket in one place and folded at `T` in another;
  - `RigidMotion::least_turn` and `least_turn_minted`, `Lever<T>`'s callers: the same door is handed an arm that is a true `T` (a sphere's radius) and one that is a bound (a bundle's arm);
  - `MassProperties::enclosure` (`topo/src/props.rs`): `volume ± pad`, where `volume` is measured at `T` and a dual's tangent of it is real.
- **What went before:** `work/scalar/a-bound-to-decide-against-never-becomes-a-t.md` (closed; it wrote the row and built `less`), PR 10086 (a certificate's limb bounds are `f64`), and PR 10110 with PR 10159 (what a volume held against a bound answers). `git log -S` on a name shows who chose what stands, and why.
- **What each scalar does with it today:** at `f64` nothing is wrong. At `Interval` an exact embed. At `Sym` an unknown, so nothing is proved by identity and nothing is proved falsely. At a dual a zero tangent. No body is known to come out wrong from any of the 17. Say whether that is so, and whether any of the zeros reaches a tangent that somebody reads.

## What the orchestrator needs back

The report that `docs/prompts/designer.md` section 5 asks for, sent to me with `send_message` (`session_id: "@parent"`), and also:

- a table of the sites, in groups where they are alike: what each becomes in your final state;
- the three shapes above written out as code, signatures and the lines that decide;
- which ratified text changes, in the words that you would put there, with who wrote the sentence that it replaces;
- what Ev has to decide, as against what already follows from what Ev has said. If nothing is left for Ev, say so.

First line: `DESIGN: a bound inside a margin's arithmetic`. Name no model in the report. Then stop: I may come back with another round.
