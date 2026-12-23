# Recipe doors for the surgery verbs (D2–D5)

Ratified (Ev, 2026-08-29; D4 on issue #1205). Why the recipe spells
chamfer, tube and shell as it does. The payloads are `Node`'s
(`crates/editor-core/src/node.rs`).

Two rules decide most of it. **A node kind says which artifact it
makes.** And **a kernel verb becomes a node only once it reports how its
entities were born**, since a node without names breaks every reference
downstream of it.

**D2 — A chamfer is a fillet's twin.** `Node::Chamfer` takes a distance
where `Node::Fillet` takes a radius, and the same frozen selection of
edges. They are two kinds because their one number means two things.

**D3 — Chamfer names reuse the fillet's roles.** A band off a source
edge and a patch off a source vertex are the same shapes under both
verbs, and a `StableName` already carries the node that minted it, which
tells the two apart. New roles would discriminate nothing.

**D4 — A solid tube and a hollow tube are two kinds.** `Node::Tube` and
`Node::HollowTube` have different cross-sections, a disc and an annulus,
so the vocabulary says which where a caller reads it. No `Option` in a
node chooses which artifact it makes: an optional wall would be one item
standing for two artifacts by a mode flag. The kernel's public doors
split the same way, and that they share a private implementation is
implementation. Whether a wall fits its tube is the kernel's question
alone, never pre-checked.

**D5 — A shell names its rims and inner walls through the kernel's birth
record.** `topo::shell` returns a `ShellNaming` beside the body, as
fillet, split and boolean do. `Node::Shell` takes a thickness and a
selection of the faces to open, resolved through the N5 ladder.
