# What a measurement of a product whose copies overlap answers — designer report

## Recommendation (likely)

**A measurement of a body is the sum over its solids, each solid being one piece of material; so over `⊔` it
is additive whatever the census finds, and the measure of the space the pieces occupy together is the
measure of their `∪`.** Under that rule 2.0 for two unit cubes in one place is the right answer, not a wrong
one: `A ⊔ A` is two cubes that collide, the collision is the finding, and two cubes have twice a cube's
volume. Nothing refuses, nothing about the overlap rides the body or the measurement, and the author is told
once, where they are told today: by the at-rest check, at the `⊔`.

What is flawed is not the number. It is that **nothing says what the number means**, and that one ratified
sentence says a finished body promises something a `⊔` does not give. The change is text in three places and
no new mechanism (below, "What changes").

## The premise check

The brief and the issue both call the sum "counted twice" and compare it with "the volume of the material",
taking the occupied region's volume as the true answer. I think that premise is wrong, on four facts.

1. **The area already means "summed over pieces", with no overlap at all.** A bolt seated on a plate, touch
   recorded, no finding: `surface_area` is area(bolt) + area(plate), the seat counted on both, because `⊔`
   keeps both faces. It is not the area of the boundary of the occupied region. So the measurement of a
   legal, quiet assembly is already per piece; a volume that meant "occupied region" would be a second
   meaning inside one struct. (sure: `MassProperties::surface_area` is "a sum of unsigned face areas".)
2. **`[operations.operators]` already says which operator gives which measure.** The four operators "differ
   only in what they do where two operands' material meets": `∪` "merges an overlap", `⊔` "keeps the pieces
   separate". A measurement that merged the overlap of a `⊔` would be doing `∪`'s job in a second place
   (`[one-way]`). The author who wants the occupied volume writes the union. The corpus heat sink, whose
   fins are sunk into the base as one welded thing, is that case: its `⊔` is the modelling slip, and the 25
   findings say so.
3. **The overlap an assertion quiets is the case that decides it.** C6 (`crates/topo/README.md`) and
   `docs/LONGTERM-IDEAS.md` I3: a `Gap` with a negative bound is how a press fit, or a thread modelled as
   overlap, is said today. Its author has stated the overlap is meant. The mass of a pin pressed into a bore
   is the pin's plus the block's; the occupied-region volume would lose material that exists. The issue's
   last line ("an assertion that quiets an overlap leaves the sum as wrong as before") reads the other way:
   the sum is the only answer that is right there, and a refusal would make every stated fit unmeasurable.
4. **The guide already reads it so**: `docs/guide/assembly.md` checks the stand against `2·post + shelf`.

So "is this a question at all?" — the answer is plain once the meaning is stated; what needs Ev is only that
the rule be written, and one ratified sentence re-worded. If Ev holds that a body's volume means the
occupied region's, the coherent alternative is E below, not a refusal bolted on.

## What the issue is evidence of

- **A value whose meaning is unstated.** `mass_properties`' docs say what the walk reads (a finished body,
  the divergence theorem) and never what the answer is of a body with several solids.
  `[topology.conventions]` gives the parts: "a solid is one piece of material", "a body is any number of
  solids". The missing sentence is their sum.
- **A type that is described as meaning two things.** `[topology.tiers]`, under "A finished body": "Two
  solids of one body share no material, and their boundaries meet only at the ties between them." Two
  bullets on: "Nor does anything a `⊔` finds between its operands refuse." Both cannot be promises of one
  type. Provenance: the first sentence is commit `5ef51dcc9` (PR 9881, 2026-12-23), agent-written, approved
  by Ev with "sounds good!"; the PR body Ev approved says the failure "between solids … is the operation's
  defect in its own result, and a finding at a `⊔`". So what Ev agreed to is the narrower thing, and the
  bullet overstates it. The issue's author read the bullet as the promise and concluded the sum is a lie.

## What changes (the final state)

1. **`[operations.operators]`**, one sentence after the table, principle first: a measure of a body (today's
   means: `topo::mass_properties`' volume and area) is the sum over its solids; it is additive over `⊔`, and
   where pieces overlap it is not the measure of the region they occupy, which is their `∪`'s.
2. **`[topology.tiers]`**, the "two solids share no material" bullet, and its twin in
   `crates/topo/README.md`: state it as what a door owes for the solids it made (which "An op answers only
   for what it made" already says), and that pieces a `⊔` put side by side may share material, as a finding.
   No decision changes; the text stops promising what PR 7068 and `[assertions]` say is not promised. This
   is ratified text, so it is in the `[ev]` diff.
3. **Docs of `MassProperties`, `mass_properties`, and the guide's §3**: the same sentence, and in the guide
   that an overlap between copies is reported by `run_checks` (its §4), with `∪` as the way to measure
   merged material. These follow from 1 and need no ruling.

It makes true: `m(a ⊔ b) = m(a) + m(b)` and `m(N copies) = N·m(one)`, unconditionally, at every scalar; a
measurement never depends on whether the census had a lane for a pair, nor on which checks or assertions
exist (`[intent.geometry]`: "a body is the same whatever intent was stated and whichever checks are enabled"
— its readings too). It leaves possible: an author who never runs `run_checks` reads a sum over colliding
parts without being told they collide. That is true of every census finding, not of measurement, and is
`[open.lint-output]`'s question. Reversible: yes, it is text.

**Worked example.** `twin_pair`: two unit cubes, one moved by 0.25. Today: volume 2.0, pad 0, `Met`; one
interference finding at the `⊔`. Proposed: the same, and the docs say 2.0 is the two cubes'. With `assert
Gap ≤ −0.75` over the opposed faces (a stated fit): finding quiet, 2.0. `union(a, b)` measured: 1.25. Under
a refusal (C): unmeasurable in both the loud and the stated case. Under B: 1.25 for the `⊔`, while the area
still counts every touching face twice.

## The alternatives, each as a final state

**B. The measurement answers the occupied region** (the overlap subtracted). The premise's own answer. It
needs the overlap's solid, which is the `∩`, so every measurement of an assembly runs booleans between its
pieces, and refuses where they do (a `∪` over curved pairs in band, or the census's "could not look"). It is
wrong for a stated fit, it splits the meaning of volume from area's (fact 1), and it is `∪` done in a second
place. Reject.

**C. A typed refusal on a body whose solids overlap.** The measurement must then know of the overlap. Either
the fact rides the finished body, which Ev withdrew on PR 7068 ("Nothing rides the finished body but its
contact records"; Ev's question was whether it would "raise the lint to a decision" — this does), or the
door takes the `Product` and reads its census, so a bare body cannot be measured and a pair the census could
not look at must refuse too (today that is most curved pairs,
`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`). It also contradicts
`[assertions]` ("nothing it finds refuses") one step later, and PR 7068's "nothing the assembly reported
becomes a refusal later". Reject.

**D. The sum, with the overlap said beside it** (a field on the answer, or a second finding). Same plumbing
as C. It reports a finding again that `[assertions]` says "is reported once there, however many times its
body is placed or read", and a field that says "this sum may not be what you meant" presumes meaning B.
Reject.

**E. Two types: a body whose solids are disjoint, and an assembly whose pieces may overlap; only the first
has a single volume.** This is the `[unrepresentable]` answer if disjointness were something a reader needs.
But operators return bodies that are operands again (`(p ⊔ q) − t` still overlaps), so the mark would follow
every operator's result: the lint raised to a type. And under the recommended meaning no reader needs
disjointness. Reject; it is what to revisit if one does (see "Not checked").

**F. Per-solid measurement as the primitive, the body's as its sum.** The general form, and what per-part
density will need (no density exists in the tree today; `grep` finds none). It is the recommendation's
meaning made visible in the return type. Not needed to answer this question, and nothing asks for it yet; I
would not build it now, but `work/atrest/a-mass-property-cannot-be-measured-in-a-document.md` (a document
`Measure` of volume) should be built on the rule in "What changes" 1, and can take this form then. Lean:
leave, note on that row.

## Confidence

- Recommendation: **likely**. The one thing that would move me is Ev holding that "volume of a body" means
  the occupied region; then E, not B/C/D.
- Area is already a per-piece sum on quiet assemblies: **sure**.
- The `[topology.tiers]` sentence overstates what PR 9881 decided: **likely** (read from the PR body and its
  two Ev comments; Ev's "sounds good!" covers the whole diff).
- A refusal would refuse assemblies the census cannot look at: **likely** (follows from where the fact would
  have to come from; not run).
- A negative `Gap` bound is today's way to state a fit: **sure** (C6).

## For the orchestrator

- **The `[ev]` question, as I would put it:** "Is a body's measure the sum over its pieces (so two
  overlapping copies in a `⊔` measure as two, and the merged measure is the `∪`'s)?" Yes: the three text
  changes. No: design E.
- **Errors in the brief / issue.** "Counted twice" and the table's "volume of the material" column assume
  meaning B. The issue's "To decide" offers only C and D. "Error pad of 0 and `stop: Met`, as an exact
  answer has" — the type's own docs say a zero pad is not exactness; under the sum the pad and stop are
  honest.
- **Not checked, and worth a look by whoever takes the row:** whether any *other* reader of a finished body
  assumes its solids are disjoint in a way that is not linear. The volume integral is linear, so it degrades
  to the sum; a parity reader would not (a point inside two overlapping pieces crosses an even number of
  faces). `[coincidence.booleans]` says a shell's role is read "off a ray aimed at one of its faces"; if
  that ray counts faces of other solids, a shell lying inside a neighbour's material is misread. The issue's
  runs finished with positive volume, so not on those three. PR 7068 already names two such readers that
  refuse (an overlapping assembly as a cut's tool; a `∪` that fuses overlapping pieces). If a silent one
  exists it is its own issue, and the evidence for E.
- **Off the question:** `product` (Rust and Python) returns the body with the census dropped. That is by
  design (`run_checks(doc, evaluation)` is the report); leave it. I ran no code; the numbers are the issue's.

