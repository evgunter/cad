---
id: a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12
kind: issue
title: At 1e-12 a rim tangent to its wall at an end refuses beside the node, where rounding over the sine is wider than ε
status: open
opened: 2026-12-23
priority: P0
cost: M
---

Filed by the tangent-end unit (`sectarms/nurbs-cone-arm-3`).

## Where it stands

A rim on a cylinder certifies at 1e-12 at slopes 0.02 and 0.2, and klein wall 3
gets past `59v3`: `φ` on the wall's row is read about the row's own ends
(`ssi/section.rs`), so at a node on the partner it falls to zero as the sine
does. Klein wall 3 then stops at its volume, at the trimmed lane's span
limit, where wall 4 does.

## What still refuses

On the fixture (`rim_rows.rs`) every cone refuses at 1e-12. The cone's
stored row does not meet the cone exactly at the node: `φ` there is about
1e-17 m, and the enclosures of the half-angle's sine and cosine are as wide,
so its sign is not read and its quotient by the vanishing sine is past ε.

Each rung of the ladder also reads the same first window again, which is
most of the refusal's time (PR 9947).

## What would close it

A sign for `φ` at the node where it is not zero, from more digits; or a
claim that does not divide the node's own offset by the sine beside it,
which is a change of C2's claim and is with the designers.
