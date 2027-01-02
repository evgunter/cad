---
id: the-rest-of-a-long-ellipse-refuses-where-one-bit-of-its-parameter-is-a-tenth-of-the-band
kind: issue
title: The rest of an ellipse of half-axis a million refuses Floor, where one bit of its parameter is a twentieth to a quarter of ε long
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## Finding

A unit drum cut by a plane nearly along its axis has an ellipse of half-axis
`1/n_z`. At ε 1e-9, eight cut pieces (four poses, both sides) of `sweep`'s `section_end_poses`
(`AXIAL`) at `n_z` 1e-6 and 3e-6 refuse the drum's end against its wall `Floor`, 14
pairs of an end and a wall. The search is the `Run` of the ellipse's `Rest`, not its
head: neither the piece nor the cell halves, and the bracket is neither past the
band nor within it.

The ellipse runs the drum's whole height in 1e-6 to 4e-6 of its parameter. One bit
of the parameter there is 0.7e-10 to 2.5e-10 m of the curve, so a piece that does not
halve is still up to a quarter of ε long. At ε 1.37e-12 twelve pairs refuse the
same way, at half-axes 3,333 and 10,000, where a bit is 2e-13 to 7e-13 m.

Read off the poses and the parameters. Which piece stops, and by how much it
straddles the band, is not traced. The other pairs of that suite are embedded
(`the-bigger-side-of-a-drum-cut-a-hair-off-its-wall-refuses-at-the-head-of-the-ellipse`).

## Fix

Not known. A piece that no longer halves could be read about its middle in the
arc's own turn (`Arc::phase`), which has the bits that the whole angle spends on its
size. Or the refusal is the right answer, and what is owed is a row that pins it.
