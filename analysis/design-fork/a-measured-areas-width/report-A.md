# Designer A: what a measurement asks, and is told, about the area

## Recommendation (likely)

**A measurement's question names each number it wants, with that number's own
width. A number it did not ask for comes back as an enclosure only, never as
"the area". The area that the volume's own question leans on is refined as far
as that question needs, by the walk, with nothing stated by the caller.**

The reason: `[tolerance.measure]` says a width "depends only on what it is
for" and "there is no default", and the area is the one quantity the door
returns with a default width and no stated purpose. Three parts:

1. **Tell (sure).** The result gives a number with a pad, and the word `Met`,
   only for what was asked. An unasked quantity is returned as its certified
   bracket, with no midpoint offered and no stop word covering it. Today
   `MassMeasurement::met()` hands back `MassProperties` whole, so
   `surface_area` reads as a number met.
2. **Derived need (likely).** The area has two readers inside the door: the
   resolution's lever (flux width over three times the least area) and a
   claim's boundary change (ε times the greatest area). Each implies how
   narrow the area must be for the volume's question. The walk refines a
   face's area when that is what the predicate waits on, as it refines the
   flux. So the area rule narrows by the round on every lane
   (`AreaRounds::Held` goes), on its own axis, not tied to the flux's rounds.
3. **Ask (likely).** A consumer that wants the area as a number states a
   resolution for it: **an area**, the most the enclosure may be wide.
   `Stop::Met` means every number asked met its width; otherwise `Floor` or
   `Wall` with the bracket, as for the volume. No new refusal, no floor from
   ε, and no claims on an area until a consumer exists.

## Premise check

- **The statement holds, sharpened.** "The area" in `MassProperties` means
  two things: an auxiliary of the volume's measurement, whose needed width is
  derivable, and a measured quantity in its own right, which nobody asked
  about. "Should `Met` cover the area" is the symptom: neither answer is right
  while the question cannot name the area.
- **It is also one level down.** The lanes freeze the area at the first
  reading, and the layers above compensate: the meter reads the least area, a
  straddling extent is a floor at once (`Held`), the trimmed lane runs a
  private lever loop (`climb_area`), and a tripwire guards (`area_gauge_ok`).
- **The harm a user sees**: on the closed precursor row's (8,1) wall the door
  answers `Met` with `surface_area = 1.7e6 ± 1.7e6` for a true 6.35 m².
- **A kernel consumer already needs a narrower area** (likely; read off
  `BoundaryChange::at` and `ClaimRound::width`, not run). A claim widens the
  volume's enclosure by ε·A at the area's upper end. On that wall the change
  is some 5e5 times the true one, so a claim holds only at a tolerance that
  much looser, or stays open on a width that no round narrows. So the
  deferred valve's condition, "when a consumer asks", is met inside the kernel.

## What an area's width can be measured in

- **Not a boundary displacement** (sure). The first variation of volume under
  a normal displacement δ is ∫δ dA, so width over area is a mean displacement.
  That of area is ∫2Hδ dA (H the mean curvature): zero on a plane, of either
  sign elsewhere, so no length is what an area's width amounts to.
- **ε does not reach the area** (sure of the mathematics). Moving every point
  by less than ε bounds the volume's change (about ε·A) but not the area's: a
  finely wrinkled surface within ε has any larger area. So `[intrinsic.epsilon]`
  fixes the area from below only. The area measured is the stored
  description's, and there is no ε floor to offer.
- **An area** (recommended, likely): `Met` is `width ≤ w`, with no division,
  no lever and no degenerate case. It is what a purpose usually yields (the
  cutaway demo wants "a hundredth of a bore hole") and it matches a claim's
  tolerance ("a volume, beside its bound"). **A ratio** width/area is the
  close alternative, stateable without knowing the answer; it re-creates the
  lever problem (which end divides?) and can be an interface's sugar after a
  first reading. Easy to reverse: it is one variant's payload.

## The final states compared

- **R, recommended.** Makes true: `Met` never stands beside a number nobody
  sized; an unsized midpoint cannot be taken for the area, since none is
  offered; a volume question pays for area refinement only as far as its lever
  or claim needs; one mechanism serves the caller's area resolution, the lever
  and the claim, so `climb_area`'s private loop and `Held` lose their reason.
  Leaves possible: an area resolution out of the budget's reach, answered
  `Wall` with the bracket. Reversible: the measure is the question's payload.
- **C, tell only** (part 1 alone). Coherent and a strict subset of R. It
  loses because a consumer that needs the area can only assert on the pad
  afterwards, and the lever and the claim's ε·A stay with a frozen rule.
- **B, one conjunction**: every resolution carries both widths. A caller who
  wants only the volume must state an area width it has no purpose for, the
  "bracket sized by a guess" the clause forbids.
- **D, always-on**: the area's width derived from the volume's resolution. No
  displacement measure exists for an area; Ev declined always-on metering
  (S-CERT Q1); an ε-scale target multiplies cells 1e3 to 1e4 times. R part 2
  differs: it refines the area only to what the volume's predicate needs.
- **E, a separate door for the area.** Loses to "there is one door": the
  lanes read both in one pass, and a continuation asks a second question.
- **F, leave as is.** Not coherent with `[tolerance.measure]` as written.

The ask's shape under R is the orchestrator's: I lean to one resolution naming
the numbers wanted; one number a question, with a continuation, is as sound.

## Worked example: the (8,1) rational wall, resolution 1.02e-6 m, area 6.35 m²

- *Today*: `Met`; volume 0.47280 ± 2.4e-6; `surface_area` 1.7e6 ± 1.7e6.
- *R, volume asked*: `Met`, the volume as today; the area only as the bracket,
  about [6, 3.4e6], which nothing calls met. The lever needed only a positive
  lower end, so nothing more was spent on the area.
- *R, a claim `AtMost` asked*: the walk sees the claim open on ε·(A_hi − A_lo)
  and refines that wall's area; it settles, or ends `Wall`.
- *R, the area asked to 0.06 m²*: `Met` with 6.35 ± 0.03, or `Wall`.

## Ratified text I would change

- **`[tolerance.measure]`** (the door is PR 5741; the text was last rewritten
  in the 2026-12-23 prose pass, `d7e0ae28bf1`). Its opening names "volume,
  area, moments" and every bullet after says "a volume". Add: the purpose
  names the quantity; a quantity not asked is an enclosure and carries no
  stop; an area's resolution is an area, with the first-variation reason; a
  quantity the predicate leans on is refined as far as the predicate needs. I
  did not trace whether "a volume" is Ev's wording or the prose pass's (unsure).
- **S-CERT Q1** (Ev, in chat, 2026-08-29; known to me only through
  `purchasable-area-tightness-valve`): "the wide-but-sound default bracket
  stands", a valve when a consumer asks. It predates the door. R keeps its
  substance (nothing always-on) and changes one thing: under "there is no
  default" the unasked area is an unsized bracket, not a default-quality
  number. The door is the later redesign, so Q1's wording gives way. The
  valve's typed area refusal is answered by `Stop`.

## Questions for Ev, each a word

- **Q1.** A measurement returns a number, and `Met`, only for what its
  question asked; whatever else it computed comes back as a bracket.
- **Q2.** A caller who wants the area's number states its width as an area,
  with no displacement measure and no ε floor. (Yes; a ratio; or no ask yet,
  in which case parts 1 and 2 stand without it.)
- **Q3.** Since moves under ε do not bound an area from above, "the area" is
  the stored description's, ε says nothing of it, and claims on an area wait.

Not Ev's: that the area rule narrows by the round and the walk owns when.

## For the orchestrator

- **Feasibility, apart from the ranking**: the rectangle lanes' area rule is
  O(h), so halving the width costs four times the cells, and on steep-weight
  walls subdivision alone ends at `Wall`. A higher-order rule is lane work.
- **A row to re-check**: `a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet`
  is open, but its second done-when (a certified lower bound as the lever)
  reads as met on main since PR 10431. Not verified by a run.
- **Consumers of the area**: `demos/tour` (cutaway asserts
  `area_pad ≤ hole/100` after the fact; projectbox and teapot compare within
  `area_pad`), `demos/wild`, `pncad-py` (`surface_area`, `area_pad`),
  `docs/GUIDE.md`, two examples; none in the viewer. Part 1 changes pncad-py.
- **Not checked**: I ran nothing (shared checkout); the claim consequence on
  steep walls and the costs are read from code and rows. There is no
  `quantity::Area`: claims take volumes as the body's scalar.
