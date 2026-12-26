---
id: an-unminted-rimless-band-now-refuses-where-it-meshed
kind: issue
title: the curved lane refuses every unminted rimless band DomainUnread, where it meshed them before the lift read
status: closed
opened: 2026-11-21
closed: 2026-12-24
priority: P3
cost: E
refs: [the-pole-to-pole-band-reads-its-columns-off-the-area-vector-beside-the-lift]
---

Found by PR 7303's review: a contract change, stated so it is not
silent.

Since PR 7303, `mesh::walk` reads a rimless loop's columns (the wrap strip
since PR 7202, every other pole-to-pole band since 7303) off the loop's
stored lift, through `trimmed::face_domain`. A body whose rows were never
minted (built through the Euler doors and not passed through
`topo::mint_pcurves`) therefore refuses `DomainUnread` (a lift gap) on such
a face, where before it meshed or refused another way. Measured over the
mesh and sweep suites, the rimless loops with no lift are the one-seam
sphere (#7202) and the two-coincident-edge slit (#7303), both re-pinned;
the suites' other unminted bodies (the d9 golden corpus, four probe rows)
carry rims, and their walk reads no lift. Every body a public door
finishes is minted, so no finished body moves; the change is to what
`tessellate` answers for an at-rest body assembled by hand, which its
contract does not re-validate.

Stated in the docs where the lane says it (`mesh::walk`'s module docs on
pole-to-pole bands, `TessellateError::DomainUnread`). What closing it
takes: decide whether `tessellate`'s contract should say it requires a
minted body (and the Euler-built fixtures mint before meshing), or
whether the curved lane should mint a rowless loop's lift itself. Either
way this row records the move, and the decision is the contract's.

## Re-read against the tree (2026-12-10)

PR 8613 retired `mesh::walk` and the curved lane. The contract change this row records survives in a wider form. Every non-planar face now has its lift read at the route:
- `tessellate::route_of` calls `trimmed::face_domain`, which calls `Body::face_lift`.
- So any unminted body's curved face refuses `DomainUnread { Gap }`, not only a rimless band. A rimmed face was walked without a lift before 8613.
- `TessellateError::DomainUnread`'s doc states it: "A face with no stored row, on a body whose rows were never completed … refuses here too (`Gap`)".
- PR 8613 made the d9 corpus's unminted witnesses (keyway, oblique_lens, pole_crossing_half_cap, apex_crossing_bowtie) mint first. That is the fixture half of this row's first option.

The decision this row leaves open is still open. `tessellate`'s own contract doc (`tessellate::tessellate`) asks for "a closed solid at rest (tier 2, with tier-3 geometry)" and does not say the body must be minted. The other option, the lane minting a rowless loop's lift itself, is not taken either. The site is `trimmed::face_domain`, read from `tessellate::route_of`. The title's "rimless band" now understates the scope: the change covers every curved face.

## Closed (2026-12-24, tracker clean-up): fixed

The decision it left open is made. `mesh::tessellate` takes `&AtRestBody` (PR 9054), and a finished body stores every loop's lift, so an unminted body cannot be passed in. `trimmed::face_domain` holds the gap as `unreachable!`.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
