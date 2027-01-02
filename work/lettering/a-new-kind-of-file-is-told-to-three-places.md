---
id: a-new-kind-of-file-is-told-to-three-places
kind: issue
title: A kind of file added to a document is told to three places that name its files
status: open
opened: 2027-01-02
---

A font is the one file that a document holds. Three places say which
files a document names, and a second kind of file has to be told to each:

- `VarDef::file` (`crates/editor-core/src/var.rs`), from which a save takes
  the files;
- `SavedVar::file` and `SavedVar::with`
  (`crates/editor-core/src/persist/vars.rs`), from which a load gives each
  variable its own;
- `files_named` (`crates/editor-core/src/persist/version.rs`), which reads
  them out of a stored version's bytes, without loading it, by the names
  of the fields that `Var` and `VarDef` are spelled with.

The first two are exhaustive matches, so a new kind does not compile until
it is answered there. The third is not: left out, a stored version that
holds the new kind refuses as `FileMissing`. It reads by hand because the
load's own forms read every stable name of a definition, which a store
that only asks for file names has no use for.

## Done when

The next kind of file, whichever it is, lands with one place that says
which files a document names, and `files_named` reads through it.
