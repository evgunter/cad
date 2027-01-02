# Review of PR 12513, the viewer makes a screw

Frozen head `6008656ad24`, with `65e1ec32c4b` read and run as an addendum. Probes:
`newverbs/review-viewer-screw-njpzul-probes` (`crates/viewer/src/app/drive/screws_probes.rs`, and
mutants chosen by the environment variable `MUT`). `fuzz` below is `probe_fuzz` there.

**Verdict: APPROVE-WITH-FIXES.** The gesture is good, a revolve is unharmed, and the kernel doors share
one set of questions. But claim 2 is broken: two buttons make a screw that the panel already knows will
refuse, and a round wire about its x axis fails more often than it builds.

## MAJOR

**M1. A round wire clicked to its x axis usually fails.** DEMONSTRATED, in the build of `65e1ec32c4b`,
which starts a wire as the frozen head does. Of 25 random circles about x, 16 fail as the click makes
them. So do 19 of 25 tubes (a circle with a round hole) and 3 of 25 rectangles with two round holes.
About y, none of those 75 fails. Rectangles, square tubes and triangles build about both (150 of 150).
- Input: a circle of radius 1.8 mm at (2.25, 2.8) mm, **Screw…**, x axis. The prompt offers "the x or y
  axis", the hover says "3 turns, 6 mm a turn", and the click gives "faces meet badly at an edge (2):
  whether two faces meeting smoothly at an edge curve apart there is undecided".
- The recourse offered is to move the geometry or to tighten the tolerance. The climb is no steady way
  out: at 1, 1.1, 1.3, 1.7, 2 and 3 times the start, only 2 times builds. Half a turn, one and two turns
  build; 5 and 10 do not. The same circle about y builds at every climb and count tried.
- The refusal is the finished-body check's, in code this PR does not touch, so the fault is probably
  main's; I did not run it there. It is a finding here because this PR makes the click the way to a
  spring and says that its start builds. I found no tracker row, by a search of `work/` for the
  refusal's words.
- `a_spring_as_it_starts_is_built` in `65e1ec32c4b` has five straight-sided wires and no round one, so
  it stays green over this.
- Asked for: a kernel row, a round wire about x in that test or beside it, and the README's sentence
  made true. I do not know the kernel's cause.

**M2. New axis line and Twist in place make a screw that is known to refuse.** DEMONSTRATED through the
window. Neither button asks `screw_admits`: `crates/viewer/src/pane/create.rs:4385` (Twist) and `:4463`
(`new_axis_line`).

| Section | Button | What the click makes |
|---|---|---|
| an ellipse, a shape the viewer offers | either | FAILED, "is an ellipse arc, whose wall the kernel does not build yet" |
| a profile of two regions | either | FAILED, "bounds 2 separate regions" |
| an outline that does not end straight up | New axis line | FAILED, "the outline's end is not its start moved along the axis" |

For the first two the panel makes it worse. Every line is refused for that same reason, and the prompt
then says "climb about a new line, or draw it clear of its x or y axis", which cannot help.
`65e1ec32c4b` adds the starting numbers to New axis line's hover, so the hover now promises a body more
firmly.

## MINOR

**m1. An outline that meets itself or its next turn is offered as good.** DEMONSTRATED. Dovetail (3,0)
(4,-0.4) (4,1) (3,0.6) (3,1) mm: the hover says "10 mm long, 1 mm a turn", and the click fails on "two
walls of the sweep would meet". An outline that crosses itself does the same. README:355 excuses it
"since the climb is a row to change", which is true of a wire and false of an outline: its climb is
fixed by its ends, and another opens it. The hover should say it, or the README should say that an
outline can fail after the click.

**m2. The axis is drawn in the wrong place once it is slid along itself.** DEMONSTRATED. `sketch.rs`
`turned_axis` measures the climb from `line.foot()`, the line's point nearest the space's origin
(`editor-core/src/pose.rs:121`), and the body starts at the axis' own origin. A 6 mm spring:

| axis slide y | body, y | axis drawn, y |
|---|---|---|
| 0 | 0 to 6 mm | -0.9 to 6.9 |
| 30 mm | 30 to 36 | -0.9 to 6.9 |
| -30 mm | -30 to -24 | -0.9 to 6.9 |

`axis slide y` is a row that the tool itself leaves on the panel. A bar twisted on a raised frame should
be wrong the same way (BY-INSPECTION).

**m3. Re-pick offers an axis that the kept climb cannot serve, and says nothing.** DEMONSTRATED. A wire
8 by 1 mm climbing 2 mm about y, re-picked to x: the hover is a bare "the x axis of Profile" and the
result fails on turns that meet. The climb staying is right; the hover could say that it is too short.
One undo brings it back.

**m4. The view stays drawn back after Cancel and Escape.** DEMONSTRATED. A 1 mm wire 1 m from its axis:
the camera goes from 2.1 mm to 1.6 m off and stays there. At 50 m it is 81 m off. The wire is then less
than a pixel and the person's view is lost for a pick that they cancelled. The README does not say which
was meant. A revolve has it too now.

**m5. The climb of an outline written in plain numbers does not follow it, and nothing says so.**
DEMONSTRATED, still so at `65e1ec32c4b`. The M6 outline from 0 to 1 mm, made a rod, then its last point
typed to 1.25 mm: the rod fails. This is the commonest outline. The new `NOT_FOLLOWED` words cover only
an outline that ends by a length, and the README's "then the climb is a number and the hover says that
it will not follow" reads as if they covered every number.

**m6. Most of `climb.rs` can be broken with every driver row green.** See claim 9.

## NOTE

- **The climb can change its hand in `65e1ec32c4b`.** DEMONSTRATED. Start at 0.5 mm and end at `p`: the
  climb is `p - 0.5 mm`. With `p` set to 0.1 mm the rod still builds, as a left-handed one, and nothing
  says so.
- **Some of its formulas read badly**: `0.5 * p - -0.5 * p a turn`, `0 mm - -p a turn`. They are right.
- **Add step ends a path by a length.** After one leg it writes "continue smoothly" and "line of
  length", so a path drawn with the nearest button is the one whose climb does not follow. "line to" has
  to be looked for.
- **Equal wires start differently.** A 4 mm square at (5, 1) starts at 6 mm about y and 7 mm about x: 9
  less 5 mm is a hair over 4, and the figure is rounded up. The README says "at least", so it is not
  wrong.
- **Screw… is enabled on a path with one step**, where Extrude and Revolve are not on an empty profile.
  Its doc says "a path once it ends" (`create.rs:3739`). The panel then says what is missing, well.
- **A straight outline** has New axis line disabled for "the profile's extent is not a finite number",
  which is not why: its width is zero.
- **A wire 10 nm from its axis** is admitted and fails. Too near to matter.
- **One click took 14 s**: a circle of radius 10 mm at (10.01, 10.01) about x, against 0.5 s about y.
  Timed once, not looked into.
- Picture 5 in the PR body shows the prompt "the x or y axis of Path 1". The head says "the y axis" for
  an outline whose x axis is refused.

## The claims

1. **Held for a spring and a bar, in part for a rod.** From an empty document by the script driver: New
   profile, Add circle loop, Screw…, New axis line makes a spring, with the keyboard in the slide and
   one undo. The bar and the rod were clicked through the window from a section that the test wrote. I
   began the rod's outline from empty and did not finish it. What misleads is M1, M2, m1 and the Add
   step note. The pictures: a refused axis is dotted, and the one under the pointer solid white, so the
   two tell apart.
2. **Broken**: M1, M2, m1. Held for low, tall, wide, tiny, leaning, left of the axis, 1 m and 10 m away,
   and for outlines drawn down, backwards, along x and off centre.
3. **Held.** Both call `pitch_and_hand` and then `stand`, in that order, and `screw_sweep` asks its rise
   between them, which `screw_admits` has no number for. The climb asked about and the one written agree
   to 1e-12 of it.
4. **Broken at the frozen head as the coordinator says; mended by `65e1ec32c4b`** but for m5 and the
   hand. Nine pairs of start and end run with `p` changed from 1 to 1.25 mm: 6 broke before, none after.
5. **Held.** The axis-pick rows pass. `new_axis_x` and its words are as they were for a revolve. An
   arc's hover is better. The view is better on opening and worse on cancelling (m4).
6. **Held, but for m3.** The climb, turns and node id stay, and Flip negates the climb. Not run: names
   held by later nodes, and a screw made in Python about an axis that the viewer does not offer.
7. **Broken on cancel**: m4. The design says nothing of it.
8. **Held**, by reading the diff. No saved file was run.
9. **Broken in `climb.rs`.** At the frozen head these survive every row under `app::drive` that I ran:
   the clear factor at 1.01; `likely_axis` always y; x measured as y; the number's sign; its digits cut
   from 12 to 1; a zero read from a variable; a falling outline written as a rising one; the value check
   dropped; the two target roles swapped. So do the slide that New axis line names for an outline along
   x, and the square direction of a bar's drawn axis. The view drawn back is caught. The unsigned climb
   of the question made signed survives too, and I did not settle whether that one is equivalent. At
   `65e1ec32c4b` x-as-y and falling are caught. Still alive: the clear factor, `likely_axis`, sign,
   digits, zero, value check, target roles.
10. **Mostly.** A thread by its size on a shank is no pick of a line, and is not helped or hindered.
    Turns against length needs a new edit, as its row says. A third motion about a line repeats about
    ten matches on `By`.
11. **Mostly.** Untrue: README:355 of an outline (m1), "so the turns stand apart" as a promise of a body
    (M1), and the picture in the body.

## The addendum, `65e1ec32c4b`

It settles claim 4 for an outline that reads a formula at either end. It holds the default over low,
tall and leaning straight-sided wires about both axes, which I confirm with 150 more. It settles none of
M1, M2, m1 to m4. It brings the change of hand, and its README sentence overreaches (m5).

## Deviations

- Disclosed: no switch between turns and length (a row, now P1); no diameter in the assertion form (a
  row); turns that meet are left to the built screw.
- SILENT: an outline is among those, though its climb is no row to change; the two buttons ask the
  kernel nothing; the view is not given back.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 is under Deviations. The first three matter most.

- **`By` is a type whose branches live elsewhere** (`create.rs:4320-4380`, `:4488`, `:4550`, `:4591`,
  `:4620`, `properties.rs:817`, `session.rs:3035`). The noun, the verb, the prompts, the clearance and
  the flipped slot are each a match at the place of use. A third motion finds them one by one, and the
  ones written as `== By::Screw` do not fail to compile. (Q7, likely)
- **Three places decide whether a line will do**: the hover asks the kernel, New axis line asks for an
  extent, and Twist for a size. M2 is what that costs. Look for the same in any tool with a button
  beside a pick. (Q1, sure)
- **The re-pick is `committed_by` RevolveAxis with an exception for ScrewAxis** (`tools.rs:333`, `:339`,
  `:382`). One op closes either tool, and the function can name only one, so the second is patched in. A
  third tool would need a third patch. (Q7, sure)
- **`AxisTool` still speaks of a profile** where it holds a path too: `profile()`, `AxisTarget::New`,
  "the lines of a profile". (Q5, sure)
- **`outline_acts_ui`'s doc is stale** (`create.rs:3620`): for a profile it lists three acts of four,
  and for a path "that door alone". (Q4, sure)
- **`axis_lines_of` and `axis_lines` stand side by side** (`session.rs:3033`), the second now a
  revolve's only and not named so. (Q1, likely)
- **`screw_button` compares an error's text** with `WAITS_FOR_A_PROFILE` to reword it
  (`create.rs:3748`). A change of the sentence changes what a person is told, silently. (Q7, sure)
- **`started` is worked out for a re-pick too**, then handed on as a closure that is never called
  (`create.rs:4616`). The laziness in `AxisTool::op`'s signature is not used. (Q7, sure)
- **`candidates` holds four cases in one match**, with a boxed closure to carry the verdict out. Two
  functions would read better. (Q7, unsure)
- **The climb 1.0 passed for a profile** rests on a comment that no climb is asked of it
  (`axispick.rs:354`). True today, and nothing holds it. (Q2, likely)

## What I ran

Release build of the viewer's library tests, with the app feature, twice over the same probes.
- **Viewer rows:** everything under `app::drive` but `as_it_settles` and `drag_rate`, and my probes. 57
  of 57 pass at the frozen head: `screws` 7, `axis_pick` 6, `axis_pick_review` 21, `loft_match` 18 and 5
  others. 59 of 59 pass at `65e1ec32c4b`.
- **Mutants:** 13 at the frozen head, 9 at the addendum, over that filter.
- **Probes:** 18 named sections and 15 outlines about each axis, and twisted where a profile; 175 random
  sections; the buttons, camera, drawn axis, re-pick, hollow and round wires through the window.
- **Script driver:** a spring from an empty document, the empty path, and the start of a rod's outline.
  No pictures of my own: no GPU adapter here.

**Not run:** the viewer suite, by instruction, and the hosted gate was stopped before its tests, so no
suite result stands behind this verdict. Also not run: the rows in `crates/viewer/tests`, the sweep and
editor-core suites, the gates, Python. The 25 random slots were malformed by my probe and count for
nothing.
