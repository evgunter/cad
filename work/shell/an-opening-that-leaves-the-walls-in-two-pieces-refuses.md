---
id: an-opening-that-leaves-the-walls-in-two-pieces-refuses
kind: issue
title: Opening a box at four faces round it refuses, since what is left is two plates
status: open
opened: 2026-12-30
priority: P2
cost: M
---

## What

A box opened at its four sides leaves its top and its bottom, two plates one
wall thick that stand apart. The opening refuses with "removing the designated
faces splits a shell's boundary into 2 pieces, which would not make one thin
solid" (`OpenFacesDisconnect`). The shape is defined, and is one body of two
solids. The three choices of four faces of a box that leave opposite ones are so,
and 869 of 5,912 random openings of bars with a re-entrant corner.

## What it takes

`joined` (`crates/topo/src/shell.rs`) counts the pieces once every rim is cut, so
the surgery gets through on these bodies, and the check alone refuses. Whether
what it leaves is right was not read. The pieces have to be parted into a shell and a
solid each, and what reads the result has to be asked whether it takes a shell to
give one solid for each shell that is opened: `ShellNaming::thickened` has one
row for each, the names of the bodies come from it, and a document's connectedness
check speaks for a cut that leaves two pieces.

Whether a caller who leaves two plates is told so is a question of its own: a
boss that would float is refused by the same words, and there it is most often a
mistake.
