---
id: a-path-refusal-in-the-editor-names-its-verb-by-method
kind: issue
title: a path refusal in the profile editor names its verb by its method name, beside a row that says the viewer's phrase
status: open
opened: 2026-12-13
priority: P3
cost: M
---

Found by `ux/profile-rows`' sweep for a verb said to a person in code
(the class `the-profile-editor-reads-as-code` fixes in the rows, menu
and the preview's own refusals).

The profile editor's rows and menu now name a verb by the viewer's
phrase (`viewer::sketch::verb_phrase`), but a refusal the kernel words
itself and the preview shows whole still spells the method:
`crates/profile/src/path.rs`, the arc read-back sentence
(`"{piece} ({verb}) built an arc {miss} off {what} {at}"`, and its
branch twin `"{piece} ({verb}) was authored as {sense} …"`), reaches
the editor through `PreviewError::Path` / `told_in` and reads e.g.
"step 1's arc (arc_to) built an arc …" under a row that says "arc".
The kernel is right to speak method names to API readers (Ev on
PR 8950); the viewer has no seam to re-word the verb inside a sentence
it did not compose.

What a fix needs: the refusal carrying the verb as a value (it already
holds the step), and the editor composing the clause with
`verb_phrase`, as `PreviewError::Transition`'s `Display` already does
for the lattice refusal; or a `told_in`-style door that takes the
verb's wording from the caller.

