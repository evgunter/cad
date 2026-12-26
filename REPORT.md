# Review of PR 10225, "A profile may bound several regions" (full, H)

Frozen head `1a346b82d746b36e1379439610725eca20df3686`, base main
`2fbbdaef7aa`. Probes, mutants and this report are on
`newverbs/review-regions-qkzvtw-probes`.

## Verdict: APPROVE-WITH-FIXES

The geometry and the naming hold. In what I built I found no wrong region,
no unsound solid and no name that moved to another cap. What wants fixing is
one test that this head turns red and the PR does not mention (M1), two false
sentences (M2, M4), tests for the mutants that survived (M3), and a decision
on what text will need (M5). I found no MAJOR.

The verdict rests on my own runs. The hosted gate has not run on this head:
its one check run is `merge ref`, which failed on the conflict with main.
The PR still has to be merged with main (7 files conflict) and pass the gate.

## Findings

### MINOR

**M1. The PR turns a test red and does not say so.** DEMONSTRATED.
`name_words_corpus::every_corpus_name_reads_apart_and_forwards_within_the_refusal_budget`
(`crates/editor-core/tests/name_words_corpus.rs:102, 117`) passes on the base
and fails on the head, dev profile, ε 1e-9. `NAME_WORDS` totals go from 46,088
to 46,100 and from 321,936 to 321,948, and `SAID_DIGEST` from
`0x79d0b5fc4e54e156` to `0x2893395f305fdf14`. Four cap names of `plate_param`,
a plate with a hole, now say "the end cap over loop 0 of …": three words each,
twelve in all. With those words taken out (mutant E5) the old pins pass. The
words follow `over_region`'s doc, so the pins are what is stale. The file says
that the PR which moves the digest says which words moved, and the PR body
does not. nextest's default filter leaves this test out, and the slow tests
that the PR body lists were chosen by "region, revolve, digest, golden and
interval", which its name does not match. As I read `ci.yml` (643, 740), a PR's
gate runs only the slow tests that its diff adds or edits, so main would first
see this in the nightly. Other slow tests outside those words may have moved
too; I did not run them all.

**M2. There is a third kind of edit that takes a region's cap, and the text
says there are two.** DEMONSTRATED (claim 5).
`crates/editor-core/src/names/README.md:254-261`, and "Two kinds of edit
still rename a cap" in the PR body. The cap goes whenever the loop's depth
turns odd, not only when "a *new* loop is drawn round the region":
- plate, hole, island: delete the hole, keep the island's steps. The island
  becomes a hole and its cap is gone. A shell opened at that cap then fails:
  "the end cap over the loop the profile step … opens … no longer resolves";
- move a small region into another by a value edit: its cap is gone;
- grow or move an *existing* loop round a region: the same.

In the first case the edit reports no strand (the maintenance list has none),
so whoever deletes the hole learns of it only at evaluation.
`ProfilePartition::openings` (`program.rs:1263`) says that is intended. The
old name always vanishes and never lands on another cap, so this is a false
statement and not a wrong selection. Probe: `regions_editor_probe edits`.

**M3. Ten of 24 mutants survive every test I ran against them.**
DEMONSTRATED; the scope of each run is under claim 11. The ones that matter:
- **E1**, the block member dropped from a region's name
  (`eval/anchor.rs`). With it, `each k { circle(..) }` with no plate round it
  fails to evaluate with `Naming(Duplicate)`. No test draws a block whose
  copies are regions.
- **S4**, every region's cap joints taken from the first region
  (`revolve/partial.rs:239`), which is the origin that a caller gets for the
  second region's caps.
- **E10**, a path sweep's start and end cap names swapped; **S5**, a pocket's
  `loop_index` fixed at 0; **E9**, a cap's words without the block member;
  **E7**, the member in a cap's region not rewritten when members are
  re-indexed.
- **E3, E4**, the region left out of the digest that keys the evaluation's
  memo (`eval/mod.rs:11643`). I could not make E3 give a wrong body: two
  shells of one word opened at different letters came out right, together
  and one evaluated over the other.

**M4. The sweep README gives a false reason that path-swept regions stay
apart.** DEMONSTRATED. `crates/sweep/README.md:57-61`: "a sweep keeps them
apart: an extrude and a path sweep because they carry the plane rigidly".
Rigid carriage keeps them apart at one station, and not between two legs.
Two discs along line 10, turn 270° about x = 5, line 12 build two solids that
run through each other and through themselves. Tier 3 says Ok, the volume
counts the overlap twice (62.3), and intersecting the body with a block
refuses. One disc on that path already built through itself
(`work/lathe/self-overlapping-spines-build-and-validate.md`), so what is new
is the sentence, and two solids in place of one. Rectangles on that path
refuse, one region or two. Probe: `regions_probe cross`.

**M5. The cap name has no room for several regions opened by one step, which
is what text will be.** BY-INSPECTION (claim 10). `RegionRef::Drawn { step,
member }` (`names/role.rs:898`). The profile README's V4 plans text as one
form that draws several loops, and the text row says that a piece's name
needs a number for its glyph. Every letter of such a step opens on the same
step with the same member, so their caps would share a name, which refuses as
`Duplicate`. The name then has to change shape again, and every saved file
that holds a cap with it. Either leave room now or say so in the text row,
which this PR unblocks and does not mention it.

### NOTE

**N1. "Before anything else" is not true of the skins' refusal.**
DEMONSTRATED (claim 3; this corrects the dispatch). A loft of two-region
sections given one placement too few, degree 0 or degree 5 refuses for that
(`loft.rs:1045`, `skin.rs:1769`). A station sweep refuses first for degree 7
and for a path of no length (`skin.rs:2539`). The PR body's "before any
count" is wrong too, if it means the section or degree count. Nothing is
built in any of these, and once the other fault is mended the caller gets
`SeveralRegions`, so the order does no harm.

**N2. The boolean, and not this PR, is what a page of text will wait for.**
DEMONSTRATED (claim 10). Release build, squares on a grid, on a loaded
machine, so read the growth and not the seconds:

| regions | validate | extrude | full revolve | engrave (one cut) | cut through |
|---|---|---|---|---|---|
| 50 | 0.012 s | 0.067 s | 0.16 s | 1.1–1.7 s | 6.7 s |
| 100 | 0.047 s | 0.14 s | 0.34 s | 7.4–7.6 s | 54.7 s |
| 200 | 0.11 s | 0.27 s | 0.67 s | 60 s | not run |

What this PR adds grows about in step with n. The cut through grows about
eightfold per doubling. At 100 regions the one cut is slower than 100 cuts
one after another (7.4 s against 5.1 s), so "extruded once and cut once"
stops being the cheaper way. The PR changes nothing in `crates/topo`. I found
no row for it, though I searched only briefly, and it wants one before text.

**N3. An island's top rim cannot be filleted beside a flush ring.**
DEMONSTRATED. A 2 × 2 island, 1 from the ring round it, r = 0.1: "a face the
blend does not round cannot be certified clear of the material its band
removes (margin −1.2e-8 m …)". It builds when the island is alone or 0.3
lower. The same two shapes swept apart and united refuse with the same text,
so the blend is at fault and not this PR, but this PR makes the pose
ordinary. The ring's outer rim and a disc's rim beside it do build.
`work/bypiece/a-fillet-reaching-a-neighbouring-piece-…` is near, but covers a
concave band that does reach its neighbour. Probe: `regions_probe fillets`.

**N4. `NestingContradicted` guards only odd depth.** DEMONSTRATED on a record
made by hand. `structure.rs` `nest`: a loop inside two loops that are apart
is accepted as a region of its own, though that is no nesting either. The
error is documented for odd depth alone, but its reasoning ("verdicts that
say this contradict each other, and no region is made from them",
`validate.rs:749-753`) covers both. No validation reached it in about 8,700
forests. `wrong_among`'s doc, "Every check reads a loop alone, or two against
each other", is also untrue of this check, which reads several.

**N5. Which contact a refusal names depends on the written order**, where a
profile has more than one: a trio that touches and crosses names a different
pair in each order. The refusal itself does not change. This is not new.

**N6. In a document that uses a word as a part, its letters' caps read
alike.** BY-INSPECTION. `names/words.rs:1024` leaves the region out where the
speaker's document lacks the feature. The module doc discloses it. The names
stay distinct; only the sentence is the same.

## The claims

1. **Depth decides, read right: HELD.** An oracle that shares no code
   (sampled outlines, winding number) over random nested forests of lattice
   U-shapes and stars with bulging arcs, in random order and sense: 2,950
   forests at ε 1e-9, 2,924 at 1e-6, 2,851 at 1.37e-12, up to 7 deep, about
   a third with an island. No wrong region and no refusal. 4,382 pairs that
   touch or cross: none accepted. A diamond's tip k·ε from a straight or a
   bulged wall: refused for |k| ≤ 9, right for |k| ≥ 11, never guessed.
2. **One sound solid per region: HELD for what I built**, M4 apart. Extrude
   (straight, slid), full, half, −half, 1 and 5.9 rad revolves, a path with a
   turn; rings with an island and a satellite; a C, a ball and a block on the
   axis with a torus off it, in both orders; regions left of the axis. Each
   matched its own closed form, tier 3, solid count, watertight mesh and STEP
   solid count. Cut, common and union with a plate matched too. Fillets: N3.
   Tubes were read, and not probed.
3. **Skins refuse typed: HELD, except "before anything else"** (N1). The
   count is right, and "skin each region from a profile of its own" builds
   for each region, at the loft and at the station sweep. I did not unite
   the results.
4. **Order decides no name or verdict: HELD.** 120 orders of five loops give
   one volume, and a loop's cap keeps its name under a swap. See N5.
5. **Two kinds of edit rename a cap: BROKEN** (M2). Splitting a region,
   merging two, deleting the outermost loop and giving one loop's ids to
   another outline behave as the README says. A part used by another
   document: not reached.
6. **A selection keeps its cap: HELD** through a cut, a save and load, a row
   of three copies, a block of four regions, and a shell opened at one
   letter. Main's own old `golden.cad`, `die_composed_tour.pncad` and pick
   golden each refuse typed, with line and column, and say to regenerate the
   file. A selection through a part: not reached.
7. **No first-loop reader left: HELD, by two searches of another shape**:
   every way to take a first or later element of any loop, ring or outline
   list, every `loop_index` and `outer`, the first-loop prose, Python, the
   demos and the excluded roots. What is left reads a single chain, a face's
   loops, or a section already held to one region (`wrap.rs`). Main's new
   code adds no such reader. It does add uses of the old one-argument
   `RoleSeg::Cap(end)`, which will stop the merge compiling.
8. **One region gives what it gave: HELD.** 40 bodies (five profiles, one
   with its holes written first, through eight sweeps) have a byte-identical
   whole-body `Debug` dump on base and head at all three ε. I did not repeat
   the PR's own comparison of names and pins.
9. **`wrong_among`'s exception is rightly gone: HELD, by inspection.** What
   refuses a set of loops is a loop or a pair of them, and it stays when
   loops are added. No test I ran in `profile` calls it: with its
   renumbering removed (P3), that crate's 116 selected tests pass.
10. **Bears what comes next: PARTLY.** Cost is linear in what this PR adds
    (N2). Which loops make a region is answered in one place, `nest`, but two
    kernel-built sections write "0 is the outer, the rest are holes" by hand
    (`loft.rs:1828`, `revolve/tube.rs:535`). The name will not carry text
    (M5). Spline segments: not reached.
11. **The tests can fail: PARTLY** (M3). 24 mutants, 14 killed.

   Each mutant changes one thing and is switched on by an environment
   variable, so one build served them all. `review/mutate.py` holds them.

   | mutants | what ran against them | killed | survived |
   |---|---|---|---|
   | P1–P5, nesting and refusals in `profile` | 116 tests of `profile` | P1, P2, P4, P5 | P3, `wrong_among` does not renumber |
   | S1–S9, sweeps and skins | the PR's 20 several-region tests of `sweep` | S1, S2, S3, S8, S9; S6 by an editor-core test | S4, S5, S7 |
   | E1–E10, names in `editor-core` | its 29 several-region tests, 49 of its unit tests, 139 tests of names, words, labels, golden digests, split and inline | E2, E5, E6, E8 | E1, E3, E4, E7, E9, E10 |

   S7 drops a refusal (`HoleTouchesAxis`) that I believe no valid profile
   reaches, so it is no gap. E3 and E4 also passed 22 tests of keys and
   digests, and E3 the 112 unit tests under `eval::`. The test that M1 names
   is red without a mutant too, so I counted it only where its numbers moved
   further (E8) or went back (E5). `a_large_table_of_names_alike_…` missed its
   time limit under E8, E9 and E10, on a machine that was also compiling. I
   put that down to load, and did not run it again.

## Deviations

- Disclosed: every cap's spelling changes, one region included; skins refuse;
  a pattern cannot pick one region's cap, filed as
  `work/refs/a-pattern-cannot-pick-one-regions-cap.md`; the tess-budget row
  may move.
- SILENT: the moved words pin (M1); the third kind of edit (M2). The `wrong_among` row is closed by a
  test of `Profile::validate` and not of `wrong_among`; its closing note says
  so, and the PR body does not.

## Scores

- **Idiom and structure: 4.** Regions are a type, `nest` is the one rule, and
  the stored record cannot disagree with what is read off it. Against that:
  the two hand-written section regions and `lay_lamina`'s unchecked "between
  them name every one".
- **Test quality: 3.** Strong on nesting, volumes and which solid owns which
  wall. Weaker on names: six of ten editor mutants pass everything I ran, and
  one existing test was left red.
- **Honesty of docs and comments: 3.** Limits and failures are disclosed with
  care. Three claims about this change are false as written (M2, M4, N1), and
  the list of failures leaves one out (M1).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 is under Deviations. Q8 only
in part: I read the changed files' surroundings, and not each file whole.
**The ones that matter most are 1, 2 and 3.**

1. **`crates/sweep/src/loft.rs:1828`, `crates/sweep/src/revolve/tube.rs:535`**
   (Q1, `sure`). Both write `RegionLoops { outer: 0, holes: (1..n).collect() }`.
   This is the "first loop is the outer" premise that the PR sets out to
   remove, twice, by hand. It is true at both. The class is a kernel-built
   section that has loops and no `ValidatedProfile`.
2. **`crates/sweep/src/swept.rs` `lay_lamina`** (Q2, `likely`). "`regions` …
   between them name every one" of `loops` is stated and not enforced. The
   handles start as empty vectors, so a loop that no region names would leave
   an empty chain. `full.rs` checks the same thing with an `unreachable!`, so
   the two sweeps treat one invariant in two ways.
3. **`crates/editor-core/src/names/words.rs:1024` `over_region`** (Q7,
   `likely`). Four cases return an empty sentence for different reasons, and
   a reader cannot tell "one region" from "I may not say which". That is how
   the two caps of N6 come to read alike.
4. **Comment lines left unwrapped by the edit** (Q2, `sure`). For example
   `names/role.rs:3010` (125 columns), `validate.rs:1467`,
   `emit_sweep.rs:1057`, `revolve/mod.rs:480`, `revolve/partial.rs:34`. There
   are 16 over 80 columns in `src`, all from a phrase replaced in place.
5. **`crates/editor-core/src/verbs/sweep.rs:7`** (Q4, `sure`). "one validated
   profile in, one solid out" is no longer so. The PR's search was for "outer
   first" and "loop 0", so the class it missed is prose that says one *solid*
   or one *cap* per sweep.
6. **`crates/profile/src/validate.rs:1050`** (Q5, `unsure`).
   `NestingContradicted` advises drawing the loop "nearer the origin or
   larger", and `SliverLoop`, just above, "nearer the origin or smaller". I
   could not tell what a larger loop does for contradictory verdicts.
7. **`crates/sweep/src/loft.rs:213, 486, 520, 535, 547, 561`,
   `strut.rs:199`** (Q4, `likely`). "canonical order (the outer first)" is
   still true, but only because a section is held to one region. Everywhere
   else in this PR the canonical order is region by region.
8. **`a_profile_of_several_regions.rs`,
   `a_loop_drawn_round_a_region_takes_the_cap`** (Q3, `likely`). It checks
   which caps the table holds, and not what a feature holding the old name is
   told. The nesting tests use rectangles and circles alone, so a
   containment fault at a concave or bulged outline would pass them. My
   oracle found none.

## What I ran

Started 2026-12-26 13:43 UTC, reported 15:04 UTC. About 50 minutes of
that went mostly to waiting on builds and the one build slot, and I read and
probed meanwhile. 4 cores, dev profile, ε 1e-9, unless said.

- Probes, all on the branch: `regions_nest_probe` (claim 1, three ε),
  `regions_probe` (builds, readers, path, cross, fillets, skins, nest; timing
  and cuts in release), `regions_editor_probe` (edits, through, families, old
  files, memo, words said), `one_region_dump` (40 bodies, base and head,
  three ε).
- Tests on the unmutated head: `sweep` 20, `profile` 116, `editor-core` 29 +
  49 + 112 + 22 passed, and 138 of 139, the one failure being M1's. That test
  passes on the base. Of a wider sample of 327 `editor-core` tests I stopped
  after 17, all of which passed.
- Mutants: 24, as under claim 11.

**What I did not run**: any crate's whole suite; the whole slow set, so there
may be other moved pins like M1's; `editor-core`'s tests at the two other ε;
the viewer, the Python suite, the demos and clippy; a merge with today's main;
P3 against the viewer or `editor-core`; tubes; a selection through a part;
more than 200 regions.

I saw nothing of the other reviewer's. Nothing of mine is still running.
