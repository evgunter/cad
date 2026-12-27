# Review: PR 11835 (`2064cc92072`) and PR 11836 (`744c7be1784`)

**Verdicts.** 11835: **APPROVE**. 11836: **APPROVE-WITH-FIXES** (0 MAJOR, 2 MINOR, 4 NOTE, 3 style).

No unsound solid came in, no operation answered wrongly on a body that import
handed back, and import's findings are the native assemble's in every pair of
parts that I built. The fixes are in the Python surface, one test, and text.

`probe.patch` adds an example to `step-import` (`importprobe same | unsound |
files | kinds <seed> <count>`, with ε from `CAD_TOLERANCE_EPS`). `mutants.patch`
switches the mutants by the variable `MUT`.

## 11835

**No reader now does a wrong thing** (read, likely). There are seven non-test
calls. `left_open`, the gather, `could_not_look`, `undecided_pair`,
`finding_group` and import are as the PR body says.

- `undecided_pair` keeps such a finding loud: an unrecorded touch is covered
  only where it lies on the overlap evidence itself.
- **The body leaves out one reader**: `record_at_rest`
  (`crates/topo/src/census.rs:18722`) gathers the findings that speak of a pair
  beside a held touch. The three kinds now count there, as the others do. I see
  nothing wrong in it.

**No real body reaches one of the three kinds** (demonstrated, for what was
tried). I assembled 10,000 random pairs at ε 1e-9: blocks, rods, balls, cones,
tubes, bored blocks and blocks with a ball socket, on a coarse grid of places
and eighth turns, so that faces, edges and axes often meet. They gave 5,835
touches that are not pierces, and each had a recording row or was a same-side
crossing. So the change is a guard, and tests on touches made by hand are the
right size for it.

**Mutant.** With the old arm back, the three new tests fail, and at the head
they pass.

## 11836, by question

**1. Can an unsound solid come in?** Not in anything I tried (demonstrated).
I edited exported files so that one solid is wrong: its void touches a wall, is
in the band of one, pokes out, lies outside, is inside out or fills the block;
its two voids touch, overlap, nest or coincide; a slot closes or its arms cross.
Each was read alone and beside seven second solids that touch, overlap, cover or
avoid the defect, in both orders. That is 13 wrong solids and 195 files, and all
of them refuse, also at 1e-6 and 1.37e-12. Nine of the 13 (135 files) refuse at
the gate. The slots and the inside-out void refuse earlier, as do four more
solids with a round void that kisses or crosses a wall (60 files, 1e-9 only), so
those say nothing of the gate.

The rest of the question is two solids each, and comes in with the finding
between them: a solid inside another, coincident blocks, balls and rods, and
`two_levels.step` with one instance placed on another, or with all five at one
pose (10 findings, one for each pair).

**2. Is a caller that ignores the list hurt?** No more than by a native
assemble (demonstrated). For 29 scenes I asked volume, mesh, three unions, three
subtracts, an intersect, a split and a shell of the native body and of the one
read back: 319 answers, and 317 are the same. The other two are the halves of a
cut rod, where import refuses `JoinedTouchUnsettled` and the native union
answers, as the PR body says and a test holds. The same at the three ε, and with
a stated uncertainty of 1e-5. Overlapping solids are refused by most operations
(`SolidsOverlap`, `Join`), or cut each on its own. I checked the union with a
bar, and the block less the pair, by hand in three scenes. The volume counts
shared space twice, natively too.

**3. Are the findings the native ones?** Yes, in kind, number and pair
(demonstrated): in 28 of the 29 scenes at each ε, with and without the coarser
uncertainty, and in 4,000 random pairs at 1e-9. A second trip gives the same
list again. The scene that differs is the halves once more: import adds the two
vertex touches that the cut had made and the file does not say.

**4. Are the surfaces and rows true?** The DESIGN sentence is rightly gone, and
the two closed rows and the new one read true. The rest is M1, N1 and N2.

**5. dm1's 48** are what the file holds (demonstrated). There are six meetings:
three bolts in the bracket with 6 findings each, and three nuts on their bolts
with 10 each. No other pair has any, and a native assemble of the same body
gives the same 48. The bodies' boxes agree: each bolt runs from y = -27 to
13 mm through a plate whose holes have the shank's radius, and each nut sits at
its end. For a reader 48 is too many for six facts, and grouping by pair is
worth a row. In Python it is more than comfort (M1).

## Findings

**M1. MINOR. A Python caller cannot tell which two solids a finding is about.**
`crates/pncad-py/src/py/value.rs:3468` projects each finding to its words, and
`ValidationFinding` carries no key by design. Its doc sends the reader to "the
exception's message" for which cell is meant (`pncad.pyi:389`), and here nothing
is raised, so there is no message. dm1's seven instances come with 48 values
that never say which parts touch, where Rust has `census_finding_solids`, and
the refusal used to print the entities. The report has `instances`, one row for
each solid, that a pair of places could point into. *Read, sure; I did not build
the wheel.*

**M2. MINOR. No test holds "or that names no two solids, refuses".** A mutant
that lets such a finding through passes all 62 tests I ran it on (`nosolids`).
The PR body, the crate header and `gate3_findings`'s doc each promise it, and
the unit test beside it covers only one solid named twice. *Demonstrated, sure.*

**N1. NOTE. The crate header now says two things of the aggregate gate.**
`crates/step-import/src/lib.rs:102-105` says that neither gate "holds an
opinion" and that an escalated verdict "refuses like any other", and `:1570`
gives `gate3` "the same no-opinion contract as `gate`". `gate3` now sorts by
which solids a finding is about, and an escalation between two solids does not
refuse. The bold "The aggregate gate is tier 3′" (`:116`) opens a paragraph that
ends by shipping a body at tier 3. *Read, sure.*

**N2. NOTE. Two counts and one doc went stale.** "The four record lists" is said
in `pncad.pyi:6693`, `value.rs:3269`, `crates/pncad/src/prelude.rs:717` and
`test_binding_census.py:1023`, and none mentions the fifth list.
`ValidationFinding`'s doc says "findings come off a refusal" and that
`Body.validate*` is the one door that reports many (`pncad.pyi:333-340`).
*Read, sure.*

**N3. NOTE. Two older lines of `gate3_findings` have no test.** Dropping the
flush door's findings, or its rows, survives (`noflush`, `norows`). Both lines
were there before. In 1,500 random pairs that door gave rows five times, and
never a finding. *Demonstrated, sure.*

**N4. NOTE. 11835's body should name `record_at_rest`** among the readers.
*Read, sure.*

## Style

Exercised: Q1 to Q5 and Q8. Q6 and Q7 gave nothing.

**S1 (Q4), matters most.** The closed dm1 row says that the part called the
l-bracket in `r1_dm1_probe` is the bolt. The same PR edits that file and leaves
the name in the test `the_l_bracket_alone_adopts_its_reversed_slit` (`:286`), in
its helper (`:139`), and in the header and the asserts. A reader of the test
does not see the row. Confidence: sure.

**S2 (Q4).** `r1_dm1_probe.rs:31` calls its row "the suite's only unconditional
import of FULL dm1", and eight lines later says that `tier_gate` imports the
file at three bands. `wild.rs` now reads it as well. The test keeps the name
`dm1_no_longer_refuses_at_the_instancing_gate`, though it now holds a volume and
a list of findings. Confidence: sure.

**S3 (Q3).** The tests of the new file ask that some finding exists, and none
asks how many, or that they are the native ones, though the module header says
that a file's solids are an assemble's operands. The mutant that keeps only the
first finding is caught by two tests, and the one that drops every unrecorded
touch by dm1 and the unit test alone. Confidence: likely.

## Mutants of 11836

On 62 tests at ε 1e-9: this change's, `tier_gate`, `r1_dm1_probe`, `wild`,
`freecad`, the `gate3` rows and those near them, slow ones included. One more
test, `the_import_loop_calls_the_per_part_policy_around_its_per_solid_gate`,
reads the source and fails on the switch itself, so it is left out.

| mutant | killed by |
|---|---|
| accept every finding; accept where any is between two; accept one solid named twice | `a_finding_inside_one_solid_refuses` |
| accept a finding that names no two solids | **survives** (M2) |
| refuse every finding | 8 tests |
| hand back an empty list | 6 |
| only the first finding | 2 |
| no unrecorded touches | 2 |
| skip the gate of each solid | `r1_multisolid_cannot_smuggle_an_inverted_solid_at_any_position` |
| no flush findings; no flush rows | **survive** (N3) |

## Tests run, and not

- At the head, 25 tests of this change, `tier_gate`, dm1 and the `gate3` rows
  pass at 1e-6 and 1.37e-12. At 1e-9 the other 61 pass with the switch
  in and off, and the source-reading one passes at the head. `topo`'s three new tests pass.
- Not run: the Python suite, `sweep`, `editor-core`, the rest of `step-import`,
  and the third-party files that are not committed.
