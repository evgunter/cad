# What the kernel logs along a missing wall's line

`PROBE=1` makes the reduction, the join and the discards print the operand edges
that they read. `ONLY=1 SHAPES=<file> OUT=<file>` runs one order of a shape through
`crates/editor-core/tests/zz_probe.rs` (`--nocapture`), and `on_line.py <p0> <p1>`
keeps the rows on the line through the two points.
