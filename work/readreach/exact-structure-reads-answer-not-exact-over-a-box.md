---
id: exact-structure-reads-answer-not-exact-over-a-box
kind: issue
title: Exact-structure reads answer 'not exact' over a box where the expression is an identity
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom, B-topo).

`is_exact_zero`, `stated_point` (always `None` at `Sym`), bit
equality, `wrap_band` and `PatchClass::of` answer "not exact" over a
box where the value's expression is an identity. Conservative: such a
read refuses or takes the general path, and is never wrong.
`work/decide/is-exact-zero-reads-…` and
`a-lifted-copy-reads-exact-structure-…` are instances; this row is
the class, taken through the read door's zero where a leaf pays for
the general path.

Signed: (BOXFINISH orchestrator)

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
