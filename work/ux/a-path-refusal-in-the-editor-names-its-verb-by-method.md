---
id: a-path-refusal-in-the-editor-names-its-verb-by-method
kind: issue
title: a path refusal in the profile editor names its verb by its method name, beside a row that says the viewer's phrase
status: closed
opened: 2026-12-13
closed: 2026-12-25
branch: smooth/recourses
priority: P3
cost: M
---

Found by `ux/profile-rows`' sweep for a verb said to a person in code
(the class `the-profile-editor-reads-as-code` fixes in the rows, menu
and the preview's own refusals).

The profile editor's rows and menu now name a verb by the viewer's
phrase (`profile::Verb::phrase`), but a refusal the kernel words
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
the phrase, as `profile::path::words::Order` already does for a step
that cannot follow; or a `told_in`-style door that takes the
verb's wording from the caller.

## More of the class (2026-12-23, `ux/outline-held`)

Not only the read-back. These sentences of `PathError`'s `Tell`
(`crates/profile/src/path.rs`) tell a person to write a method, and reach
the pane, the checks list and a reader's failure alike: the junction and
seam turns at tolerance (`JUNCTION_TURN_LEVER`, `SEAM_TURN_RECOURSE`:
"declare .tangent() in place of the director", ".tangent().line(len) or
.tangent().arc_to(End { p })"), the undeclared
cusp ("`cusp`"), a seam arrival off its direction
("Start.arrives_tangent()"), a continuation off its line
(".turn(delta)/.angle(theta)"), carriers that touch, an arc off a bound
arrival (".angle(θ).to(p).tangent()"), a full turn ("circle(c, r)"), a
seam onto an arc ("fillet_arc(r, Center {…})"), a far-end anchor with no
fillet (".at(p)") and a split circle's count ("circle_split"). The first
is the one met most: a corner written in line with the two before it.

`PathLever` already carries the cusp's lever as data, and
`editor-core/src/eval/failure.rs` spells it for each door. The others need
the same.

## A path sweep's recourse too (2026-12-24, `doors/author-a-sweep`)

Done in PR 10516: the corner of a sweep (`PathSweepRefusal::Corner`), and a
straight side declared to go on along its line that misses it (`line to`
after `continue smoothly`, then one verb), whose recourse named
`line_to` after a turn, where no surface takes it. Both say the menu's
phrases now. Not done: the sentences of the list above. The undeclared
cusp's also spoke to a path of "the loop's authoring origin"; it is now
said of a loop's closing leg alone.

## Closed (2026-12-25, `smooth/recourses`)

Every sentence above says the phrase of the step's row and then the step's
name, on every surface: "continue smoothly (`tangent`)". The read-back says
`step 1's leg, "arc" (`arc_to`), built an arc …`. The kernel composes it, and
no door re-words it, since the name in backticks is what a reader of the
builder or of Python looks up (`crates/profile/src/path/words.rs`, "A step in a
sentence"). `profile::test_support::step_misspellings` reads a sentence
against that, over the crate's levers and over the census of profile refusals
in `editor-core`.
