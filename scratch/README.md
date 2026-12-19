# Scratch: the line cut

This directory is a work-in-progress patch for the designers to read, not part of the change.
It comes out before the PR is opened.

`corner-readings-line-cut.diff` applies on top of this branch's head. The walk cuts a cell on a
stored line's bound, at both bounds of a wide one, when the bound lies strictly inside the cell and
the line's edge reaches the cell. It cuts there before it halves.
