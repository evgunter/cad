# What a measurement of a body measures

## Recommendation

**Keep the number and state what it means. The volume, area or moment of a body is the sum of its solids' own, whether or not they touch or overlap. The overlap stays the `⊔`'s finding, reported by `run_checks`, and is not said again by the measurement.** (`sure` of the sum; `likely` that the measurement itself should carry no notice.)

A `⊔` (assemble) states that its operands are separate pieces, and a `∪` (union) that they are one material. Two unit cubes assembled in one place are two pieces holding 1 m³ each, so 2 is the exact answer to what was written. The author who meant 1 meant `∪`, and the interference finding is what tells them so.

What is wrong today is that nothing states this. DESIGN and the docs of `mass_properties` do not say what a measurement of several solids is, and one DESIGN sentence reads as a promise that solids never overlap. The change is therefore text and test rows, with no change to any answer.

## Premise check

1. **"The overlap's volume is counted twice" assumes the measurement is of the union.** It is counted once in each of two pieces. The tracker row's column "Volume of the material" is the volume of `∪`, an operator the author did not write.
2. **Overlap is not where sum and union first differ.** Pieces that only touch already show it. The guide's bench has two posts under a shelf, and each seat counts in the area twice, once per part. Under `∪` the seats leave the area. A rule triggered by overlap would leave area meaning "per piece" when parts touch and "of the union" when they overlap.
3. **Ev was told this consequence.** The PR 5494 comment on what fusing changes (2026-10-21) says: "Apart, it is an interference finding, and the volume counts twice." That was agent-written, and Ev approved the operator design later in the thread without remarking on it. It is not a ruling.
4. **"The body alone carries nothing of it" is a ruling, not an oversight.** PR 7068 first proposed that a reported overlap ride the finished body. Ev questioned it, and it was withdrawn: "Nothing rides the finished body but its contact records." Any answer in which the measurement knows of the overlap reverses that.
5. **A pad of 0 does not say "exact".** `MassProperties`' docs say it means every face took a closed form. Here the number is right anyway, up to rounding.

## The part of the design that is missing

A body is "any number of solids, none included" (`[topology.conventions]`), and nothing says which of two kinds a question about it is:

- **A question about points**: is this point in material, how near is `a` to `b`? Only the set of points matters, and an overlap changes nothing. This is why a cut may read its tool `p ⊔ q` as `p ∪ q` (`[topo.cut-material]`: "`⊔` and `∪` have the same material").
- **A question about amount**: how many solids, how much volume, area or moment? It adds over the pieces.

`solids(x)` is already additive: `A ⊔ A` has 2. Volume should answer about the same thing.

## Why the sum is right as a final state

- **It is what `⊔` means** (`[operations.operators]`: "keeps the pieces separate"). An operator alone decides the meetings between its operands. A measurement that merged them would decide that meeting again, as a `∪` nobody wrote (`[one-way]`).
- **It is what mass is.** A pin pressed into a plate weighs pin plus plate, although the drawn shapes overlap at the fit. If the pin is steel and the plate aluminium, the overlap has no density of its own, so the mass is defined only per piece. DESIGN treats an overlap an assertion allows as a legitimate model (`[assertions.quiet]`).
- **It gives laws with no exception.** `V(p ⊔ q) = V(p) + V(q)` always, `V(∅) = 0`, and `V((p ⊔ q) − t) = V(p − t) + V(q − t)`, matching the ratified "`−` acts piece by piece". The value is continuous as a part slides from apart through touching to overlapping.
- **It needs no knowledge of the overlap**, so it holds for pairs the census could not decide, and `mass_properties` stays a function of the body.
- **It matches the other readers of a whole body.** Meshes are validated, and STL is written, solid by solid, "since solids of one body may touch or overlap" (`[mesh.boundary]`).

## Who is told

The person, by `run_checks(doc, evaluation)`: loud until an assertion says the overlap is meant, and refusable with `enforce_checks(.., at_rest=Error)`. The viewer runs the same check. `[assertions]` says a finding "is reported once there, however many times its body is placed or read", and a measurement is a read.

`product` returning the body alone is therefore not a silent discard under `[loud-failure]`: the finding is one call away on the same evaluation, and export and meshing stand in the same position. The guide should say it where it first measures an assembly, since section 2 measures and section 4 is the first to mention overlap.

**The cost, stated plainly:** someone who overlaps parts by mistake, never runs the checks and wanted the union gets a number with no warning beside it. That is true of everything they take from that product, so if Ev wants it closed, the place is the product door and not one of its readers.

## Worked examples

| Written | Volume | Finding | To get the other number |
|---|---:|---|---|
| two unit cubes in one place, `a ⊔ b` | 2 | interference | `a ∪ b` gives 1 |
| base `⊔` 5 fins, each sunk 1/16 | 1.3212890625 | 25 | `∪` gives 1.27734375, as the heat sink demo is written |
| pin pressed into a plate, overlap asserted | pin + plate | quieted | the amount shared is the volume of `pin ∩ plate` |

The first two sums are the tracker row's measurements. I ran nothing, and the `∪` values are the row's material column.

## Text to change

1. **DESIGN `[topology.conventions]`**, after "A body is any number of solids, none included". New text, so it needs Ev:
   > **An amount is a sum over solids.** What a body holds of a quantity (its volume, area and moments, as its count of solids) is the sum of what each solid holds by itself, so ∅ holds none. Solids that touch or overlap are still separate pieces, and each counts whole: an overlap counts in both, and a shared wall counts in the area of both. The amount of the merged material is a measurement of the union.
2. **DESIGN `[topology.tiers]`**, "Two solids of one body share no material, and their boundaries meet only at the ties between them". Taken alone it says sum and union agree on every finished body, which is false of a `⊔`. The next bullet already gives the exception ("Nor does anything a `⊔` finds between its operands refuse"). Open the sentence with "But for an overlap a `⊔` or an added material reported,". This changes no decision: Ev approved the bullet's rule on PR 9881, whose body defines `⊔` as reporting an overlap "instead of refusing it".
3. **Descriptions, no sign-off needed**: the docs of `topo::mass_properties` and `MassProperties`; `mass_properties` and `product` in `pncad.pyi`; `docs/guide/assembly.md` section 2, one sentence: "This adds up the parts. Where two overlap, the overlap counts in both, and `run_checks` (section 4) reports it."
4. **Test rows**: the additive law on overlapping, touching and coincident pairs, for volume and area.
5. **Tracker**: close the row on this text. `a-mass-property-cannot-be-measured-in-a-document` inherits the definition, so a document's `volume(x)` is the same sum.

## The alternatives, each as a final state

**B. A typed refusal while any pieces overlap.** It makes a mistaken overlap impossible to weigh. It lost because:
- it makes a finding refuse one call later, against `[assertions]` ("nothing it finds refuses");
- a press fit, a legitimate model, has no mass. If an assertion unlocks it, a kernel measurement depends on the document, and the number unlocked is still this sum, so the refusal was never about the number;
- the body must carry the overlap, which PR 7068 withdrew;
- pairs the census could not decide must refuse too, so many curved assemblies lose their mass.

**C. Answer the union's volume.** It is coherent if a body is only its set of points. It lost because it makes `⊔` and `∪` differ in the count and agree in the volume, gives a pressed assembly less mass than its parts, runs a union inside a measurement (which refuses wherever the union does), and must drop every touching wall from the area to be consistent. The author who wants it writes `∪`.

**D. The sum with a notice in the answer** (a flag, or a pad as wide as the overlap). This is the closest rival, and the one to choose if Ev wants the reader told. It lost because the notice must travel on the body (PR 7068 again) and through a second channel (`[open.lint-output]`: findings "should not travel through a side channel"). It would also repeat at every measurement and stay on after an assertion quiets the finding. A widened pad is simply false: the pad bounds the error, and there is none.

**E. No total for a body: measure one solid at a time and let the caller add.** This makes the ambiguity unwritable. It lost because the sum is the only total consistent with `⊔`, so every caller would write the same loop. A per-solid breakdown beside the total would be useful for a parts list, but no need for it is recorded.

**F. Leave everything as it is.** The answers are identical to the recommendation. It lost because the meaning stays unwritten, and a reader who assumes the union has nothing to correct them. This row is the evidence.

**Reversibility.** The recommendation is the easiest to leave. It stores nothing, and D could be added later without changing a number.

## For the orchestrator

- **Is this a question for Ev?** Yes, one yes/no on text 1, because it binds future work. The answer follows closely from ratified text, so I would present it as a proposal with D as the live alternative, not as an open fork.
- **Error in the brief**: "counted twice" and the row's title state the union reading as fact. Retitle the row, or the `[ev]` body will argue against itself.
- **Checked by reading only**: that Python's `product` returns the bare body, that the viewer runs the at-rest check, and that no non-test boolean code I grepped reads a whole body's `mass_properties`.
- **Off the question, already filed**: a boolean over an instance drops the part's findings (a cut was seen to report the part's overlap as the host's own; the row still wants a union shown): `work/atrest/a-boolean-over-an-instance-drops-its-parts-census-findings.md` (P2). This recommendation rests on the finding always arriving, so that row gains weight.
- **Off the question, not filed**: STEP import calls its gate "the same gate a native `⊔` goes through", but refuses solids that overlap (`crates/step-import/src/lib.rs`, module docs, "The aggregate gate is tier 3′"). Export writes solids as they stand, so by these docs a press-fit assembly we export would not import again. I did not run it or search for a ruling that import should differ. It belongs in IMPORTGATE.
