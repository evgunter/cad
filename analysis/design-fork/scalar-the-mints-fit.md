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
