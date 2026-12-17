---
id: the-eps-inventory-reads-a-pub-crate-test-mount-as-a-cut
kind: issue
title: The ε inventory reads a `#[cfg(test)] pub(crate) mod x;` mount as a cut
status: closed
opened: 2026-12-15
priority: P4
cost: E
closed: 2026-12-17
---


`mesh::all the_eps_inventory_is_pinned` cuts each source file of
`crates/mesh/src` into a production half and a test half at its first
top-level `#[cfg(test)]` line. A `#[cfg(test)]` that mounts another file
is not a cut: `mounts_a_module` (`crates/mesh/tests/all.rs:375`) decides
that. It accepts a next code line that starts `mod ` or `pub mod ` and
ends `;`. Every other visibility is read as a cut: `pub(crate) mod x;`,
`pub(super) mod x;`, `pub(in …) mod x;`.

**Harmless today.** No file in the crate has such a mount followed by
production code. Read as a cut at a file's foot, it cuts nothing that
counts.

**Unsound when production code follows such a mount.** Every line
below the mount would be read as test code, so its ε carriers and reads
would leave the inventory unseen. That is the one direction the row's
docs call unsound ("production code placed after a trailing test
module"). Here it is reached by a mount, which the docs say is never a
cut.

**The fix.** Accept any visibility before `mod`. Pin it with a fixture
line for each form.

## Closed

2026-12-17. The row it was about, `the_eps_inventory_is_pinned`, is deleted
(PR 9505's point 4). Its replacement, `scripts/gates/mesh-eps-reads.sh`,
finds production code the way `atan2-sites.sh` does: it blanks a
`#[cfg(test)] mod NAME { .. }` and drops the file a `#[cfg(test)] mod NAME;`
mounts, whatever the mount's visibility. It has no line cut to misread.
