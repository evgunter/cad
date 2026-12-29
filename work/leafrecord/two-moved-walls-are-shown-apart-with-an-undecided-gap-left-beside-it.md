---
id: two-moved-walls-are-shown-apart-with-an-undecided-gap-left-beside-it
kind: issue
title: Two moved walls shown apart along one axis leave the axes tried before it undecided beside that, so a shell or a draft over a box is refused
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`shell::boxes_apart` (`crates/topo/src/shell.rs`) asks whether two walls' boxes are apart on
some axis: six gaps joined by `||`, each decided on the record
(`ShellRead::MovedWallsApart`). Any one of them is a proof. Over a box, a gap left undecided
stays on the node beside a later one that shows the walls apart, and beside `walls_cross`,
which reads the pair whole where none does. So a shell (`moved_walls_cross`) or a draft
(`draft::faces_stand_apart`) whose walls are apart at every member can refuse the box.

It is the shape that PR 11902 cures for a face pair, whose `separating::any_parts` is the door for
it. Read, not run: no document is known to reach it. Done when a row poses two walls
undecided along x and apart along y over a box, red first, and green with one answer.

`edges_apart::Reach::apart` has the same shape and not the fault: its caller reads it
off the record (`Wanting::reading`), and a pair not shown apart there is read against each other.
