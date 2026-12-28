---
id: two-plane-faces-whose-unshared-edges-leave-a-vertex-ten-degrees-apart-for-100-eps-are-parted-by-no-plane
kind: issue
title: Two plane faces that share a vertex alone, their unshared edges leaving it 10 degrees apart and about 100 eps long, refuse Departure in the cells beside the vertex
status: open
opened: 2026-12-23
priority: P1
cost: H
---


## Finding

`three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order`, one prism moved `100ε`, member order `[2, 1, 3, 0]`, step 1, 11 faces. Seen on `embedgate/merge-main` `eb80d42a8` with the gate's depth at 60, where the body's first refusal (`5v1`/`12v1` at `22v1`) passes.

- **The pair.** `5v1` and `6v3`, sharing `16v1` alone.
- **Their edges there.** `22v1` on `5v1` is `8.8e-8` long and `10v3` on `6v3` is `1.0e-7`. They are two sides of the sliver face `12v1`, 10° apart at `16v1`, and their far ends stand about `1.5e-8` apart by the sine of that angle, 1.5 times the band.
- **The cells.** 5,252 cell pairs end at `no-separator`, the smallest about `1e-9` across, each holding `22v1` on one face and `10v3` on the other and no vertex. Both faces are presented, with no zero.
- **Why nothing signs them (inferred from the exits, not traced further).** A piece with no zero must stand past the band from the separator. Nearly all of each edge is within the band of the other face.

No depth reads it. What the question owes here is in DESIGN `[topology.tiers]`, "An unshared edge that meets what they share": a head and a rest.

## Next

Decide what reads the cells beside a vertex shared alone that do not hold it, where the two faces are within the band of each other. `a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it` is the neighbouring row: its pairs meet, these do not.

## Read 2026-12-28

On main (`7433b5c4e8`) this body builds or escalates typed in every member order at 1e-9, 1e-6 and 1.37e-12, with no `Departure`: PR 10395 frees it. With that PR's reading off, the same four orders refuse again at step 1. The gate does not hold PR 10395 yet, so this row waits for the next merge of main and for nothing else. Close it when the test passes there.
