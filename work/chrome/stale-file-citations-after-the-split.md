---
id: stale-file-citations-after-the-split
kind: issue
title: 24 open files cite app.rs:NNNN or session.rs:NNNN for code the split moved, five of them wrong about the file
status: closed
opened: 2026-09-04
closed: 2026-12-24
priority: P4
cost: E
---


The 1c split moved most of `app.rs` and `session.rs` into thirteen new
modules. **24 open `.md` files across five programs and `docs/` cite
`app.rs:NNNN` or `session.rs:NNNN`** for code that has moved, most of
them past the new files' last line (`app.rs` is 1,752 lines and
`session.rs` 1,500; citations run to `app.rs:5384` and
`session.rs:3030`).

A number that no longer resolves is cheap to re-find. The costly ones
are where **the CLAIM, not just the number, went stale** — the
sentence names the wrong file:

| File | What is now wrong |
|---|---|
| `crates/editor-core/IDENTITY.md` (was `docs/DOCM-IDENTITY-DESIGN.md:112`) | cited `session.rs:3030` and `:2321` past the file's last line; both doors are still in `session.rs`, but the probe the second one is about is now split with `session/probe.rs`, so the subject is in two files and the citation named neither. Discharged at DOCM's exit: the page names both doors and carries no line numbers |
| `docs/BOOL-10-SPEC.md:62,159` | names "`app.rs`'s tool palette" as the viewer's arm for the verb; `PathVerb` and its `ALL` table are in `forms.rs`, and what draws them is in `widgets.rs` and `pane/create.rs` |
| `work/code-quality/viewer-pathverb-all-hand-written-seventeen.md:19` | "`app.rs:514` declares `enum PathVerb`" — it is `forms.rs` now |
| `work/chrome/viewer-const-all-tables-have-no-exhaustiveness-guard.md:14` | the three `const ALL` tables cited in `app.rs` are in `forms.rs` |
| `work/chrome/app-rs-doc-comment-merge-scars.md:19` | scar #1 is `tip_mark`, which moved to `sketch.rs`; #2 (`perform_batch`) is still in `app.rs` at a new line |

## Why no gate caught it

`scripts/doc-gate.sh` fails only on rustdoc's **bracketed** intra-doc
links, and only inside Rust doc comments. Every citation above is an
unbracketed code span in a Markdown file, which rustdoc never sees.
That is why the gate is green over two dozen stale references, and it
is the same hole as `boundary-rule-has-no-mechanical-check`: the
prose is checked by readers only.

## Disposition

**Only `work/view/*` is this program's to fix**, and its own
citations are corrected as they are touched. The rest —
`work/chrome/*`, `work/code-quality/*`, `work/docm/*`, `work/fix/*`
and both files under `docs/` — belong to other programs; they are
announced, not edited (`docs/prompts/implementer-discipline.md` §6).
The right owner of the general case is probably whoever takes the
guard above: a citation of the form `<file>.rs:<line>` is as
mechanically checkable as a `use` block, and nothing checks either.

## VIEW's half, paid (VIEW orchestrator, 2026-09-04)

Five files in `work/view/` carried pre-split citations. All are
re-pointed against the tree at `d799235e`, each with a note saying a
re-point happened so a reader who remembers the old numbers can tell
one from a claim change:

| File | Was | Now |
|---|---|---|
| `opoutcome-superseded-has-no-production-reader.md` | `session.rs:1469`, `app.rs:1745`, `session.rs:2700`, `:3081` | `session/op.rs:633` and `:646`, `app.rs:800`, `session.rs:1056` and `:1418` |
| `revolve-tool-unreachable-no-axisinplane-form.md` | `session.rs:2867`, `session.rs:425`, `app.rs:742` | `session.rs:1196`/`:1200` and `seats.rs:161`, `session/refuse.rs:61`/`:65`, `forms.rs:52` and `pane/create.rs:355-364` |
| `save-is-not-gesture-guarded.md` | `session.rs:2712`, `:2750` | `session.rs:1070`, `:1105` — **and see below** |
| `two-gestures-can-be-in-flight-together.md` | `session.rs:1558` | `session.rs:153` |
| `blamed-mates-lost-its-exhaustive-arm.md` | `app.rs:2880` | nothing: there is no `MateFault` in `app.rs` at all now |

### The one that was not a re-point, which is this item's whole point

`save-is-not-gesture-guarded.md` describes 23 `if self.gesture.is_some()`
guards at 23 call sites and reasons from `open` carrying one where
`save` does not. **VIEW-1b deleted that mechanism**: the rule is one
exhaustive table (`crates/viewer/src/session/op.rs:586`) checked once
in `perform`, and two `is_some()` reads survive in `session.rs`,
neither a dispatch guard. Correcting the two numbers would have left a
file whose citations resolve and whose sentences are false — **more
dangerous than the broken numbers**, because a resolving citation
reads as checked.

That is the costly case this item was filed on, found in this
program's own directory, while paying the cheap half. It is evidence
for the item's closing argument: a `<file>.rs:<line>` citation is as
mechanically checkable as a `use` block and nothing checks either —
but a machine that only resolved the numbers would have passed this
file, so the guard the general case wants is weaker than the reading
that found this.

### Announced, not edited

The rest is other programs' (`docs/prompts/implementer-discipline.md`
§6). Named here so the announce is a list and not a sentence:
`crates/editor-core/IDENTITY.md`, discharged at DOCM's exit (DOCM),
`docs/BOOL-10-SPEC.md:62,159` (S-BOOL),
`work/code-quality/viewer-pathverb-all-hand-written-seventeen.md:19`,
`work/chrome/viewer-const-all-tables-have-no-exhaustiveness-guard.md:14`
and `work/chrome/app-rs-doc-comment-merge-scars.md:19` (CHROME), plus
the remainder of the 24 across `work/docm/` and `work/fix/`.

**What stays open here** is the general case only: whether a citation
gate exists, and if it does, that resolving a number is not the same
as checking a claim.

## The class has a second member, and this one is not about file paths (#2026, 2026-09-06)

Found by #2026's style review. **Closing one item falsified a premise
cited as live in seven sibling files**, and none of them names a path
or a line number — so the "re-point the citation" half of this item
does not reach them and the "check the claim" half is the whole of it.

The premise: `status-line-writers-bypass-the-ranking` is an open census
of writers that reach the status line outside `frame::frame_status`'s
ranking, and the count is nineteen or twenty. It closed at #2026 with
the census re-derived to **eighteen** — the membership test had been
wrong all four times it was counted — and seventeen of those routed
through the ranking.

| File | What it said | Disposition |
|---|---|---|
| `work/view/plan.md:75` | the sweep is residue of #1849 and "open", "(19 sites)" | corrected |
| `work/view/plan.md:170` | the three forks gate a sweep that is still to run | corrected |
| `work/view/news-and-standing-facts-are-orthogonal-axes.md:38,45,148` | "nineteen writers", "the twenty-writer sweep", "has nothing to sort by" | corrected (item is `review`, not closed) |
| `work/view/one-line-one-subject-loses-a-mixed-frames-expiry.md:27` | "from that unit onward" — future tense about a landed unit | corrected, and the heading above it (`Why it is not reachable yet`) with it |
| `work/view/four-badges-five-spellings.md:65-68,132` | "sorts nineteen writers", "Four of the nineteen are standing facts" | **left as written** — the item is closed |
| `work/view/camera-fold-clears-status-line.md:157-161` | "The nineteen remaining direct writers" under *What did not land* | **left as written** — the item is closed |
| `work/view/unindexed-refusal-is-an-outcome-not-a-read.md:61,115` | "the twenty-writer sweep" | **left as written** — the item is closed |
| `work/view/log.md:1362-1363` | "all three are inputs to the same nineteen-site sweep" | **left as written** — the log is append-only; a new entry carries the correction |

### What the split between those two columns is, since it is the interesting part

A **closed** item is a record of what was believed and done at a
moment; editing it to agree with a later tree destroys the only thing
it is for. A **live** item is a claim about the tree as it stands, and
one that has gone false is read as checked. So the rule this program
applies, and which is worth stating here because this item is where the
class lives: **correct live rows, never closed ones, and append to the
log rather than rewriting it.** The cost is that a reader grepping for
"nineteen writers" finds four hits that are all historical and nothing
marks them so at the grep — which is the same hole as the numeric
citations above, one level up. A machine that resolved `file:line`
citations would not have caught any of these eight.

### Why no gate caught it either

`scripts/work.py lint` resolves *ids*, so it knew perfectly well that
`status-line-writers-bypass-the-ranking` had gone `closed` — and every
one of the eight files above still parsed, because none of them makes
the claim in a field. The claim is in prose, and the prose is what went
stale. That is this item's closing argument arriving a second time from
a different direction: resolving a reference is not checking a claim,
and here the reference resolved perfectly.


## A third member: the `pick.rs` split (2026-09-06)

`pick.rs` split at its layer boundary — the index and every query over
it into `pickindex.rs`, the policy staying — and `Generation` left
`evalseam.rs` for `generation.rs`. Every `crates/viewer/src/pick.rs:NNNN`
citation in the tracker is therefore either in the wrong file or at the
wrong line, on the same mechanics as the 1c split above: the numbers
below `:2212` moved to another file entirely and everything above it
shifted by 2,167.

**VIEW's half, paid in the same PR**, corrected against the tree at the
split's own commit. The first five were found by the file-and-line
sweep; the last two were **missed by it and found by the style review**
(`pick-split-sweep-missed-two-live-view-rows`), which is the part of
this entry worth reading:

| File | Was | Now |
|---|---|---|
| `adjacent-same-typed-arguments-are-the-same-swap.md:55` | `pick.rs:408`/`445` | `pickindex.rs:405`/`442` |
| `ui-thread-work-after-the-index-seam.md:31` | `pick.rs:932` | `pickindex.rs:928` |
| `outstanding-and-progress-are-two-three-state-enums-one-hop-apart.md:49` | `pick.rs:2525` | `pick.rs:359` (same file — `PickCache` stayed) |
| `new-document-owes-the-reframe-open-gets.md:54` | `pick.rs:2270-2288` | `pick.rs:103-121` (same file) |
| `pick-priority-filter-vocabulary.md:17` | `viewer::pick::EDGE_PICK_RADIUS_PX` | `viewer::pickindex::EDGE_PICK_RADIUS_PX` |
| `focus-marking-is-per-node-not-per-segment.md:15,21,26,54` | `pick::focus` x3 and *"Viewer ground (`crates/viewer/src/pick.rs`)"* | `pickindex::focus`, `pickindex.rs:2076` — the item's whole subject moved |
| `the-picture-key-never-became-a-type.md:18` | *"in `pick.rs` and `evalseam.rs`"* — a two-file list | a three-file list; `PickIndex::current_for` is `pickindex.rs:756` |

Closed VIEW rows citing the old paths — `pick-and-parts-name-the-session
-driver`, `pick-index-built-on-ui-thread`, `unindexed-refusal-is-an-
outcome-not-a-read` — are **left as written**, under the rule this item
already states: a closed row is a record of what was believed at a
moment.

### Announced, not edited

Other programs' (`docs/prompts/implementer-discipline.md` §6):
`work/vgeom/mispaired-ids-exempts-the-empty-window.md:32` (the unit
tests it names moved with the structure, into `pickindex.rs`),
`work/chrome/pickindex-per-part-window-twins.md:18,40` (`pick.rs` named
twice as the file the seven twins live in — they are `pickindex.rs`'s
now, and the item's own id already reads as if it knew),
`work/chrome/edge-cost-claims-name-a-search-that-is-gone.md:13,19`
(`pick.rs:1979-1983` and `pick.rs:600-607`, both now `pickindex.rs`),
`work/chrome/viewer-first-light-on-real-hardware.md:110`
(`pick::PickIndex`), and
`work/code-quality/run-on-whitespace-in-message-literals.md:9,23`
(`crates/viewer/src/pick.rs:1771`, now `pickindex.rs:1774`), and —
found only by the re-sweep, not by the first pass —
`work/fix/error-types-with-no-display-class.md:73,87`, which names
`crates/viewer/src/pick.rs` as the home of `PickError`'s missing
`Display` (it is `pickindex.rs:1784`) and cites `pick.rs:676` for a
comment about `HitTestError` that the line number had already outrun
before this split.

### What this member adds to the item's argument

**The first draft of this section got it wrong, and the correction is
the contribution.** It read: *"this split produced no rows where the
claim went stale, only numbers, because a move that changes no
behaviour cannot falsify a sentence about behaviour."* The premise is
true. The conclusion does not follow, and the style review of #2079
produced three counterexamples
(`a-pure-move-falsifies-sentences-about-structure`):

- `crates/viewer/README.md:323` — the `session::op` row named `pick` as
  a `SessionOp` reader. Zero hits in `pick.rs` after the split; seven
  in `pickindex.rs`, which the row did not name. In a file this unit
  re-read and corrected two other rows of;
- `the-picture-key-never-became-a-type.md:18` — a two-file list that
  is a three-file list;
- `focus-marking-is-per-node-not-per-segment.md:54` — a *"Viewer
  ground"* naming the wrong file.

**A tracker is not mostly sentences about behaviour.** It is mostly
sentences about where things are and what names what, and those are
exactly what a pure move falsifies. So the durable statement is:

> A behaviour-preserving move cannot falsify a sentence about
> behaviour, and reliably falsifies one about STRUCTURE — which is the
> half a behaviour-preserving unit is least primed to look for, because
> its whole discipline is aimed at the other one.

That also relocates this item's two halves. They do not come apart on
"numbers versus claims"; they come apart on **what a machine can
reach**. A `<file>.rs:<line>` gate would have resolved every numeric
citation in this member and caught none of the three above — the README
row least of all, since it names a module in prose and cites nothing.

### And the sweep's stated blind spot was not the one that bit

#2079 disclosed its pattern and named its blind spot as *"a citation
that names neither a path nor a moved symbol"*. Both missed rows name
one: `pick::focus` and `crates/viewer/src/pick.rs` are inside the
pattern. What actually happened has two causes, and the second is the
one to carry:

1. the first pass's `grep` over `work/view/*.md` was **malformed** —
   an unescaped `|` in the shell, which printed `command not found`
   above output that was read as a result. A grep that could not run
   reads exactly like a grep that found nothing;
2. even with it running, the **disposition** step only acted on the
   `pick.rs:NNNN` shape. Bare paths and `module::symbol` citations
   matched and were not carried through.

So the honest blind spot is not a pattern gap: **the pattern was
right and the reading of it was not.** The re-sweep that found the
third announced row above ran three separate greps — `pick::`-any-symbol,
bare `crates/viewer/src/pick.rs`, and each moved type name — and
checked each hit's item status before deciding. What it still cannot
reach is a row that names the module in prose without a path or a
symbol, which is precisely the `session::op` README row's shape.

## Three classes the line-number sweep cannot fix, from #2103's fix pass

#2103's fix pass re-derived every `<file>.rs:<line>` citation in
`work/view/`'s open items into the five files that PR changed:
**25 citations corrected across 12 items, and 20 of the 25 were
already wrong at the merge base** — `frame.rs:1440` was `:1537` and
`frame.rs:1652` was `:1784`, both off by roughly eighty lines. So the
general case this row names is not a residue of one split; it is the
tracker's steady state between sweeps, and a sweep that runs only when
a PR moves code will always find more than that PR moved.

The same pass hit three citations it could not repair, and each is a
different reason:

**1. A citation whose SUBJECT is gone, not moved.**
`work/view/cursor-projection-is-f32-in-a-module-whose-matrices-are-f64.md:16`
cites `camera.rs:878-881` for a quoted passage — *"the matrix it
transforms is the one `Camera::view_projection` produces…"* — that
exists nowhere in the repository, at `e42cb5e46` or at head, checked
over `crates/` and `docs/` at both. Re-deriving it needs a judgement
about what the author meant, and guessing is #2083's defect in the
other direction: a citation repaired to point somewhere plausible is
worse than one visibly broken.

**2. A citation into a file the sweeping PR did not touch.**
`work/view/free-move-drag-dissolved-by-open.md:18` cites
`session.rs:1319` for `clear_for_new_document`, which is at
`session.rs:1583`. Nothing was wrong with the sweep — `session.rs` was
simply outside its five files. **A citation sweep scoped to a PR's own
diff cannot converge**, because the rows it leaves are the ones no
future PR has a reason to look at either.

**3. Text that is not a citation at all.**
`work/view/vocabulary-macro-bodies-are-outside-rustfmt.md:27` embeds a
pasted `cargo fmt` diff header (`Diff in crates/viewer/src/blend.rs:173:`).
It is a captured tool transcript recording what the tool said at the
time, and repointing it would fabricate output. A sweep that matches on
`<file>.rs:<line>` cannot tell this shape from a citation, so it must
be able to leave one alone — which means the sweep needs a disposition
step and not only a matcher.

Class 3 is the one that constrains the fix: any mechanical repointer
built for this row will match transcripts, and a repointer that edits
them is worse than no repointer.

## The general case is not this row's, and is sized elsewhere

`work/code-quality/doc-line-citations-rot-silently` (opened 2026-08-31,
from SEAT-1's dual review) already owns the tree-wide class: any doc
outside `docs/DESIGN.md` citing code by line number. It also already
proposes the repair this row's sweeps kept arriving at independently —
a symbol-anchored form where the line number adds nothing — and the
disposition rule that keeps a sweep off narrative entries, whose
staleness is ordinary history.

So **what stays here is the split residue this row is named for**; the
general case belongs there. `work/issues/tracker-file-line-citations-measured`
hands that row the sizing this program's three sweeps produced (1,508
citations in open rows, 96% already naming their subject beside the
number), routed rather than written across the fence.

And the urgency is lower than the sweeps made it look: a drifted line
number is recovered with `git blame` on the citing file, which gives
the hash the citation was true at (Ev, 2026-09-09). The cost is a
lookup, not a wrong answer.

## Two rows found wrong and deliberately left as written (#2272, 2026-09-09)

#2272 enumerated every `app.rs:NNN` citation in `work/view/` and read
each at its base line (`1d29a8eeb`). Two OPEN rows were wrong for
reasons the sweep could not repair, and both are recorded here rather
than repointed — **not because a sweep may leave a row it found, but
because these two are the shapes this item already says a repointer
must be able to leave alone.**

| File | What it cites | What is actually there | Disposition |
|---|---|---|---|
| `free-move-drag-dissolved-by-open.md:53-55` | as it read at `1d29a8eeb`: *"`frame::supersession_notice` already renders it, `app.rs:785`"* — the symbol half now reads `frame::Withdrawal::superseded`; the quote is kept at its date rather than rewritten, so the finding stays readable | **the symbol is gone, and this row said it had never existed.** `frame::supersession_notice` was a real `pub fn` in `frame.rs` from `6877a40ff` (where it is `frame.rs:232`) until `4db112ada` — #1957, the badge PR, which replaced it and `dropped_hide_notice` with the `Withdrawal` vocabulary and left every prose mention of both behind. So this is **class 1, a subject that is gone**, not a subject that was never there. `app.rs:785` at `1d29a8eeb` was `match index.scene_focused(…)` inside `sync_scene`; at #2272's head it is `let Some(index) = self.picks.index() else {`. The real renderer is `frame::Withdrawal::superseded` through `Withdrawal::notice` | **symbol repaired, line left as written** (`doc-comments-name-symbols-that-do-not-exist`). Naming a dead symbol is repairable without guessing — #1957's own replacement names the successor — so the symbol half is corrected here to `frame::Withdrawal::superseded`. `app.rs:785` is still left as written: it was wrong at that merge base, and a fresher wrong number hides the breakage |
| `new-document-owes-the-reframe-open-gets.md:18,20` | `app.rs:778` for `let opened = matches!(op, SessionOp::Open(_));`, and `:794-798` for the `None if opened` arm it quotes | both name the wrong subject at the base and at head. `let opened` was `app.rs:918` at `1d29a8eeb` and is `:925` at #2272's head; `app.rs:778` at base was `let Some(index) = self.picks.index() else {`. The quoted `None if opened` block was `945-948` at base and is `952-955` at head; `794-798` at base was `sync_scene`'s `Ok(mesh)` arm | **left as written.** The row is outside #2272's own diff, which is this item's class-2 case: *a citation sweep scoped to a PR's own diff cannot converge*. The correct numbers are in this row, so the next touch of that file re-points from a record rather than a re-derivation |

### What this member adds

The first was written up as a **fourth** class — a citation whose FILE
and LINE are repairable but whose named symbol had **never existed** —
and that is wrong, established by `git log -S` over `crates/`:
`supersession_notice` and `dropped_hide_notice` were both `pub fn`s in
`frame.rs` from `6877a40ff` until `4db112ada` (#1957), which replaced
them with the `Withdrawal` vocabulary and updated the call sites
without updating the prose. **It is class 1** — a subject that is gone
— and the fourth class does not exist. `four-badges-five-spellings.md:107`
is the proof rather than a counterexample: it cites `frame.rs:232` for
`supersession_notice`, which is exactly where `6877a40ff` puts it.

What survives is the disposition, for a better reason. A dead symbol
CAN be repaired without guessing when the removing commit names its
own successor, and #1957 does; so the symbol half is corrected and the
LINE half is not, because repointing a number that was already wrong
at a merge base hides the breakage behind a fresher wrong number.

The second is the one that says why this section exists at all. #2272
found both, judged both correctly, and wrote neither down: its PR body
said only that *"most were already stale"*. `docs/prompts/implementer-
discipline.md` §6 is explicit that a residue disclosed inside a
program's own fence owes a file in the same PR, and that a PR-body
sentence is not one. This item is the file, and *"only `work/view/*` is
this program's to fix, and its own citations are corrected as they are
touched"* (`:40-41` above) is the clause that makes it this item and
not another.

## #1957 orphaned a family of prose names, not two (2026-09-10)

Closing `doc-comments-name-symbols-that-do-not-exist` re-derived the
history above and found the class is wider than its two names. #1957
(`4db112ada`) deleted three `frame.rs` items in one commit —
`supersession_notice`, `dropped_hide_notice` and the private
`render_causes` — and rewrote their call sites without rewriting the
prose that named them. Every stale name this item has recorded on
VIEW's slate traces to that one commit.

The two `*_notice` names are repaired in the tree and in the three
live rows that named them. **`render_causes` is not**, and it is the
member still open:

| File | What it cites | Disposition |
|---|---|---|
| `joined-notices-nest-their-own-separator.md:18` | *"`render_causes` joins each notice's own causes with the same string"*, present tense, in an **open** row | **left as written, and recorded here.** `render_causes` was `fn render_causes` at `4db112ada^:frame.rs:321` and is gone. Unlike the `*_notice` pair, #1957 did not move its body to a named successor, so naming one is a guess about what absorbed the join — this item's *cannot be repaired without guessing* case, and the reason it gets a record rather than an edit |
| `frame-module-has-eight-concerns-and-no-holds-row.md:76` | *"the unit added `dropped_hide_notice` and `render_causes` beside `supersession_notice`"* | **left as written, and correct.** The sentence is dated to #1886 (2026-09-05) and all three names were real in `frame.rs` on that date. A dated record of a tree that existed is not a stale citation, and rewriting it to today's names would make it false |

The second row is the general point: **a name that is dead today is
not a defect in a sentence that dates itself.** The sweep that
produced this item's population reads present-tense claims; a dated
one is evidence about a tree that was, and repairing it destroys the
record. Both halves of that distinction cost this pass one edit each —
one made, one deliberately not.

## The same commit's names in CLOSED rows (2026-09-10)

`doc-comments-name-symbols-that-do-not-exist` repaired #1957's dead
names in the three OPEN rows that carried them and stopped there. The
scope is deliberate — a closed row is a record of a decision made
against the tree of its day, and *a closed item is a record, not a
guard* — but the excluded members are judgements, not oversights, so
they are named here rather than left to be re-found:

| File | What it says | Why it stands |
|---|---|---|
| `four-badges-five-spellings.md:107-108` | *"`frame::supersession_notice` (`frame.rs:232`) and the new `frame::dropped_hide_notice` (`:269`) **are** free functions returning `Option<String>`"* | Both line numbers were exactly right at `6877a40ff`; only the tense is now false. This is the row whose `frame.rs:232` is the proof that #1957 deleted a real function, so the citation is evidence and the sentence around it is stale — a distinction worth leaving visible |
| `prune-drops-a-hidden-instance-silently.md:76` | *"and `frame::dropped_hide_notice` renders it"*, present tense | Same commit, same class. Closed row, no lane reads it to decide anything |
| `opoutcome-…:74`, `prune-discards-…:14,66,73,76,88`, `prune-drops-…:46`, `the-news-vocabulary-…:76,126,150` | further present-tense uses of `supersession_notice` | All closed. Listed so the count is not re-derived from scratch by the next reader |

**The general point this member adds:** the repair boundary in a
tracker sweep is *open vs closed*, not *true vs false*. A closed row
can be false and still be the right record, and a sweep that does not
say which boundary it used has not stated its population.

## Six more members, from the band census `view/clamp-nan` owed (2026-09-17)

That branch changed `app.rs`, `sketch.rs` and `theme.rs`, so it owed
the census of every open row citing into the bands its diff moved. Six
of the citations it read are wrong about their SUBJECT at its merge
base — that is, wrong before the diff, so repointing them by its shift
would be the
`citation-repoint-shifted-a-number-the-lane-knew-was-wrong` defect.
Each was checked by `sed -n Np` on `origin/main`, not by arithmetic.

| Row | Citation | The subject it names | Where the subject is on `origin/main` |
|---|---|---|---|
| `work/view/wasm-theme-choice-is-offered-and-silently-not-kept.md:23,31,32,33,78` | `app.rs:1014-1025`, `:1015-1017`, `:1022`, `:1023` | `ViewerApp::remember_theme` and its `store.usable()` early return | `fn remember_theme` (now `ViewerApp::remember_prefs`) is at `app.rs:1156`; lines 1014-1025 are `fit_features_share`'s stack arithmetic, a different function about a different thing |
| `crates/viewer/GUI-DESIGN.md:358` | `sketch.rs:939` | an intra-doc link into `pncad` | line 939 is blank; the link `` [`ProfileVertex`](pncad::profile::ProfileVertex) `` is at `sketch.rs:943` |
| `work/chrome/doc-comment-merge-scars-row-is-one-third-discharged-and-one-third-relocated.md:50` | `sketch.rs:1015` | `tip_mark`'s self-spliced summary | line 1015 is inside `arc_points`; `pub fn tip_mark` is at `sketch.rs:1028`. CHROME's row, reported and not edited |

The first is this program's own and the largest: four citations in one
row, all naming a function 130-odd lines away, and the row reads
perfectly well because the prose carries the argument and the numbers
are decoration. **A citation nobody follows cannot go stale
visibly**, which is why the population here is found by a census and
never by a reader.

## Two rows describe code that no longer exists (2026-09-17, #2830)

The `docs/BOOL-10-SPEC.md` and `viewer-pathverb-all-hand-written-seventeen`
rows cite `PathVerb` and its `ALL` table. #2830 deletes `PathVerb`: the
path form walks `profile::Verb::ALL`, drawn in `pane/create.rs` with
fields from `widgets.rs`. Any re-citation should name those. The
`viewer-pathverb` row itself is closed.

## Absorbed `the-f32-seam-diff-shifted-84-cited-lines-in-seven-programs` (2026-10-26, tracker sweep)

That row, a census of the cited lines `vgeom/f32-seam` shifted in
`camera.rs`, `scene.rs`, `marks.rs`, `pane/viewport.rs`, `app.rs` and
`lib.rs`, closed into this one, as its own *Neighbours* section asked.
Its per-row list of the 84 is still in its file and is a population to
re-derive by subject, not a table of numbers to apply.

Moved from VDOC to CHROME on 2026-11-20, by `git mv`, when VDOC merged into CHROME: VDOC held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CHROME carries.

## Closed (2026-12-24, tracker clean-up): not wanted

The project's rule is now to cite by name, because line numbers rot (`docs/prompts/implementer-discipline.md` §7). This row is a census of line-number citations taken at one split; the modules have been rewritten many times since, and re-deriving it would correct numbers that the rule says not to write. A row whose claim is stale is corrected by whoever takes it.
