---
id: the-villarceau-identity-certificate-becomes-the-poses-conic-torus-lies-rung
kind: issue
title: The Villarceau identity certificate becomes the pose's conic × torus Lies rung
status: closed
opened: 2026-11-26
priority: P2
refs: [a-villarceau-circle-lying-on-a-torus-is-unsettled]
closed: 2026-12-02
---


Filed by GERM U4c (PR 7818), the one D3 residue it leaves in `slit`.

## What

`slit::conic_or_line_on` reads whether an edge's carrier lies on a face's
surface by the curve × face pose (`geom_brep::curve_face::pose`) for every
built analytic pair, except one arm: a conic against a torus that the pose
refuses `NotLies` in band (`curve_face_pose_not_lies`). There `slit` keeps
the sampled identity certificate it read every conic × curved pair with
before U4c: nine points over the conic's turn through
`geom_brep::variety`, then the Lebesgue bound between them
(`slit::villarceau_certificate`, `crates/topo/src/boolean/slit.rs`). It is
a second reading of `Lies` (D3, "one reading per question"), and it
stands because the pose has no rung that reads a Villarceau circle, or any
conic of a torus's own but a parallel or a meridian, lying on the torus.

U4c's rows show the residue carries real answers. Under the pose alone:

- the Villarceau circle of the ring torus `(3, 1)` and of a fat torus read
  **on** today and would escalate
  (`torus_rows::a_torus_conic_reads_on_it_and_a_near_miss_does_not`,
  `a_villarceau_circle_on_a_fat_torus_reads_on_it`);
- a near miss on a fat torus reads **unread** today and would escalate
  (`a_near_miss_on_a_fat_torus_does_not_read_on_it`).

The mutant that drops the certificate arm reds all three.

## Owed

The certificate moves into the pose as the conic × torus arm's `Lies`
rung: the nine samples and the bound decided in the pose, with a bound
beyond the band answered as a `Meter` refusal, so the near miss stays
unread. `slit`'s certificate arm then goes, and `slit` reads the pose
alone. This changes what `cross` answers for a conic lying on a torus
for every reader (the curved lane reads a Villarceau edge `LiesOn` where
it now refuses), so the curved lane's rows for a conic against a torus
are re-read with it. It closes or subsumes
`a-villarceau-circle-lying-on-a-torus-is-unsettled`.

## Closed

2026-12-02, by SPLICE's `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` (branch `splice/pose-lies-reads-limb2`, merged with main at `cff2be1fe6`). The pose's `Lies` is the within-band reader's (`crates/geom-brep/src/within_band.rs`), which reads a Villarceau circle on its torus, and the pose's `NotLies` rung is gone. So `slit::conic_or_line_on` reads a conic on a torus by the pose alone, as on every other curved quadric, and `villarceau_certificate`, `torus_between` and `LEBESGUE_NINE` go with the arm (`crates/topo/src/boolean/slit.rs`). Measured at ε 1e-9, 1e-6 and 1e-12:

- `torus_rows::a_torus_conic_reads_on_it_and_a_near_miss_does_not` and `a_villarceau_circle_on_a_fat_torus_reads_on_it` read as before, now from the reader.
- `a_near_miss_on_a_fat_torus_does_not_read_on_it` no longer reads unread: the reader's enclosure reads the miss between the samples, `9.29e-9`, inside the band `(1e-9, 1e-8)`, and the reading escalates with that margin (`ssi_hull_value`). This is not the `Meter` refusal the row above proposed: the reader measured the miss and found it in band, where the sampled certificate could only leave it unread.
