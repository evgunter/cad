# Second look at PR 11529, at `044744e005`

Base: `main` at `dff6e10e16`. I built `9c59faf75d`; the head changes two doc links after it.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 5 NOTE, 3 style. Both of my
MAJORs are closed. Three of the MINORs are corners that I made by hand, and none is in
a committed file. The fourth is a conflict with `main`.

Paths are under `crates/step-import/src/entities/`.

## 1. My six findings

| Finding | Now | By my probes |
|---|---|---|
| MAJOR 1, a shape as a complex record | **closed** | all of the first report's items refuse in both forms |
| MAJOR 2, a representation by its name's ending | **closed** | a linked tessellation with accuracy parameters imports, as `Linked`; three presentation kinds, a drawing's model and a made-up kind are read and never refuse |
| MINOR 1, items that are no shape | **closed** | all 20 import; `DIRECTION_` and `PLANAR_SHAPE_REPRESENTATION` too |
| MINOR 2, a drawing refuses the file | **closed** | no unit, inches, and a camera's usage all import |
| MINOR 3, two false reasons | **closed** | both files refuse, rightly: each lacks a copy |
| MINOR 4, miscounts | two of three **closed**; the third is withdrawn (section 3) | |

NOTE 1, 2 and 4 are closed too: 4,000 parts take 0.03 s, as on main. NOTE 3 stands
as stated: `PARAMETER_VALUE(1.)`, placed once, refuses.

My first probes for MAJOR 2 had a stray triangulated face in every file, which now
refuses for itself. I ran them again on files without it.

## 2. The new model on ordinary assemblies

**It holds for the usual layouts.** These import as on main, with the right number of
copies: a part whose axes and solids are in two tied representations; sub-assemblies
used one to three times; linked or not; occurrences in either form of the record;
`COUNT_MEASURE(2)` with and without the point; a part tied to its holder with no
transform; a part whose shape is in another file. One placement short refuses in each.

Neither main nor the head imports a pair written assembly first, or a part whose
placements name its axes' representation. This PR changes nothing there.

### MINOR 1 (sure, DEMONSTRATED). A part whose shape is reached in an unlisted way is still lost, and the report says something false

`said/uses.rs:88` and `:91`, where `Ties::of` takes a part's shape from two records by
name, each in its simple form. In these four files the part is used twice and placed
once, and the placement is linked to its use. One cube comes back:

- the `SHAPE_DEFINITION_REPRESENTATION` is a complex record;
- the `PRODUCT_DEFINITION_SHAPE` is a complex record;
- the shape is stated by a plain `PROPERTY_DEFINITION_REPRESENTATION`;
- the occurrences use another definition ("view") of the same part.

Both uses are reported as `NoShapeRead`, which the docs and the PR body explain as "the
result is without that part". The cube is there, and its second copy is what is
missing. With both copies placed, the same two rows appear over a right result. So a
caller cannot tell the two apart.

This is the P0 row's own fault in four rarer spellings, now with a misleading line in
place of none. I do not know of a writer that uses them (unsure). The linked placement
shows that the part has a shape in the file.

### MINOR 2 (sure, DEMONSTRATED; how common is unsure). A sub-assembly that has no shape of its own refuses, where main is right

`said/uses.rs:339`: `ties.may_be(edge.into, of.whole)`. The root uses S once, S
uses the cube, S has no representation, and the cube's placement is put into the root's
and linked to the cube's use. Every use is accounted for, and S has nothing that a
placement could be put into. The head says that it "states no placement for 1 of
them", which is not so. Main gives the cube at its place. With S used twice and one
cube placed, a refusal is right.

### MINOR 3 (sure, DEMONSTRATED). One use with two placements comes in as two copies, with nothing said

One `NEXT_ASSEMBLY_USAGE_OCCURRENCE` is one copy. With two placements linked to it, two
cubes come back and `passed_over` is empty. Main does the same, and my first report let
it pass. But the module now says that a link to a use is that use's, so this result has
one more part than the file's uses, by the PR's own reading. A writer that states one
use for each kind of part and a placement for each copy would mean two, so I would not
call a refusal right either. What is missing is a line that says it.

### MINOR 4 (sure, DEMONSTRATED). The branch conflicts with `main` in code

`entities.rs`, in `report_placement` and where a placement's pair is read. `main`
rewrote both: a placement is now built by `placement_motion`, each kind of move has its
own row, and the crossed pair is reported otherwise. This PR moved the same lines into
`placed_pair`, which `lies_on_itself` also calls. So the merge has to be written, and
the suites run on it. What the author and I ran is without it.

## 3. Two uses, both placements linked to the first

**The refusal is right, and I withdraw that part of MINOR 4.**

- **What the file means.** A use is one copy of the part. The link is the only record
  that says which use a placement is of. Taken as written, the first use stands in
  two places and the second in none, which describes no assembly. To read two copies
  out of it, one has to decide that one of the links is wrong. That is the likelier
  slip, but it is a guess, and the file does not say it. So it has no one plain
  meaning.
- **Counting the spare link would hide a real loss.** A file that states one placement
  twice, and forgets the other copy's, has the same counts.
- **How likely it is.** I know of no writer that does it. OCCT's writer, by its own
  comment, supposes one such link for each copy. A reader that goes from each use to
  its placement would show the second copy wrong, so a writer with this slip would
  likely be found out. I could not read OCCT's reader to confirm that.
- I had no copy of ISO 10303-41, so this is from my knowledge of the schema and not
  from its text.

Two things follow. The message's last words, "the assembly would come back with a part
missing", are untrue for this file: both would come back. And the same contradiction
with a single use imports unsaid, which is MINOR 3.

## 4. What imports otherwise than on main

**Committed files: none.** Every file in the two crates' fixture folders (152, at its own
uncertainty and at 1e-6) prints the same result on both trees, at 1e-9, 1e-6 and
1.37e-12, the report aside. The same three files report something. Their reasons are right.

**My probe files that main imports and the head refuses:**

| File | Right to refuse? |
|---|---|
| a surface, face, solid, triangles or moved copy, in a shape's representation | yes |
| a body or shell in no representation | yes; for one loose triangulated face, see NOTE 1 |
| a tessellation linked to nothing, in a shape's representation | open, disclosed, has a row |
| a plane loose in a shape's representation | disclosed; I have no evidence |
| a part or a sub-assembly placed fewer times than it is used | yes |
| two uses that cite one placement | yes: the two would coincide |
| two products of one representation, one placement | yes |
| used in the root and in S, both placed in S | yes: the file contradicts itself |
| two or three placements linked to the first of two uses | yes (section 3) |
| a part mapped where its own representation has it, and placed elsewhere | yes |
| a second top assembly that uses the part and does not place it | yes |
| a use for each copy, and a counted line for the same copies | as the rule says; NOTE 2 |
| a quantity of 1.5, 0, a mass, or `PARAMETER_VALUE(1.)` | as the rule says |
| **a sub-assembly of no shape, its part placed into the root** | **no: MINOR 2** |

Nothing that main refuses now imports, among my files.

## NOTE

1. **A loose triangulated face refuses, and a loose face is said** (`Unheld`). Neither
   encloses anything. `said.rs:442`. DEMONSTRATED, sure.
2. **A counted line beside a use for each copy** counts the copies twice and refuses: "uses
   the part 4 times". A list of parts may be stated so; I have seen none (unsure).
3. **Two of the twelve faults that I put in turn no test red.** Dropping
   `standing.all_in_place(into)` (`said.rs:291`) is one: a mapped copy in a representation that the assembly moves.
   Dropping `ties.may_be(edge.rep, of.part)` (`uses.rs:339`) is the other: a placement of
   one part linked to another part's use. The other ten are caught. DEMONSTRATED, sure.
4. **A solid of an unlisted kind now imports with a line**, `Unknown`, where it used to
   refuse at `a8e34dc784`. It is disclosed, and main says nothing. A caller that
   ignores `passed_over` gets a body that may lack a part.
5. **The hosted run has tested nothing yet.** It is a draft: only the change filter and
   the merge ref ran. The author's local suites cover `step-import` at the three ε;
   of `pncad`'s suite only 39 tests picked by name are listed. The full gate has to run
   before it lands.

## Style

Exercised: Q1 to Q8. The first matters most.

1. **Q5 (sure).** `StepImport::Solid::passed_over` (`lib.rs:1075`) still says that what is
   listed "changes nothing in what is returned". `NoShapeRead` says that the result
   lacks a part, and `Unknown` that nobody knows.
2. **Q1 (likely).** The product that a representation is of is now worked out in
   `Ties::of`, by two keywords, while every other question of kind is answered in
   `kinds.rs` over all the records of an instance. MINOR 1 is what that costs.
3. **Q4 (sure).** The module docs of `uses.rs` say that a use with no placement refuses
   "except where it is the part's one use". A use of a part with no shape read is the
   other exception, and it is the one that hides MINOR 1.

## What I ran

My first report's probes and some 130 new files on both trees at 1e-9; the fixture files
at the three ε; the author's 22 tests under twelve faults.
Not run: the suites, clippy, `pncad`, `pncad-py`, the docs gate. Probes and faults:
`second-probes.patch` and `second-mutants.patch`, on `9c59faf75d`.
