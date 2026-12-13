# Design fork: what admits the pcurve mint's fit, and what reads it before

SCALAR, row `work/scalar/the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t`.
The lane stopped on it on 2026-12-13 (branch `scalar/the-fitted-chart-image-enters-at-its-door`,
head `9272aaa495`). Protocol `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`; a shallow
checkout shows the graft `5b24fb5b13`, whose text is identical).

## Draw (2026-12-13T21:45:26Z)

- Byte 1: **250**. That is at least 86, so **two designers**.
- Byte 2: **14**, even, so **Opus is A and Fable is B**.
- Designer A: Opus 5.5. Designer B: Fable 5.2. Each is a subagent of the orchestrator session, read-only.

## First reports (recorded before any reconciliation)

| | answer | one line | confidence | rejected the framing | ratified text |
|---|---|---|---|---|---|
| A | Admit the fit where it is derived: the lane fits and admits in one call, and the walk gets `ChartImage::Certified`. No new type. | C4 already orders rows before the loop; a row's check reads that row alone, so nothing needs the fit before its check. | likely | in part: corrected four premises (periods, joint room, winding read unreached, the stated route) | none; retiring `Pcurve::Fitted` is U2's question, a separate `[ev]` |
| B | The same admission at derivation, plus an admitted fit as its own variant (`Pcurve::Fitted` holds `T::Admits<…>`; `General` holds only stated nets). | `General` means two things (stated data, a proposal), so no reader can apply DL5.2's "nothing beyond what its check bounded". | likely | yes: "ordering is the smaller half" | `docs/PCURVE-UNIFY-DESIGN.md` U2 (ratified on PR #514), and the `Pcurve` docs' OQ4 prose |

**Agreement:** both put the admission in the same place. They split on whether the admitted fit gets a variant of its own, which is B's addition and touches U2.

## Round 2 (2026-12-13, about 21:57Z–22:02Z)

Each designer was resumed and shown the other's first report, by label, from a path outside `analysis/`. Each was asked what moved it, whose argument answers whose, and for its final state now.

- **B moved on scope.** For this unit: admission at derivation, with no new type. The variant split goes to Ev as a later `[ev]` on U2, and B leans yes.
  - B withdrew one of its reasons, the unwritable unadmitted fit, which the gate already gives.
  - B kept two: a reader cannot tell a proposal from stated data, and a dual holds no fit only because of the call path, not by type.
- **A moved on substance.** "No new type is needed" was wrong: ratified DL5.3 already requires the proposal's variant to hold `Real::Admits`. A adopts B's final state, split in two: admission in this unit, and the variant as an `[ev]` on U2, opened now.

**Outcome: agreement.** This unit admits the fit at derivation (the lane's one fit-and-admit call; `ChartImage::Certified`; `iso_schedule` returns `ChartImage`). Both recommend, at "likely", that an admitted fit be its own variant (`Fitted(T::Admits<…>)`, with `General` for stated nets only). That changes U2 (Ev, PR #514), so it goes to Ev as an `[ev]` PR. Its work is a later unit.

Tokens to date, as the harness reports them: A 302,001; B 166,989.
