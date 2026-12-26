# Review of PR 11408 at `5cfc039d1f`

Base (merge base with main): `14920fd1f9`. "Head" and "base" below are these two.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 6 NOTE, 6 style.

Both wrong answers are fixed. A pair that the lists have crosswise no longer
places a part at the inverse motion, and a placed wireframe lands where the closed
form puts it: 866 copies of ten curves each, none wrong.

## Findings

### MINOR 1 (sure, DEMONSTRATED). A crossed pair whose two readings agree refuses, and main imports it right

`crates/step-import/src/entities.rs:2951`, and the text at `error.rs:909`.

The refusal's reason is that the two readings are inverse motions, so the file has
to say which it means. Where the two placements coincide, both readings are the
identity and there is nothing to ask. These refuse on the head, and import in the
right place on the base:

| Pair, listed crosswise, one unit | Base | Head |
|---|---|---|
| both frames at the origin | cube at 0..1 | refuses |
| both frames at one point off it | cube at 0..1 | refuses |
| two levels, every pair the identity | cube at 0..1 | refuses |
| half a turn about one axis (its own inverse) | cube at -1..0 | refuses |

The identity is not a rare placement: of the 41 pairs in the committed files, 22
have two equal frames (counted by a script over the fixtures). An assembly of parts
modelled in place has nothing else. So if some exporter does list its pairs
crosswise, its modelled-in-place assemblies are files that main reads correctly and
the head refuses. The PR body does not say so, and the message is false of them:
"nothing in the file says which it means".

Whether an exporter writes crosswise lists I could not find out. In two units the
base already refused these files.

### MINOR 2 (sure, DEMONSTRATED by mutant). Two faults stay green, one of them a silent wrong answer

`crates/step-import/tests/each_length_is_read_in_its_own_contexts_unit.rs:691`, `:742`.
Each ran against the whole integration suite (443 tests).

- **The span is dropped from a moved curve** (`lib.rs:870`, `span: None`). A placed
  arc then comes back as its whole circle, and a placed segment as an endless line.
  Every curve that the new test places has no span. The code is right today: my
  arcs and segment keep theirs.
- **The exemption for a pair that fits both ways is dropped** (`entities.rs:2953`).
  An assembly whose two representations both list both placements then refuses, where
  main imports it. The test covers a placement in both lists, and never both.

### NOTE 1 (sure, DEMONSTRATED). The copies' cap holds about 820 MB at worst, not 340

`entities.rs:3685`, `:3696`. Copies of a spline of three points took 566 MB at 69%
of the cap, which is some 820 MB at the cap. A spline of 5,000 points took 451 MB at
61%, some 740 MB at the cap. Only a curve that stores no points is as the comment
says: 2^20 lines, the cap, peak at 326 MB. The bound still does its work: the largest run took under 0.6 s.

### NOTE 2 (sure, DEMONSTRATED). Wireframe files meet more new refusals than the body names

It names two: a representation left uncovered, and a placement that reaches no
content. The whole placement pass now runs, so these are new too: a transform stated
as an operator, a cycle, a holder with no length unit, two units with a placement
not listed. All are honest where the base was silent. One common shape is among
them: a wireframe tied to a plain representation that the assembly places, which the
PR files for solids as `a-part-placed-through-a-representation-equated-to-its-own-refuses`.
The row speaks of solids only.

### NOTE 3 (sure, by mutant). The size of a curve in the cap is untested

Counting each curve as 1, or as its record without its points, leaves every test
green. Only a size with no record goes red. An uncounted net is the case that the
size is there for.

### NOTE 4 (sure, BY-INSPECTION). A crossed pair is judged before anyone asks whether it is used

A crossed pair between two representations of no content refuses as crossed. The base
refused that file too, for another reason, so nothing is lost.

### NOTE 5 (likely). `tcost_k3` can fail when the machine is busy

`the_readers_gate_runs_one_certificate_and_hands_it_back` failed once (3 against 12)
while I ran four suites at a time, and passed twice alone on the same binary. This
diff does not touch it.

### NOTE 6 (sure). The hosted run covers nothing

The PR is a draft: the change filter and the merge ref ran, and the tests, clippy
and the Python suite were skipped. "gate ok" is green on that alone.

## The claims

1. **Holds as written, and the rule is too wide by MINOR 1.** All 16 ways that the
   two lists can hold the two placements, in one unit and in two: the head refuses
   as crossed in exactly the three where the crosswise reading fits and the stated
   one does not.
   - An origin that both list: refuses only where the other placement is crosswise.
   - A placement that neither lists: read as stated in one unit; PR 11366's refusal
     in two.
   - One entity as both placements: imports, as on the base.
   - One representation listing both: refuses if the part lists the second alone.
     That is as the rule says, though the holder's list fits both ways.
   - The relationship naming the holder first: refuses, as on the base.
   - A complex holder: read the same as a simple one.
   - Two units: `PlacementsCrossed` comes first where both would apply. No file goes
     from importing to refusing in two units.

   *Can a file that means what it states refuse now?* Yes, by MINOR 1, and where a
   part's own list omits its placement and holds the holder's. **Which exporter writes
   one I could not find out.** From memory only: Open CASCADE's reader turns such a
   pair round with a warning, which suggests that such files exist and that it reads
   them crosswise. A web search did not confirm it.
2. **Holds.** 300 random assemblies: one to four levels, four units on each side,
   random rotations on both placements, up to 16 copies. The set holds a line, two
   circles (one a promoted spline), an ellipse, three splines (plain, quasi-uniform,
   rational), two partial arcs and a segment. 866 copies: worst 1.4e-11 mm, no kind,
   span, weight, knot or degree changed, and the copies are in the paths' order. The
   same at the three ε. On the base, 6,352 of the points compared were off. Placed
   twice at one place gives two copies. At its own place and placed gives both.
3. **Holds.** All 147 committed files, each at its own uncertainty and at 1e-6: the
   printed result is the same on head and base at ε 1e-9, 1.37e-12 and 1e-6.
4. **Holds.** The count comes before the copying: 2^40 copies refuse in 1 ms.
   2^20 lines import and 2^21 refuse. The words name both levers, fewer copies and
   less nesting. `ASSEMBLY_STEPS` holds for both kinds, by the PR's own test of an
   empty set. For the figure in the comment, see NOTE 1.
5. **Holds.** The crossed rule off: 1 test red. The holder's half off: 1. The part's
   half off: 3. The motion inverted: 1. Applied twice: 1. A chain composed in the
   wrong order: 2.

**One walk or two?** One. `resolve_instances` and `count_walks` serve both kinds, and
only the size and the cap differ (`Copied`). What is two is the last step: solids are
moved in `import_bytes` and curves in `WireframeCurve::placed`, by different `topo`
doors.

## What I ran

- `step-import` on the head at ε 1e-9, release: 664 pass, 0 fail, 1 ignored.
- `probes.patch` on head and base at the three ε; the size runs at 1e-9 on the head.
- `mutants.patch`: 18 faults behind one switch (`MUT=<n>`), against this test file and
  the bound's unit test, and those that mattered against the whole integration suite.
- `work.py lint`: clean.

Not run by me: the suite at the other two ε (the body says 2 tests fail at 1e-6, under
open rows), clippy, `pncad`, `pncad-py`, the docs gate.

Spec deviations: none silent beyond MINOR 1 and NOTE 2.

## Style

Exercised: Q1 to Q8. The first two matter most.

- **Q1 (sure).** `entities.rs:2951` and `:2963`: "each placement is listed by its own"
  is written out twice, in two conditions one after the other, as raw `contains`
  pairs. The rule is about one thing, how the lists fit the pair, and it has no name.
  Class: a predicate spelled at each use.
- **Q2 (sure).** `entities.rs:3676` to `:3696`: the cap rests on "about 40 bytes" and
  "some 310 bytes", measured by hand and held by nothing. They were already off for
  a small spline (NOTE 1).
- **Q3 (likely).** `a_placed_wireframe_is_copied_and_moved_with_its_assembly` is one
  test of some 110 lines for five things: placing, a point past the last number,
  a whole line, the copies' cap and the empty set. A failure names none of them.
- **Q5 (likely).** `lib.rs:837`: whether a curve is finite is asked of the carrier's
  cover, with a special case for a line. It takes a second read to see that a cover
  refused for another reason would be told as "not a finite number".
- **Q6 (unsure).** `StepImport::Wireframe` returns the copies in one flat list and says
  nothing of which path made which. The closed row says so, the public doc gives the
  order only. A caller has to divide by the size of the set, which is not given.
- **Q8 (unsure).** `Model::instances` now indexes solids or curves by what `shape`
  happens to be, and `item` and `eps_in` carry no sign of which.
