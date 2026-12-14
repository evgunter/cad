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
