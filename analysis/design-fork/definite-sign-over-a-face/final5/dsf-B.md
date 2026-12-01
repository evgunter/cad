# Are the two kinds of definite sign represented differently?

## 1. On this tree

They are not represented differently (sure, by reading). Each kind reaches its consumers as a bare
sign, and nothing records which quantifier was proved:
- `k_stats::decide_across` returns a `Sign`. Its floor proves "every point past", but the result
  is the same `Sign` any one-point reading returns.
- The split's `face_alignment` returns `FaceAlignment::Oblique(MarginDiag)`, which `rules.rs`
  turns into `WallReading::Clear(MarginDiag)`.
- The pair door returns `PairVerdict::Apart(Decided)`, whatever rung minted it: an offset less the
  tilt's swing (every point), or a tilt rung alone (neither kind).
- `torus_pair_witnessed` returns `CarrierVerdict::Apart(Decided)` from a witness (some point), the
  same type as the ladder's `Apart`.
- A split vertex's class is a `PlaneSide`. At a single point the two claims are one, so this one
  is not ambiguous.

So a consumer cannot tell which claim it holds.

**Needs every point:** `intersect.rs`'s `pc_parallel_gap`, through `ruled_gap`. Negative ⇒
`PlaneCylinderSection::Empty` and Positive ⇒ `ParallelLines`; both are claims over the whole
reach.

**Needs only some point:** the glue door (`glue.rs`, `Apart` → the distinct-carrier arm), and the
merge's `faces_continue` (`Distinct` → keep the edge). Each needs only "not one carrier".

**Taken as the second where the first is needed:** one likely case. In rule (b), `wall_graze`
maps `WallReading::Clear(_)` to `side.opposite()`, a side taken from a reading whose own claim, by
the existing comment, is only "definitely not parallel". I have not traced whether every `Clear`
reaching it has been decided transverse at the vertex. No other case found.

## 2. The final state

The two kinds should be two names and two types (likely). They are different claims:
- the every-point kind passes down to parts and carries a side;
- the some-point kind passes up to larger extents, carries a witness point and no side, and is
  exactly what a Zero's negation needs.

My first report's type (`Parted`, holding the witness and its margin) is the some-point kind.
Leaving the every-point kind a bare `Sign` was half the answer.

On the names, "definite sign" should stay with the every-point kind. Over an extent, a sign is
what holds at every point, as it does at one point. The some-point kind is a **parting**: the
extent is not within the band. So:
- Zero: every point within the band;
- sign (Above or Below): every point past it on one side;
- parting: some point past it;
- otherwise, in band.

A face that crosses the plane is a parting and has no sign. That is the split's `Oblique` exactly.

## 3. The text

In `final4/text.md`, replace "A Zero says every point stands within the band. A definite sign
says either that every point stands past the band on one side, or that some point does. Where a
verdict acts on every sign and none is proved, the reading is in band and is refused as one."
with:

> A Zero says every point stands within the band, and a definite sign that every point stands
> past it on one side. A parting says some point stands past it: the extent is not within the
> band. Where a verdict acts on every outcome and none is proved, the reading is in band and is
> refused as one.

Nothing else changes. "Proves only claims about every point" in the Open item now covers the Zero
and the sign, and the half-width sentence already says the product proves only claims about every
point.

## 4. For Ev

Today, no: `decide_across`'s floor, the pair door's `Apart`, the torus witness's `Apart` and the
split's `Oblique` all reach their readers as one bare sign or margin. A reader cannot tell "every
point past" from "some point past", and rule (b)'s `Clear → side.opposite()` may take the second
for the first. Under the text, yes: "definite sign" keeps the every-point claim, which carries a
side and holds on parts. The some-point claim becomes a **parting**, which carries its witness
and holds on any extent that contains that point. Each gets its own type.
