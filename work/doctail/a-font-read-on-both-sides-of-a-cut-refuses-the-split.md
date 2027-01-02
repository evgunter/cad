---
id: a-font-read-on-both-sides-of-a-cut-refuses-the-split
kind: issue
title: A font read on both sides of a cut refuses the split
status: open
opened: 2027-01-02
priority: P2
cost: E
design: true
---

`split` refuses a variable that is read on both sides of the cut
(`SplitError::UncutVarReference`, `crates/editor-core/src/refactor.rs:4560`),
so that no number is shared in silence by two documents. A font is a
variable too. A document whose sketches share one, which is how a document
keeps one font for all its words, cannot then be split between two of its
texts: the person has to declare the font a second time and point one text
at it first.

The reason for the rule is that a later edit of the number would move one
side and not the other. Nobody edits a font's contents: a font is a file,
known by its hash (`docs/DESIGN.md` `[variables.text]`), and another font
written in the variable is a choice that each document can make for itself.
So perhaps each side takes its own copy of the variable, with its name, and
the two documents name the same file. A text read on both sides stays
refused, since its characters' identities stand in the names on both sides.

To close: a split between two texts that read one font, by a name and by
none, gives two documents that each draw their own text as before.
