# Designer C: what a caller asks, and is told, about an area

## Recommendation

**A measurement answers with a number only for the quantity it was asked for. The area is a quantity of its own, asked for in its own unit: a width in m², stated by the caller, with no default and no floor from ε. Whatever else the walk read comes back as its two ends, never as a number.** (`likely` overall.)

1. **An area question exists at the same door.** It has the same budget, widest-first walk and stops as a volume's. `Met` then means "the summed area enclosure is no wider than the m² you stated". Where the lanes cannot get there, the answer is the narrowest bracket with `Floor` or `Wall`. There is no refusal, as for a volume today.
2. **A volume question says nothing of the area as a number.** The `f64` fields `surface_area` and `area_pad` leave its answer; `area_bracket()` (two ends) stays. So `Met` and `met()` speak of one quantity.
3. **The area becomes something a walk can refine**, cell by cell, wherever it is what keeps a question open. That covers an area question, and also the two volume questions that already read the area (premise check, 3).
4. **Nobody pays for a tight area unasked.** A caller who wants both numbers asks twice on one certificate or finished body (`SignCertificate::measure`, `AtRestBody::measure`).

Why: `[tolerance.measure]` already says a width depends on what the measurement is for, and that every caller states its purpose. The area is the one quantity handed out with no purpose stated. The door's own rule, in `MassMeasurement::met`'s docs, is that a bracket that stopped short is never read as a number met. `surface_area` breaks it: it is the middle of a bracket nobody sized. `VolumeEnclosure`'s docs refuse to offer a volume number for that reason, and offer an area number in the next field.

## Premise check

1. **One related row is stale.** `a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet` says the meter divides by the middle of the area's enclosure. Since PR 10431, `mean_boundary_displacement` divides by the least area enclosed, so `Met` on a volume is honest today. Close the row. The docs of `climb_area` and `HeldFace::settled` (trimmed.rs, run.rs) still say "middle". (`sure`, read)
2. **The missing width is a symptom.** The part that is absent is the area as a quantity: one question type and one stop word cover a result that holds two quantities, and the walk ranks its work by flux width alone (`FaceWork::removable`). (`sure`)
3. **It hurts volume questions too, so it is not only a reporting matter.** (`sure` from the code; not run)
   - *A resolution*: where a patch face's area enclosure reaches zero or below, the meter is infinite. The walk then spends its budget narrowing flux, which cannot help, because no patch round narrows the area (`AreaRounds::Held`).
   - *A claim* (`AtMost`, `AtLeast`, `Contains`): the enclosure is widened by about ε·A at the area's upper end (`BoundaryChange::at`). An area read as 1e12 m² widens it by 1e6 m³ at ε = 1e-6. The claim stays open, since a narrower area could decide it, and nothing narrows the area. It ends `Undecided`, whose text blames the budget or the refinement.
4. **The consumer the deferred valve waits for exists.** `purchasable-area-tightness-valve` reopens "when a consumer asks for a tighter area".
   - `demos/tour/src/cutaway.rs` computes a section's area from three measured areas and asserts by hand that the summed pads are at most a hundredth of a bore hole. That is an area width in m², which it has no way to ask for.
   - The tour's `[label] exact:` line prints the volume with its pad and the area to six decimals with none. `demos/wild` prints the area to 0.001 mm². Neither asked for an area width, so on a 1.5% wall those digits would be unfounded.
   - `bracket.py` prints an area with its pad under a volume resolution.

## In what measure

**ε gives no width for an area.** A volume changes by about ε·A when boundary points move by less than ε, so a length makes sense for it. An area does not behave so: a ripple of height under ε and wavelength about 2πε has slopes near 1, and adds a fixed share of area however small ε is. So:

- "Finer than ε is not offered" has no counterpart for an area. The only floor is arithmetic, and `Floor` says so.
- There is no honest conversion of an area's width to a length. The A2 gauge (`area_gauge_ok`) divides by a face's perimeter, which a closed surface does not have. Dividing by total curvature fails on planes.
- The number is the area of the surface *as described*, and the clause should say so.
- **Claims on an area (at most, at least) are not offered.** What such a claim means under the model is open, for the reason above, and nobody asks one. Leave it unbuilt.

**m², or a share of the area?** A close call; I lean to m². It is the unit a printed decimal or a tolerance is stated in, and it matches the same clause's "a claim on a volume states its own tolerance, a volume". A share suits a script that does not know its body's size, but such a caller can read the bracket and continue with a width from it. A share can be added later as sugar, so this is easy to reverse.

## Text to change

`[tolerance.measure]`, the resolution bullet, then a new one (a draft for the orchestrator to word):

> - **A consumer that wants a number passes the width it needs, in the measure of the quantity it wants**, and gets a number for that quantity alone. Anything else the walk read is told by its two ends. For a volume the width is a resolution: the boundary displacement that it may amount to. The model defines a volume only to ε of that, so no finer one is offered.
> - **An area's width is an area.** The model sets no least one: a move of the boundary by less than ε can change its area by any amount upward. The number is the area of the surface as it is described.

The bullet's other sentences (a sizing decides nothing; whoever would compare passes the comparison) stay, and hold for both.

**Provenance.**
- "Every caller states its purpose, no default" is Ev's own (PR 5574: "ideally every caller can be made to specify what it actually needs up front"). This extends it.
- The displacement resolution is agent-written text that Ev approved there. The PR 5574 discussion I read never raised the area's width.
- S-CERT Q1 (no always-on area metering) is recorded as Ev's, in chat, 2026-08-29. I found only the agent's record. **This keeps Q1**: a caller who does not ask pays nothing. It opens the valve Q1 deferred.
- The valve row's sketch predates the door. Its item 3, a typed refusal when the target is out of reach, should go: a sizing never refuses for being wide.

## Final state in code (today's means)

- **The quantity is in the type.** The question carries which quantity it asks for (`Question<T, Volume>`, `Question<T, Area>`), and the answer's `met()` returns that quantity's number. `Sign` and the claims exist only for a volume, so an area claim does not typecheck. Python gets one more constructor, such as `Settle.area(width)`. Moments, which the clause names, would join the same way.
- **The area has its own cells and rounds.** Each knot-span cell holds an area enclosure at its own round beside its flux enclosure. A unit of work is a cell of either quantity, ranked by what it takes off *the width this question reads*: area for an area question; flux/3 plus ε·area for a claim; for a resolution, flux, and area while the least area is what fails the meter. An exact-flux face, at its floor today, is still refinable in area.
- **`AreaRounds::Held` and the trimmed lane's private climb go.** `climb_area` refines an area inside the lane until `hi ≤ 3·lo`, a target the lane chose. The walk now does this for every lane. That answers `the-area-pass-never-refines-beside-a-converged-volume` and gives `trimmed-area-climb-does-not-refine-the-cells-that-carry-the-width` its home.
- **Round 0's area can be coarse.** A volume needs only a positive least area within a small factor, so the fixed 32 × 32 cells a span need not be read for it. On an offset's fit the area pass is 82% of a 3.0 s reading (`a-fitted-faces-volume-is-its-area-pass-at-seconds-a-reading`).
- **Area work is charged to the budget** (`the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend`). This is a prerequisite: the budget is a multiple of the reading.
- **The rule's order matters.** The present rule is first order: half the width costs four times the cells. From 1.5% to 0.01% is about 2·10⁴ times the cells. A second-order pad where `|S_u × S_v|` is bounded off zero, with today's elsewhere, makes it about 150 times. The door is right without it, but would often answer `Wall`. (`likely`; arithmetic, not measured)

**Worked example.** A body with ordinary spline walls, true area near 6.35 m².
- *Today*: `Resolution(1 µm)` answers `Met`, and `surface_area` = 6.346 with `area_pad` 0.095. A caller who prints the first prints two or three false digits.
- *Proposed*: the same question answers `Met` with a volume number, and an area known to lie in [6.251, 6.441]. Asking for the area to 0.001 m² refines area cells until it is `Met`, or answers `Wall` with the bracket reached.
- *Planar box*: the area question is `Met` at round 0 and costs one reading.

## Alternatives

| Final state | Why it lost |
|---|---|
| **Leave it; document that `Met` is the volume's** | Coherent, and cheapest. But the answer still offers a number nobody sized, the cutaway still cannot ask for what it needs, and volume questions still stall on an area no round narrows. |
| **Remove the area number, add no question** | Honest, and keeps Q1 whole. It leaves the cutaway and every caller who prints an area with nothing. This is the fallback if Ev thinks the need too thin; the walk must still refine the area for volume questions. |
| **One question with two widths** (`Resolution { length, area }`) | Every volume caller must invent an area width, the arbitrary number Ev removed in PR 5574. `Wall` no longer says which quantity fell short. |
| **The same, the area width optional** | The closest rival: one call where a caller wants both. With none given, the answer still needs the "ends only" rule, now at run time instead of in the type, and one stop still covers two quantities. Buildable later as sugar over two questions. |
| **Derive the area's width from the volume's length** | No conversion exists (above). It also makes every volume caller pay for a tight area, which Q1 declined. |
| **Refuse, or a new stop, when the area is wide** | "Wide" compared with what? That needs the stated width this proposal adds. |

## For the `[ev]` PR

One question is enough: *"A measurement gives a number only for the quantity it was asked for, and an area is asked for by a width in m². Yes?"* On yes: build in the order charge the area work, refine it by cell, then the door and its consumers. If Ev prefers a share of the area, only the unit changes. The cell refinement for volume questions (premise check, 3) is a defect fix that needs no ruling, and can start now.

## Confidence

- `sure`: an area needs its own question; ε gives it no width; the stale row; the walk never refines a patch face's area.
- `likely`: ends only for the unasked quantity; the quantity in the type rather than one more `Settle` variant; the second-order cost figure.
- `unsure`: m² over a share.

## Not checked, assumed, and found

- I ran nothing. Widths and timings are the tracker rows'. The claim that ends `Undecided` on a wide area needs a fixture, for example the (11, 1) wall in `a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area` with an `AtMost`.
- GitHub's GraphQL was refused here. I read comments on PRs 5574 and 6102 by REST (some cut short), and not those on 10110 or 10431.
- About 130 test files name `surface_area` or `area_pad`. I did not triage them; on closed-form bodies the two ends coincide at `f64`.
- **To file:** the claim that ends `Undecided` on an area nothing refines. The tour's and `demos/wild`'s printed area digits.
- **To widen:** `mesh::validate::check_volume` callers pass `surface_area` as the slack's lever (`demos/tour/src/lily.rs`, several mesh tests), so a wide area makes that check looser. This belongs with `suite-rows-compare-a-resolution-sized-volume-against-a-fixed-window`.
