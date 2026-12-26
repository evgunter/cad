---
id: a-name-saved-before-names-passed-on-is-said-to-differ-in-definition
kind: issue
title: a name saved before cuts passed names on refuses with a cause that is false: that a node's definition differs
status: open
opened: 2026-12-25
priority: P3
---

Found in review of PR 10961, which made a cut, a blend and a shell pass on
the names of what they keep. A document saved before it that selects a kept
entity past one holds the name in a wrapper (`From { read, of }` at the
cut) that no table has now. It refuses, and speaks the name in full, and the
cause that it gives is false.

- One wrapper deep: "the recorded reference disagrees with the recipe as it
  stands on the derivation path (Subtract …'s definition differs)". Nothing
  in the recipe differs. This is the total fallback
  (`Diagnosis::cause_not_in_evidence`, `crates/editor-core/src/resolve/mod.rs`),
  which knows a site and no cause.
- Two deep: "an edge it derives from vanished upstream first".

The name inside the wrapper is what the table holds now, and it is not
offered.

**Wanted:** a name whose head is `From { read, of }` at an operation that
continues a body, under the read of that body, says that it is spelled as an
older version spelled it, and offers `of`, its own wrappers taken off
alike. Demonstrated with no prior evaluation, as on a load.

**A part's name saved before an instance marked it** has its own cause since
PR 11250 (`ResolveError::unmarked`), which says that the name does not say
which copy it is on, and offers the marked name. It finds a name of the
instance's own table. A name in an old wrapper, as above, is not found by it.
