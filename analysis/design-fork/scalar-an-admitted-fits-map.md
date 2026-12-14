# Design fork: what a row map makes of an admitted fit

SCALAR, row `work/scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own` (P1, H). That row's main question was ruled on `[ev]` PR 9208 (2026-12-14): an admitted fit is `Pcurve::Fitted(T::Admits<…>)`. This fork asks what is left inside it: `T::Admits` has no map, and code derives rows from rows. Protocol `01b2fbcb3f4` (`docs/DESIGN-FORK-PROTOCOL.md`).

The designers read a detached worktree at PR 9209's head `a17dc88fd3`, the admission at derivation that the unit builds on.

## Draw (2026-12-14T01:04:34Z)

- Byte 1: **112**. That is at least 86, so **two designers**.
- Byte 2: **208**, even, so **Opus is A and Fable is B**.
- Designer A: Opus 5.5. Designer B: Fable 5.2. Each is a subagent of the orchestrator session, read-only.

## First reports (recorded before any reconciliation)

Both reports are verbatim in `round-1/A.md` and `round-1/B.md`.

| | answer | one line | confidence | rejected the framing | ratified text |
|---|---|---|---|---|---|
| A | Nothing maps an admitted fit. A row keeps the fit as admitted (a clone, checked again where needed) or fits it again through the door. Anything computed from it (another sheet, another scalar) is a *reading*, held in no `Admits` and never stored. The maker becomes `admit_net`'s return; the public `admit` goes. A reading gets a type: (i) `Pcurve` takes a type parameter for what `Fitted` holds (row / description / reading), leaning over (ii) one type with typed refusals. | A whole-period move puts the net outside the chart's knot rectangle, which the door itself would refuse, so the moved net is not admitted, only read. | likely | in part: "the real question is what type a reading of a fit has", not what map `Admits` needs | y: DL5.3, a sentence after "Only the door…" ("Nothing maps one. … a reading of it … is never stored.") |
| B | A fit gets no general map. Clone for motion, split and re-check; read in place; fit again at another scalar. ONE new door: a *carry* on `Real` (`&T::Admits<C>` plus a closure gives `T::Admits<D>`, gate-listed), used only by the whole-period sheet move, whose result stays `Fitted`. `admit` becomes geom-core-private, and `admit_net` returns the held form. `map_scalar` / `map_affine` / `translate` refuse or skip a fit. | A whole-period move on a closed chart leaves unchanged the curve on the wall the check bounded, so the admission carries. | likely | in part: "one maker" holds in prose only; `admit` is public and evidence-free | y: DL5.3, one sentence ("presented again only by a listed map under which what its check bounded is unchanged") |

**Agreement.**
- Both reject a general map on `Admits`.
- Both clone for rigid motion and split, and fit again at another scalar (copy-out's target fits its own; a dual is owed none).
- Both read at `Interval` without making a row, take `admit` private with `admit_net` as the maker, and change DL5.3 by one sentence.
- Both found the same off-question defect: `map_isometry` → `stretched` → `Corrupt` on a general-lane line image.

**Split.** On the whole-period sheet move (the loop lift, `Deck::apply`), the one production path that moves a fit:
- B carries the admission through a gate-listed carry door.
- A makes the result a reading, never admitted. A argues the moved net lies outside the knot rectangle the check holds an image to.

A also adds a fork B does not address: how a reading is typed ((i) a type parameter, or (ii) typed refusals in one type).

## Reconciliation

- **Round 2** (about 01:25–01:30Z): the reports crossed. A moved to a typed whole-period carry and to typed refusals in one `Pcurve`. B withdrew its carry, made a sheet-moved fit a reading, and took a type parameter.
- **Round 3** (sent about 01:32Z): each was asked what a value held in `Admits` asserts, whether a lifted copy is a new value at all, and whether the open seam P1 changes what is sound today.
  - Both now hold: no carry.
    - A rests this on C4's history: `[ev]` PR 5142 retired "a whole-period renaming of a certified image is the same row and certifies".
    - It also rests on DL5.2: "cannot have the `T` without its check".
  - Still split on how a lift holds a fit:
    - A keeps the moved image, typed as a reading, with three holders.
    - B moves no net at all: the lift holds the admitted row beside its deck element, and readers apply the integer. B wants two holders.
  - The DL5.3 sentence differs only in its lift clause.
- **Round 4** (sent about 01:40Z) asks four questions:
  1. whether a moved `f64` net is a sound reading, given the shift's rounding against the row's band;
  2. whether the convention objection survives a pair typed to hand out only deck-applied reads, and what each reader actually needs;
  3. whether closed-form rows stop being moved too;
  4. whether the remaining difference binds future work or is the unit's build, and whether one DL5.3 sentence holds under both.
- **Round 4.** The two crossed again on the lift's representation.
  - A took the typed pair: the stored row beside its deck element, read through accessors that apply it, with two holders. A's reasons:
    - a moved `f64` net hides an unpaid rounding, and `k` is uncapped;
    - wall reads stay on the placed sheet.
  - B took the moved image as a reading, with three holders. B's reasons:
    - most readers need a whole moved curve;
    - the rounding moves to the reader either way.
  - **Agreed:**
    - no carry;
    - the band does not cover an `f64` shift's rounding;
    - the representation and the holder count are the unit's build, not Ev's;
    - Ev rules on one DL5.3 sentence, which each designer wrote to hold under either representation.
- **Round 5** (sent about 01:46Z). Each designer is asked to:
  - settle by the calls the reader facts their two tables disagree on;
  - say whether each representation can pay the rounding;
  - sign one sentence, deciding "never stored (in a body)" and whether "its allowance is the stored value's" holds at `f64`;
  - give a final representation for the build, or say what would decide it.
- **Round 5** (about 01:46–01:52Z).
  - **Reader facts settled by the calls**, on A's table:
    - `pcurves_rings`, `chart_region::pcurve_entry` and `cover` need points, boxes and closed forms (the last two refuse a fit);
    - `memo` needs identity bytes;
    - whole curves are needed only by `spline_trim`, clearance's `ChartCurve` and `quad_lane`.
  - **Rounding:** both representations can pay it. A withdrew "unpayable", since `lift` and the period bound it.
  - **The sentence:** A wrote one that holds under both, with "never stored in a body", the band plus the computation's rounding, and "only where that scalar certifies". B signed it as written, noting that "there" covers both cases.
  - **Build preferences crossed a third time:** A now takes the moved image as a reading with three holders; B takes the pair behind accessors with two. Both call it the unit's build and reversible. No further round; I rule it at the unit's spec. A names the reading that would reopen it: whether `quad_lane` or the mesher's `General` path evaluates the wall at lifted coordinates unreduced.
- **Ended agreed on everything Ev rules on.** No carry, and one DL5.3 sentence, signed by both.
