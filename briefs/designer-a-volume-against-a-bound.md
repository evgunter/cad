# Designer brief: what a volume held against a user's bound answers

Read `docs/prompts/designer.md` in full first; it binds you. This brief states a problem and not its answers. Work read-only: do not push or comment anywhere. Main is `origin/main` (fetch first). A measurement that would decide something goes in your report by name, unless it is a quick one that you can run.

## What happened

The kernel holds quantities against its tolerance ε. The ratified rule is that ε is a length at a point: "correct to within ε" means that every point lies within ε of where it should. DESIGN `[intrinsic.epsilon]` ends with "A quantity that is not such a distance (a mean width 2A/P, a mean thickness V/A) decides nothing against ε." SCALAR is taking such quantities out of the kernel's decisions, site by site.

A census then reached a door where a caller asks about a volume: `topo::Settle::AtMost`, `AtLeast` and `Contains`, "is the volume at most b", "at least b", "between lo and hi". The door reads the volume as an enclosure and refines it. At each round it forms `(b − V)/A`, with `A` the measured surface's area, and holds that against the band. The quotient is how far the whole boundary would have to move, on average, to make up the difference. It is the distance of no point.

The clause that ratifies this door, `[tolerance.measure]`, counts on such a reading: the door stops where "the enclosure lies wholly in the band", and "the model defines its measures only to ε of boundary displacement". So two ratified clauses disagree, or one of them means something that its words do not say.

## The question

What does it mean to ask this kernel whether a volume is within a bound, and what should the answer be where the volume is as close to the bound as the model's own tolerance leaves it? What should be true of the door, and of the two clauses, once that is settled?

The door's other purposes are in scope as far as the answer reaches them: a volume's sign, and a resolution. So are the kernel's other measures (an area, a moment, a length along a curve) if a caller could ask the same of them.

## Evidence

- **The door:** `crates/topo/src/props/settle.rs` (`Settle`, `relation_step`, `contains_step`, `Step`, `Stop`, `Budget`), `crates/topo/src/props.rs` (`settle_on`, `deciding_walk`, `mass_properties`), and `Margin::over_lever` in `geom-core`.
- **What it does today,** from reading: a body whose volume *is* the bound ends in `Stop::Band` for `AtMost`, for `AtLeast` and for a `Contains` whose end it is, at `f64` and at an enclosure. So does any volume within Kε of boundary displacement of the bound, on either side. Check that by running it.
- **Who asks it:** the Rust and Python APIs (`crates/pncad/src/lib.rs`'s example, `crates/pncad-py/src/py/value.rs`), and tests that ask whether a body's volume is near its closed form. `crates/editor-core/tests/union_fold_face_face_touch.rs` `volume_holds` widens its claim to `2·K·ε·A`, "the nearest claim the funnel decides". Look for a caller inside the kernel. A document cannot ask it yet: `docs/ERROR-DESIGN.md` E3, and `work/atrest/a-mass-property-cannot-be-measured-in-a-document.md`.
- **The nearest neighbours, which hold a true distance:** a clearance against a bound and an assertion on a length (`docs/ERROR-DESIGN.md` E3, E7, E10).
- **What Ev has said:**
  - PR 5574 (the door): "what determines what the required precision should be?", "is what it actually wants something like 'refine until this predicate resolves', such that we could just pass the predicate in?", and against a default precision: "the default, if not epsilon itself, feels pretty arbitrary. ideally every caller can be made to specify what it actually needs up front".
  - PR 5119 (a shell's role): "huh, i thought we were getting rid of V/A entirely". There a volume's sign is now read off its enclosure alone, and never against the band.
  - The sentence of `[intrinsic.epsilon]` quoted above: trace its provenance, and say whether Ev wrote it, asked for it or approved it among other text.
- **The row on the class:** `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`.

## What the orchestrator needs back

The report that `docs/prompts/designer.md` section 5 asks for, sent to me with `send_message` (`session_id: "@parent"`), and also:

- three worked cases, each with the answer in your final state at `f64` and over an enclosure: a unit cube asked "at most 1"; a part 1e-7 over a bound that its author typed; and a curved body whose enclosure stops narrowing while it still holds the bound;
- which ratified text changes, in the words you would put there;
- what Ev has to decide, as against what already follows from what Ev has said.

First line: `DESIGN: a volume against a bound`. Name no model in the report. Then stop: I may come back with another round.
