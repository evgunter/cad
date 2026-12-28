# Review of PR 11692, letter M (one full review: claims and style)

Head `24f92d80b4`, merge base `122462aba6`. Probes: `crates/step-import/tests/rv/`
on `shell/review-11692` (`cargo test -p step-import --test rv --release -- <name> --nocapture`,
ε by `CAD_TOLERANCE_EPS`). Lengths `t` are in the PR's unit of 300 ε. "Crossing" is my own
dense sampler of the made body's edges, not the kernel's reading.

## Verdict: APPROVE-WITH-FIXES. No MAJOR.

On faces carried by `Surface::Plane` the new reading did all it claims in every run: each
crossing that main serves is refused with the right wall, and nothing sound was lost. The
fixes wanted are a gap that lost its mark (1), and a rule of the new code that no row pins (2).

## Findings

**1. MINOR. A geometrically flat end carried on a spline surface is still served crossed,
and the design page no longer says so.** `edges_apart.rs` `pairs_stand_apart` (normal is
`Some` only for `Surface::Plane`); `crates/geom-brep/README.md:1420-1430` (O4).
Input: the PR's bulb prism with both ends restated on a bilinear B-spline net of the same
plane. The operand passes tier 3.
- `offset_surfaces_together` at 0.2 and 0.22: `Ok`, 2 edges across themselves, tier 3 passes it.
- `shell` at 0.2 and 0.22: `Ok`, a finished at-rest body with 2 edges across themselves.
- With only one end on a net, the plane end catches it. Written to STEP and read back, the
  importer makes both ends planes and every door refuses rightly.
- Main gives the same, so it is not a regression. "Not worse than main" is why it is no MAJOR.

What the PR does wrong is the record. O4 had a *Not yet* with a link. The PR removes both; the
new text says "on a flat face" and does not say that a crossed edge elsewhere is served. The
only record is one sentence in the row that this PR finishes, and `work/README.md` ("The sweep
sees items, not sentences") says that is not scheduling it. No other row holds it:
`work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`
is about rings and pairs of edges off a plane, and says no verb is known to make its bad body
again; for a self-crossing, two verbs do. DEMONSTRATED (`spline_caps`). Sure.

**2. MINOR. No row pins that the cut between two parts of a self-read edge is left out.**
`loop_crossing.rs` `edge_meets_itself` / `Read::joined_at`. Two mutants, debug builds:
- `joined_at` always false: the four spline self-reading rows of `loop_crossing_rows`
  (`a_spline_edge_is_read_against_itself`, `a_closed_spline_edge…`, `a_spline_edge_touching_itself…`,
  `a_spline_edge_that_turns_twice_within_the_band`) pass, and so do the served rows
  `a_bulb_moved_in_by_less_than_half_its_neck_is_served` and `a_spline_wall_that_turns_sharply_is_served`.
  It goes red only in rows about two different edges, through tier 3.
- any End/End meeting counted as joined (door only): the same four rows pass.

So either the exclusion does nothing here, because the shared ends handed to
`meet_unlogged_past` already drop the cut, or its case has no row. I did not settle which.
The brief names this mutant as one that should go red. DEMONSTRATED. Sure of the survival.

**3. MINOR. An undecided self-reading takes the place of a pair's margin.**
`edges_apart.rs` `pairs_stand_apart`; `replace_face.rs` `refusal()`.
Self-readings run before pairs, and the first undecided one is kept. A body with an undecided
pair as well answered `Escalated { source }` (`Refusal::Margin`) and now answers
`MovedEdgeItselfUnread`, whose standing is tier 3's ending for it: for an `Escalated` cause a
last resort (`Unsettled`), so the caller loses the number. In the same way a body with a
crossed pair and a self-crossing on one face changes from `MovedEdgesMeet` to
`MovedEdgeMeetsItself`. The ending printed is the door's lever ("use a smaller offset") while
the standing is that of tier 3's ending, so words and standing have two sources.
BY-INSPECTION; I built no body with both. Likely.

**4. NOTE. "a door that moved the edge has none" is not quite so.** `loop_crossing.rs:333-335`.
`OffsetOutcome::carry_contacts` (`replace_face.rs:2419`) exists to carry an operand's contact
records through an offset. A body whose moved spline edge touches itself on record would be
refused as crossing. Two-edge touches are already refused so, so the behaviour is consistent;
the reason given for it is what does not hold. BY-INSPECTION. Likely.

**5. NOTE. The door does not refuse exactly what tier 3 refuses, as the module doc says.**
`edges_apart.rs:11-14`, "the edges that tier 3 would refuse and no others". A recorded touch
is one exception, which `edge_meets_itself`'s doc states. A second is the kind of answer: on
some necks narrower than ε, and some true crossings, the door says `MovedEdgeMeetsItself`
where tier 3 says `LoopSelfMeetingUndecided`. Both refuse. DEMONSTRATED (`necks`). Sure.

**6. NOTE. The row is left `open`**, titled "No offset door reads a moved spline edge against
itself", though its own prose says it does. If closing is the orchestrator's step at merge,
ignore this. Unsure of the convention.

## The claims

1. **No door hands out a flat face with a self-crossed moved spline edge. HELD for
   `Surface::Plane`; FELL for a flat face on a spline net (finding 1).**
   Bulb, all four doors, ε 1e-3: served at 0.1 and 0.18, `MovedEdgeItselfUnread` at 0.185 to
   0.203, `MovedEdgeMeetsItself` at 0.205 to 0.3. Also a 60-pole bulb, a long neck, quintic and
   rational bulbs, a finger, an S-bend, a 40-pole wave. The quintic, rational, finger, S-bend
   and wave crossings stop earlier, at the fit door, as on main. The row's own 13-pole body,
   3 tall: served at 0.1 at the right volume, `MovedEdgeItselfUnread` at 0.2, `MovedEdgeMeetsItself`
   at 0.22, all four doors, the wall named.
   Survey of random necks, offset alone, native and read back, at ε 1e-3 (~178 cases), 1e-6
   (~43) and 1e-9 (~52): every crossing that main served is refused.
2. **Nothing sound is lost. HELD.** In the same survey each body that main served and tier 3
   passed is served by the head. Each simple edge that the head refused is one that tier 3
   refuses too. The widest such neck was 5.99 ε, the narrowest served 13.7 ε, so "undecided"
   appeared only inside the band. 60 random outlines through the doors: main and head alike.
   One limit that is not this PR's: 88 of about 590 plainly simple random edges at this small
   unit have no parts (39 `ShortPart`, 49 `TurnsBack`). Tier 3 on main refuses the same ones,
   so an offset alone that main returned there unfinished is now refused at the door.
3. **What is left unread is safe. FELL** for curved faces (finding 1). An edge with the face on
   both sides: tier 3 skips it by the same test, read only. The PR and the row name the
   curved-face gap; neither schedules it.
4. **The named wall. HELD.** A body with a narrow and a wide bulb, in either order, native and
   read back: at 0.25 the all-faces offset and both shells name the narrow bulb's wall. At 0.1 the
   all-faces offset serves, so moving less does open it. The single-face door was not driven on
   this body. A wall made of several faces was not run: by reading, the one face across that edge
   is named.
5. **The refusals keep their meaning. HELD, with finding 3.** The shell's sentence names the
   thickness, and editor-core passes both variants through field by field. Python's tag is `face`
   for both, as it is for `MovedEdgesMeet`: the inner kind is in the sentence alone. Editor-core's
   sentence rows: `refusal_concision` 22 of 22 pass on the
   head (the PR says these were not run). No non-f64 scalar was run through the doors, and the PR's door rows are
   f64 only too.
6. **Tier 3 answers as before. HELD.** `validate_geometric`'s verdicts printed in full are the
   same on main and head over 800 random outlines.
7. **Draft's `unreachable!`. HELD, by inspection.** `Plan::of` writes every moved edge as a
   `Line`, which is always one part and so never read against another.
8. **Read-back bodies. HELD.** Two walls, the necks at 1e-6, and the spline ends.
9. **Rows go red. MOSTLY HELD.** Red: the reading answers nothing; the flat face named in place
   of the wall (both variants); found points ignored; faults ignored; only adjacent parts
   read; an edge with no parts ignored. Survive: the two of finding 2.
10. **Cost. HELD: none that I can measure.** Release, ε 1e-3, least of three, main then head:

| body | offset, main / head | shell, main / head |
|---|---|---|
| box | 0.56 / 0.42 ms | 3.2 / 4.1 ms |
| rod | not timed | 15.7 / 19.4 ms |
| filleted die, 26 faces | refuses on both | 0.274 / 0.286 s |
| spline prism, 20 poles | 0.611 / 0.666 s | 1.665 / 1.653 s |
| 60 poles | 2.19 / 2.22 s | refuses on both |
| 100 poles | 4.39 / 4.05 s | not timed |
| 200 poles | refuses on both (`Fit`, `SeedOverCap`) | the same |

Main and head ran side by side with a build running, so 20% either way is noise.

Volumes of the served shells against my own mitred-offset integral: bulb 0.1 closed 4.41624
to 4.4163, open 3.08152 to 3.0816; bulb 0.18 closed 7.29102 to 7.2910; finger, S-bend and long
neck within about 1e-3.

## Deviations from the PR and its rows

- Reported: curved faces are not read; a touch counts as a meeting; draft reads none; the PR's
  bulb is not the row's body; editor-core's rows were not run.
- Silent: the README's *Not yet* and link are dropped while part of the gap stays (1); the
  change in which refusal wins on a body with two faults (3).
- The orchestrator's three red sweep rows are red on main too; I did not rerun them.

## Rubric

- **Idiom and structure: 4.** Tier 3 and the doors now share one `edge_reads`, `meeting` and
  `joined_at`, instead of a second reader; the broad phase is the part still held twice.
- **Test quality: 4.** Two-sided rows at every door, native and read back, with a volume from an
  independent integral; the cut exclusion is unpinned.
- **Doc and comment honesty: 3.** Module docs are mostly exact, but the design page lost the mark
  of a gap that is still there, and two sentences overstate (4, 5).

## Style

Questions exercised: Q1 to Q8 of `reviewer-style-lane.md`. Most important first; S1 and S2 are
the ones that matter.

**S1 (Q5, Q7). An edge that could not be read says it does not meet itself.**
`loop_crossing.rs:345,349,356`. `None` is documented as "it does not", but `edge_reads(...)?`
also returns it for an edge with no certified curve, and `reads.first()?` for an empty list.
Tier 3 may lean on check 2 for the first; a door has not run check 2. Both look unreachable
after an offset, but in a fail-loud codebase one answer that means both "clear" and "not looked
at" is the wrong default, and `ItselfRead` has a variant for the second. The class: `?` on an
`Option` whose `None` is a verdict. Likely.

**S2 (Q1). Two broad phases for the same question.** `loop_crossing.rs:226-233` (`Read::ranges`),
`:352-376`, and `edges_apart.rs:78` (`Reach`). Tier 3's arm prunes the parts by padded boxes;
`edge_meets_itself` prunes them by covers along the world axes; and `Reach` in the calling module
already holds that cover-and-ranges idiom for whole edges. The comment at `:350` says that the
two are alike, which is prose holding together what one function could. If one prune is
tightened the door and the gate can part, and that they do not part is this PR's main claim. Likely.

**S3 (Q4). The payload's doc describes its old single user.** `loop_crossing.rs:90-105`. "Why
tier 3 could not decide…" and the paragraph on not carrying it to the façade were written when
only `ValidationError` held it. `ReplaceFaceError::MovedEdgeItselfUnread` now carries it to
callers of the offset and the shell, Python included, so that paragraph's falsifier (a caller
who must tell the reasons apart) is nearer than it says. Likely.

**S4 (Q7). A side effect inside a filter.** `edges_apart.rs:252`:
`normal.filter(|_| moved.contains(&edge) && alone.insert(edge))`. The closure ignores the value
it filters, and records the edge as read as a by-product. The order of the two conditions
matters and nothing says so. The class is condition-as-mutation in `let … else`. Sure.

**S5 (Q1). Three enums for one answer.** `edges_apart.rs:57` `HowEdgesMeet`, `:122` `EdgesStand`,
and `loop_crossing.rs:391` `ItselfRead`. Each new outcome is added to all three and mapped
there and back in `edges_stand_apart`, then once more to `ReplaceFaceError`. The new
`Itself` pair shows the cost: two cases, about thirty lines of translation. Part of this was
there before. Likely.

**S6 (Q1). A literal beside its constant.** `shell.rs:1126` writes `"Recourse: use a thinner wall"`,
three lines below `{THINNER_WALL}`; the constant is at `:946`. A rewording of the constant
would leave this sentence behind. Sure.

**S7 (Q5). O4's list of what refuses gives one of the two new refusals.**
`crates/geom-brep/README.md:1405-1409` names `MovedEdgeMeetsItself` and not
`MovedEdgeItselfUnread`, which is what a user meets first as a wall thickens (0.185 to 0.203
here). The older `MovedEdgesUnread` is absent too, so the class is the page's silence on
undecided answers. Likely.

**S8 (Q3). The volume check is loose.**
`a_moved_spline_edge_that_crosses_itself_refuses.rs`, `serves`: the margin is `10/300` plus the
reader's own pad, on volumes of 3 to 7, where the kernel is within about 1e-3 of my integral. The margin's
reason is given and is a true bound, but the row would pass a shell wrong by half a percent.
Likely.

**S9 (Q6, Q2).** The nextest timings are labelled with how they were taken, as their neighbours
are, and I found no deviation that makes things worse. The comments elsewhere mostly say why, not
what. No finding.

**Q8, context.** I read the row, O4, both modules, their callers and the tests. I did not read the
history of the check-9 arm beyond its module docs.

## Executed and not

Executed: the probes above, on main and head, release; nine mutants, debug; `work.py lint` (ok).
Not reached: a wall of several faces; a closed one-vertex spline edge through a door (the PR's unit
rows only); any non-f64 scalar through a door; a face on both sides of a moved spline edge;
units other than 300 ε; the cost of 200 poles, which the fit refuses.
The full topo suites under the mutants ran out of my time limit, so mutants were judged on
the rows named here.

Isolation: kept. A `git grep` printed the path of one file under `docs/opus-first-log/`, and a
`git log` one commit subject that mentions a row there. I opened neither.
GitHub: nothing posted. The unit's branch: untouched.

Time: started 2026-12-26 19:33 UTC, paused about 20:27 UTC, resumed 2026-12-28 19:59 UTC,
ended 2026-12-28 21:00 UTC.
Tokens, own transcript, each message id once: input 127, output 75,009, cache write 636,178, cache read 15,575,539
(69 messages, up to the writing of this line).
