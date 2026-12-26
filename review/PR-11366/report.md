# Review of PR 11366 at `68abd2e657`: each length and angle in its own representation's units

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 6 NOTE, 8 style.

The core is right. In 400 random assemblies of my own, every copy stood where the
closed form puts it, to 2e-12 mm, at the three ε. The base (`2c82a2e543`) refused 277
of the same files and misplaced 117, unreported. Every committed STEP file gives an
identical result on both builds. Two kinds of file that main imports correctly now
refuse, and the PR body does not say so (MINOR 1 and 2).

ε is 1e-9, 1e-6 and 1.37e-12.

## Findings

**MINOR 1. A holder's context is now held to the part's rules, so a file that
main reads correctly can refuse for a unit that nothing in it uses.**
`crates/step-import/src/entities.rs:3106` (`context_units`) and `:442` (`representation`),
asked from `item_defined_transformation`. Sure. DEMONSTRATED. A cube in millimetres, placed
in a holder that also states millimetres, imports on the base and refuses here when
the holder's context adds any of these:
- a mass, time or ratio unit, or a prefixed radian ("the subset covers SI metres ...");
- two plane-angle units, although a placement states no angle.

It refuses as well when the holder is a `SHAPE_REPRESENTATION_WITH_PARAMETERS`, since
`representation` takes only keywords that end in `REPRESENTATION`. The body lists its
new refusals, and none of these is there. A context may list units of any quantity as
far as I know the schema, so such a file would be valid. I know of no exporter that
does it for a holder alone. Where parts share the context, the base refused too.

**MINOR 2. The bound counts placements along each path and is reasoned as copies.**
`entities.rs:3577` (`ASSEMBLY_PLACEMENTS`) and `:3465`. Sure. DEMONSTRATED. 512 cubes
under 130 further holders refuse at once; the base imports them in 1.0 s. One cube
65,537 levels deep refuses, where 65,536 takes 0.6 s here. The reason beside the bound
is the time that copies take, which goes as their square. The count is copies times
depth, so at eight levels the bound is 8,192 copies: by the author's own figures some
200 s, not hours. The refusal's advice, "each place fewer copies", does not name depth
either. The walk costs little for each placement, so depth is not what is slow.

**MINOR 3. Two of the bound's rules, and the angle half of "read again where the
units move", can break with the tests green.** Sure. DEMONSTRATED by mutant. With all of
`each_length_is_read_in_its_own_contexts_unit`, `each_part_is_read_at_its_own_uncertainty`
and `part_bands` passing, I could:
- count a representation of several solids as one;
- never add up the counts of two parts, so that each has the whole bound;
- keep a surface's reading when only the angle unit moves. A cone shared by a part in
  radians and one in degrees would then be a wrong cone, unreported.

**NOTE 1. The cycle check comes first within one part only.** `entities.rs:3465`. DEMONSTRATED. If an earlier part is over the bound and a later one is in a cycle, the
file is told of the bound; the base told it of the cycle. Either is a true refusal.

**NOTE 2. The two kept maxima and one half of the "not listed" rule are untested.**
DEMONSTRATED by mutant: `report_placement` keeping its first move, a curve promotion keeping
its first residual, and the pair's *first* placement not being checked against its list.

**NOTE 3. A curve that two parts read as two kinds has one record.**
`entities.rs:1500`. BY-INSPECTION, likely. It is keyed by the curve and keeps the larger
residual, so its `kind` is that of whichever reading fits worse. Surfaces now get a report
for each reading. The base kept the last reading here, so neither tells both.

**NOTE 4. A solid that a second representation holds in no unit is told that it is held "in
two different units".** `entities.rs:3081`. DEMONSTRATED. It is right to refuse. The base named the
context that lacks the unit, which is what a reader has to mend.

**NOTE 5. "Not listed" turns on exact equality of the two factors.** DEMONSTRATED. An inch
stated as 25.4 mm and as 0.0254 m are one unit, and an unlisted placement imports. An inch of
25.4000000000001 mm is another, and it refuses. The refusal is safe.

**NOTE 6. The hosted run covers nothing.** The PR is a draft, so only the change filter ran, and
its "gate ok" says nothing of the tests.

## The claims

| claim | answer |
|---|---|
| 1. no value in another representation's units or band | **Holds.** By reading: `as_length` and `as_angle` are the only doors, and they read `units` alone. `as_real`'s other uses are weights, knots, a vector's magnitude, unit factors, and an uncertainty in its own record's unit. `read_in` has four calls: a solid, a curve set, and the two halves of a pair. None is inside another, and nothing is read after the last. An early return ends the import. The three things kept between parts are dropped where units or band move; a shell's own edges and points are local to it. |
| 2. first in `rep_1`'s, second in `rep_2`'s | **Holds.** 400 random trees: one to four levels, seven units (foot on inch, inch from metres, micrometre), a random rotation and origin on both placements, one or two copies a level, either placement first in the file. 0 wrong and 0 refused at each ε. The order agrees with a STEP guide's text as a search quoted it (below). |
| 3. files that import on main import the same | **Fails for MINOR 1 and 2.** Holds for the 147 committed files, each read at its own uncertainty and at 1e-6 m: the printed form of the whole result is identical at the three ε. The other new refusals: next table. |
| 4. the count | **Linear**: 200,000 levels in 1.6 s, reading included, against 104 s on the base. **Exact**: 65,536 imports and 65,537 refuses. It saturates by `saturating_add` and `saturating_mul`. **Cycle first**: within one part (NOTE 1). **2^16**: the reason is about copies (MINOR 2). |
| 5. the tests go red | **Hold for both plants.** Units kept from the first representation: 8 tests fail. Both placements in the holder's units: 1. Both in the part's: 6. Cached readings kept: 1. See MINOR 3 for what stays green. |
| 6. our own export | **Holds**, and has no assembly to read. The writer states metres and radians in one context and puts every solid in one representation, with no placement. The round trips pass. |

**Could a real translator write what now refuses?** I could not open the standard or any
exporter's source from here. What is marked *memory* is unchecked.

| refusal | doubt |
|---|---|
| a holder with no length unit | It imported before. I would not expect it: exporters give each shape representation a full context (memory). |
| two length units in one context | The base refused it for a part, and now it covers a holder. The schema gives a set of units, and I know of no rule there that forbids two lengths (memory). |
| a solid held in two units | The base refused it too. |
| a placement not listed, between two units | **The one to watch.** Open CASCADE's reader is said to handle pairs whose placements are listed the wrong way round, which suggests that files with loose lists exist (memory). In one unit such files still import. |
| a cone with no angle unit | It imported as radians. The refusal looks right, since a guess of radians for degrees is a wrong cone. |

The order rule, in the words of a search summary of ISO/TS 10303-1345, Annex F: `rep_1`'s context is
what the transformation acts on and `rep_2`'s what results, and the two items go in that same order.
<https://steptools.com/stds/smrl/data/modules/item_definition_structure/sys/f_guide.htm>

## Style

Q1 to Q8 were exercised. **Bold** marks what matters most.

1. **The units in force are mutable state behind a shared reference** (Q2, Q7).
   `Resolver::units` with `read_in`. "Read in its own representation's unit or not at all"
   holds only because each reader calls `read_in` first. A new reader that forgets it takes the
   last one's units, and no error follows: the `unreachable!` fires only before the first.
   It works today, with four callers. Sure.
2. **What must be dropped when units move is a list kept by hand** (Q1, Q2). `read_in` clears
   three maps of five; the other two keep a maximum instead. A sixth map would have to be
   remembered. The closed row about reports was this same fault. Sure.
3. A missing unit and a second one are two error kinds (Q1). `MalformedRecord` says the first
   and `UnsupportedUnit` the second. A part without a length unit was `UnsupportedUnit` on the
   base, so its Python tag changes, and the body does not say so. Sure.
4. A representation is recognised in three ways (Q1): `content_roots` by the ending
   `SHAPE_REPRESENTATION`, `resolve_shape` by two exact names, and `representation` by the ending
   `REPRESENTATION` or a complex part. MINOR 1's last case comes from the third. Likely.
5. `units.rs`'s header still says that the cone's `semi_angle` does not scale, that "the file's
   ANGLE scale" does, and "the file's own" factor throughout (Q4). The rest of the crate now
   speaks of contexts. Sure.
6. `context_units` resolves each unit twice where it is no length: `length_factor`, then
   `check_unit` (Q7). The second result decides, and one call would tell the kind. Likely.
7. The bound's name, `placements of a solid by the file's assembly`, and the error's text,
   "the copies ... were not laid out", say two things (Q5). It is MINOR 2 in words. Sure.
8. `chains` built paths and this walk composes as it goes, which is simpler and better. The
   comment on descending order now holds the instance order alone, where a sort did (Q2).
   `an_assembly_that_doubles_...` pins it at two levels. Unsure whether that is enough.

## Deviations

Reported: the four refusals, the cap, the two rows filed. Silent: MINOR 1, MINOR 2 (depth), and the
changed error kind.

## What I executed

- `step-import` on the head at 1e-9, release: 642 pass, 0 fail, 1 ignored.
- `probes.patch`: `r113_random` at the three ε on the head and at 1e-9 on the base; `r113_corpus` at the
  three ε on both; `r113_gallery` and `r113_bound` at 1e-9 on both.
- `mutants.patch`, 15 mutants against the two test files and the `part_bands` units: 8 caught, 7 survive
  (`contralen`, a shared solid's two angle units, is the seventh).
- Not run: the suite at the other two ε, clippy, `pncad` and `pncad-py`, the docs gate.
