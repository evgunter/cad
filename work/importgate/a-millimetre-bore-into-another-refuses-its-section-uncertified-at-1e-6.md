---
id: a-millimetre-bore-into-another-refuses-its-section-uncertified-at-1e-6
kind: issue
title: import: at ε 1e-6 some bores of a few millimetres into another refuse on re-import, their edge's description uncertified
status: open
opened: 2026-12-27
priority: P2
---

Found while drawing cases for PR 11562 (2026-12-27), on its branch.

A block of 4 x 6 x 4 cm, a through bore of radius 5 mm, and a side bore on its
axis at a right angle, of radius `q` from 3 mm to 4.83 mm in steps of 31 µm, each
blind from the axis or right through. Written by us at ε 1e-6 and read back, 9 of
the 121 that the Boolean builds refuse:

> edge #226: its intensional description does not certify [...] intersection:
> edge 16v1's description does not certify

They are `q` = 3.031 and 4.674 mm (both ways), and 4.457, 4.488, 4.519, 4.705 and
4.767 mm (through). None of eight such bodies refused at 1e-9. Not compared with
main, and which check of the certificate fails is not read.
