# What a caller asks for, and is told, about a measured area (designer B)

## Recommendation

**A measurement answers the one quantity its question names, and nothing else.** A caller who wants the volume asks about the volume and gets the volume's enclosure with why it stopped. A caller who wants the area asks about the area, states how wide its enclosure may be **as an area (m²)**, and gets the area's enclosure with why *that* stopped. No answer carries an area that nobody sized.

Reason: today one word (`Stop::Met`) stands beside two enclosures and is true of one. The width is not the root fault. The fault is that the answer holds a quantity the question never mentioned. Once a question names its quantity, "met, with an area 10⁵ times too wide" cannot be written down.

Two consequences:

- **An area question refines the area**, widest first, within its budget. Where it cannot reach the width it answers as a volume does: the narrowest enclosure, with `Floor` or `Wall`. No new refusal is needed.
- **Any question refines whatever its answer waits on.** A volume question also reads the area (below), so its walk may narrow the area too when that is what holds it up.

Confidence: one quantity per answer, **likely** (sure that `Met` must stop covering an unasked area); the unit, **likely**; refining what the answer waits on, **sure** as a rule, unsure of the ranking.

## Premise check

1. **The principle is already ratified; the code falls short of it.** `[tolerance.measure]` opens "A certified measurement (volume, area, moments) is an enclosure ... every caller states its purpose and its work budget at the call; there is no default" (wording from PR 5574, 2026-10-22, answering Ev's "ideally every caller can be made to specify what it actually needs up front"). For an area no caller can. What Ev has not settled is the shape of the answer, the area's unit, and that ε sets no floor for it.
2. **"A resolution there asks for a width of the volume" is half of it.** The volume's own questions read the area in two places:
   - the resolution's length is flux width / (3 · least area) (`mean_boundary_displacement`), so a low area end near zero can keep an exact volume from ever meeting;
   - a claim on a volume (`AtMost`, `AtLeast`, `Contains`) is widened by ε times the area's *upper* end (`BoundaryChange::at`). With an area 10⁵ times too wide, a claim the model does determine can stay open until the budget ends. More budget cannot help on the patch lanes, whose area never narrows, yet `least_change` treats the area's lower end as within a later round's reach. (Read from the code, not run.)
3. **`a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet` (P2) looks fixed.** Commit `1877330c317` (PR 10431, the day after the row was filed) moved the meter from the middle of the area to its least end. Its second "done when" arm holds. Doc comments in `trimmed.rs` (`lever_met`, `climb_area`) still describe the middle.
4. **The deferral's condition is met.** `purchasable-area-tightness-valve` waits for a consumer, citing Ev in chat (2026-08-29; I found only second-hand records). Consumers today:
   - the tour (`demos/tour/src/lib.rs`) prints `A = {:.6} m^2` with no width, under `Met` and under `Floor`/`Wall`; `demos/wild` does likewise;
   - Python's `MassProperties.__repr__` prints the area with no width;
   - `cutaway.rs` asserts its area half-width is under 1% of a bore hole, and has no way to ask for that;
   - `mesh::validate::check_volume` takes the area as its slack, so an area read too large silently weakens the check.

   That ruling declined *always-on* area metering. This keeps to it: an area is refined only when asked for, or when a volume's answer waits on it.

## Why an area's width is stated as an area

A volume's resolution is a length because moving every boundary point by less than ε changes the volume by at most about ε times the area. So the model fixes a volume to a known fineness, and no finer resolution is offered.

**No such bound exists for an area.** Take a flat 1 m² face and ripple it with amplitude a and wavelength a, for any a below ε. Every point moves less than ε, yet the area grows more than fourfold, and a shorter wavelength grows it without limit. Hence:

- there is no length to convert an area's width into, so it is stated in the area's own unit, as a claim's tolerance on a volume is a volume (Ev, PR 10110);
- ε gives no floor on what may be asked. The budget and the arithmetic do (`Wall`, `Floor`);
- an area is that of the surface **as the body describes it**. It is a number to report, and does not carry over to every body within ε;
- the volume claim's rule ("no move of less than ε takes it past") cannot be copied to areas, since a ripple always takes an area past an upper bound. **I would offer no area claims now.** Nobody asks for one. If someone does, it needs its own rule.

*Closest alternative on the unit:* a fraction of the area. It suits a caller who does not know the body's size. I lean to the absolute width: the callers that state a need (six printed decimals, 1% of a hole, a gap against a closed form) state it absolutely, and a caller wanting a fraction can read once and then ask. A second form could be added later, so this is easy to revise.

## The final state

- **Questions.** A volume question is today's `Settle` (sign, claims, resolution as a length). An area question has one form, an enclosure no wider than a stated area. Each carries its own budget.
- **Answers are typed by the question.** An area question returns an area enclosure (closed-form sum, quadrature bracket, number, half-width) and its stop; a volume question the same for the volume. `MassProperties`, which pairs them, leaves the public doors. `met()` then means what it says for either. In Rust this can be a sealed trait whose question type names its answer type; in Python, two question constructors with two result classes. The names are the unit's to choose.
- **Wanting both is two questions.** `AtRestBody::measure` already continues from the rounds the validity gate ran, so the surface is not read again. A helper that asks both and returns both answers, each with its stop, can be layered on top.
- **Moments fit** the same rule when they come: each is a quantity with its own question.
- **The lanes.** `AreaRounds::Held` goes, and the area becomes something the walk refines by round, per knot-span cell on the rectangle lanes. The trimmed lane's climb becomes the same refinement, splitting the cells that carry the width; its private stopping rule (`lever_met`) goes. Which enclosure to refine next is ranked by how much it narrows *the question's own* width per unit of work.

**Worked example.** The (5, 1) wall in `a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area`: volume 0.4728, area read as 2.0e10 ± 2.0e10 m².
- *Today:* asked for 1.02e-6 m, it answers `Met` with volume 0.47280 ± 1.7e-6 and, in the same value, `surface_area = 2.0e10`.
- *Proposed:* the volume question answers the volume, `Met`, with no area in it. Asked for the area to 1e-3 m², it answers `Met` at that width, or `Wall`/`Floor` with the bracket reached, and `met()` refuses to hand over a number.

## Text to change

`docs/DESIGN.md` `[tolerance.measure]`. After "there is no default." add:

> A question names the quantity it is about, and its answer holds that quantity alone: a measurement read on the way to another is not an answer, since nobody said how narrow it had to be.

In the resolution bullet, scope the length to a volume, then add:

> An area has no such length: a ripple finer than ε multiplies it, so the model bounds no area by how far its points may move. It is the area of the surface as the body describes it, its resolution is a width in its own unit, and ε sets no floor for it.

In the first bullet, "refines where the enclosure is widest" becomes "refines whatever its answer still waits on, widest first".

`crates/geom-brep/README.md` C12(7) needs no change. Its "never refuses for being wide" holds for areas too.

## The alternatives, and why each lost

- **A. One question states both widths; the answer holds both, each with its stop.** Coherent, and handy for printing. It lost because one budget then serves two aims, which needs a rule for sharing it, and a caller who wants only a volume must still say something about the area. It survives as the helper above.
- **B. Keep the by-product, but only as a bracket, with no midpoint number and documented as unsized.** The nearest rival, and the smallest coherent state. It stops the false number, but one stop still sits beside two quantities, and a caller who needs a narrower area still cannot get one.
- **C. `Met` covers both, the area's width derived from the volume's length.** It needs a conversion from length to area. The candidates are the perimeter (zero on a closed surface) and total curvature (another quantity to certify), and the ripple shows neither bounds the area.
- **D. A fixed fineness for every area, chosen by the kernel.** This is a default, which Ev removed for volumes, and it charges every volume question for an area it may not read.
- **E. No area at the door.** Coherent, but the consumers above are real, and the kernel must hold the enclosure anyway for its volume questions.
- **F. Leave it.** Not coherent: `MassMeasurement::met()` promises that "a bracket that stopped short is never read as a number met", and hands over exactly that for the area.

## For the orchestrator

**One question for Ev, perhaps two:** (1) does an answer hold only the quantity asked about; (2) is an area's width stated as an area, with no floor from ε. The rest is implementation.

**Suggested units:** first the typed questions and answers, which end the false `Met` even with today's fixed area rule (an area question then stops at `Floor`); then the area as something the walk refines. The second closes `the-area-pass-never-refines-beside-a-converged-volume`, `trimmed-area-climb-does-not-refine-the-cells-that-carry-the-width` and the deferred valve row. That row's typed refusal (its item 3) is not needed.

**The area may be much cheaper to narrow than the valve row says.** It prices an ε-scale area at 10³–10⁴ times the pieces, because the rule's error shrinks only in proportion to the cell size h. That rule (`area_midpoint_taylor`) pads each cell by the *largest slope* times h/2 per axis. Over a cell symmetric about its midpoint, the constant part of the slope integrates to zero, so only its *variation* r (half the slope's range over the cell) need be padded, by r·h/4. That is never worse than half of today's pad, and falls as h² where the slope's hull shrinks with the cell. It needs the signed slope enclosure (the lanes keep only its magnitude), hulls cut finer with the round (they are fixed at four blocks a span), and today's pad where the integrand has a kink. Derived on paper, not run: **likely**. It does not affect the recommendation.

**Off the question:** close the P2 row in premise point 3 after a check, with its stale comments. The tour's, wild's and Python's widthless area prints are wrong today; the first unit fixes them, or they can be fixed sooner by printing the half-width.

**Not checked:** I ran no code. The wall's figures are the tracker's, and I took the area lane as unchanged since. I did not search for a claim that is actually stuck on a wide area; one such row would be the best evidence for the third text change.
