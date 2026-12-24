---
id: exact-structure-reads-answer-not-exact-over-a-box
kind: issue
title: Exact-structure reads answer 'not exact' over a box where the expression is an identity
status: closed
opened: 2026-12-06
closed: 2026-12-24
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

## Closed (2026-12-24, tracker clean-up): merged into `a-lifted-copy-reads-exact-structure-on-the-value-channel-in-three-lanes`

This row names the class and that row lists its sites. The readers named here are carried there.
