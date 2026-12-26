---
id: the-fillet-junction-boxes-refuse-tangent-contact-not-one-sign-at-shared-edges-on-main
kind: issue
title: The fillet junction boxes refuse TangentContact NotOneSign at shared edges on main, where the 12-20 reading had every at-rest and turned ask Embedded
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main, the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it, the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band]
---

## Finding

Filed by EMBEDCORNER lane `line-arc-tangent` (2026-12-26), from its step-1 measurement. Not traced.

- **Instrument:** main `2c82a2e543b` with EMBEDWALK's gate-log instrument cherry-picked, on the MEASUREMENT ONLY branches `embedcorner/line-arc-tangent-measure` and `…-measure-least` (head `e16b2255445`), hosted `probe.yml`, f64. Runs 51923193800 (ε 1e-9) and 51923195664 (least ε) read the same.
- **What it reads:** in `sweep`'s `a_box_along_a_fillets_line_arc_junction`, asks refuse `TangentContact { shared: Edge(..), radius: inf, failed: NotOneSign }`:

| test | asks | pairs, shared edge (asks each) |
|---|---:|---|
| `a_box_along_the_junction_at_rest` | 6 of 352 | `7v3/12v5` at `22v5`, `5v1/11v3` at `17v3`, `8v3/12v5` at `22v3` (2) |
| `a_box_along_the_junction_turned` | 6 of 352 | the same three (2) |
| `a_box_along_an_inflection_ruling` | 20 of 454 | `5v1/11v5` at `17v3` and at `18v3`, `6v3/12v3` at `22v3`, `8v3/10v3` at `20v5`, `8v3/12v3` at `24v5` (4) |

- **Against the 12-20 reading:** on main `b7d49949f8` the same instrument read `at_rest` and `turned` 352/352 `Embedded`, and the inflection ruling 434 `Embedded` and 20 `Uncertified Departure` at a vertex (`work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`, "The re-run this row asks for"). So these refusals came in between `b7d49949f8` and `2c82a2e543b`. PR 10220, which asks the rest of an edge after a pair is parted, landed in that window. It is a suspect only: nothing here bisects.
- **Not a crossing:** each refusal comes back within 0.02 s to 0.14 s, and all three tests stay `SOUND` on every op. A refusal on a valid body is still owed an answer.
- **Not this lane's:** the lane's own change, which reads an edge into a face's corner at a vertex shared alone, leaves these 26 asks as they are. It moves only the 20 `Uncertified Departure` asks at the vertices `24v1` and `25v1` (all of them now `Embedded`; runs 51926498920 and 51926500836 on `embedcorner/line-arc-tangent-measure2` and `…-measure2-least`).

## Next

A trace: say which arm asks the contact at each shared edge (each one is a tangent edge of the box face against `A`'s wall or the fillet's arc), why the relative curvature there is not one sign (`radius: inf` reads as a zero relative curvature), and which PR brought it in.
