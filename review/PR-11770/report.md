# Review of PR 11770: an op settles how the pieces it joins meet

Head `0eae14b0351e77e62735c41701513c002f2a5cde`, compared with its merge-base
`ed92ad72a0b6dde847f54b1d1816c104ca0e5708` ("main" below). Files beside this
one:

- `probes.patch`: the probe, `crates/sweep/examples/joinprobe.rs`. Run it as
  `joinprobe <group> <shard> <shards> [seed count]`. The groups are `common`,
  `random`, `tack`, `ties <0 to 3>`, `wavy`, `keys`, `recs`, `borrow`, `inlay`, `recorded` and
  `cost <clearance>`.
- `point-key-diagnostic.patch`: the change to `unparted` that I used to confirm
  the cause of finding 1.
- `mutants.patch`: the switches behind the mutation table.

## Verdict: APPROVE-WITH-FIXES

One MAJOR has to be fixed before this merges: finding 1, a sound join that main
builds and this head refuses. The PR body already lists it as a known fault
being fixed. The rule is otherwise sound in everything I tried: **no unstated
touch got into one solid.**

## Answers to the questions asked

1. **Does an unrecorded touch still get in?** Not in any body I could build
   ("What I ran"). One way in remains, by reading only: the `stated` gap that
   the PR files as its own row (finding 4).
2. **Is the third question sound, and can it recurse?** I found no
   counterexample. It cannot recurse, by reading: its operands hold one solid
   each, so they join no two solids of one operand
   (`solid_pairs.rs:229-245`). It answers "apart" only when the union completes
   and records nothing. Where that union is itself unsupported it cannot help,
   and clear pieces refuse (finding 3).
3. **What sound thing is newly refused?** Finding 1 (tried at ε 1e-9 only), and
   finding 3 in one cone-and-ball pose at the finest ε. Every other new
   refusal in the comparison is at a gap of 10 ε or less.
4. **The sentence and the names.** The operand's keys are used, except where a cut fuses
   its tool first (finding 2). The sentence names no piece or place (finding 6).
5. **Cost.** Nothing for an op that joins nothing. Otherwise up to about twice
   main's time, and the ratio does not grow with the pieces up to 20 (finding 5).
6. **The changed test.** Its new answers are right. Each of the five scenes that
   now refuse really touches, along a line or a rim circle, by reading the
   scenes. The clear scenes still build and validate.
7. **Simplicity.** The rule is as simple as its three questions. Some of the
   code around it repeats what is already there (Style).

## Findings

### 1. MAJOR. A touch that a shared point key states is refused

`crates/topo/src/census.rs`, `unparted`, the line
`let shared = !face_vertices(body, x).is_disjoint(&face_vertices(body, y));`.
Demonstrated at ε 1e-9. Confidence: sure.

DESIGN `[topology.tiers]` lists a body's ties as "shared edges and vertices,
shared point keys (two vertices the op knows to be one point), and recorded
contacts". `unparted` compares **vertex** keys, so it misses the third kind.

A rod less a crossing rod of its own radius, in one subtract, leaves two halves
that meet at two points. The op gives each point one `PointKey` held by two
vertices, one in each half, and writes no record. Then:

| scene | main | head | head with the point keys read |
|---|---|---|---|
| halves ∪ bar | one solid, clean gate | `JoinedTouchUnsettled` | one solid, clean gate |
| halves ∪ block | one solid, clean gate | `JoinedTouchUnsettled` | one solid, clean gate |
| block − halves | one solid, clean gate | `JoinedTouchUnsettled` | one solid, clean gate |
| enclosing box − halves | one solid, clean gate | `JoinedTouchUnsettled` | one solid, clean gate |
| tube less a crossing rod of its bore, ∪ and − | one solid, clean gate | `JoinedTouchUnsettled` | one solid, clean gate |
| rod less a smaller rod, then less its own, ∪ and − | one solid, clean gate | `JoinedTouchUnsettled` | one solid, clean gate |

This contradicts the row this PR closes ("Pieces that are recorded or read
apart are joined as before") and PR 11653, which says that the same union on
the original halves keeps the record.

- **The cause is confirmed.** With `point-key-diagnostic.patch` every scene
  above builds, and the union's volume is what the halves and the bar give
  (1.72926, from 1.68953 and a bar of 0.08 that they partly cover).
- **The diagnostic admits nothing else that I could find.** At ε 1e-6 its
  answers match head's in all 680 `tack` and `random` runs that I compared.
- **The clean gate is weak evidence here.** DESIGN marks as *Not yet* that the
  sides at a shared point key go unread where the solid holds no record. So the
  volume, not the gate, is what supports the results above.
- **The tests miss it.** `halves()` in
  `an_op_settles_how_the_pieces_it_joins_meet.rs:146` assembles two halves that
  were built separately, which share no key. No scene joins the halves that one
  cut leaves.
- **The README has the same omission.** `crates/topo/README.md`, about line 940,
  says "a record or a vertex that both hold".

### 2. MINOR. The refusal can name keys that are not the operand's

`crates/topo/src/boolean/site.rs:244`, with `nary.rs`, `cut_by_material`.
Demonstrated. Confidence: sure.

A cut may fuse the overlapping pieces of its tool first, and then read the
refusal's keys back into the tool's. For `JoinedTouchUnsettled` only the two
faces are cited, so only they are read back. `solids` and the keys inside
`finding` stay in the fused body's.

With a tool of rods at y = -1.1, -0.5, 0.5 and 4, the first two overlap and
their fusion touches the third. The refusal says
`solids: [SolidKey(2v3), SolidKey(3v1)]`, and `2v3` is not a solid of the tool.
One of its faces is `FaceKey(null)`. The variant's doc (`mod.rs`, about 5554)
promises "keys of that operand", and `SolidsOverlap` in the same file does cite
its solids. Where neither piece is fused, all the keys are right.

### 3. NOTE. Clear pieces refuse where the union of the two alone is unsupported

`solid_pairs.rs:243`, `Ok(BooleanResult::Empty) | Err(_) => false`.
Demonstrated. Confidence: sure of the case, likely of the cause.

At ε 1.37e-12, a ball that clears a cone by 1000 ε (1.37e-9), with both cut from
one block, refuses on head and builds with a clean gate on main (`random`,
k = 29, both cuts, under both seeds: 4 runs). The union of such a cone and ball
refuses `CurvedPierceUnsupported` at every gap that I tried, so question 3
cannot settle them. At clearances of 1e-6 and 1e-3 the same kind of pair builds.

So this is out of reach of ordinary clearances. But the caller is told only that
the touch "could not be read", and the reason, which is that the pair's own
union is not supported, is dropped.

### 4. NOTE. The filed gap in `stated` is real by reading, and I could not build it

`ops.rs`, `settles_the_pieces_it_joins`, the *Not yet* in its doc. Read.
Confidence: likely.

I tried to build two faces that are recorded at one place and touch unsaid at
another: tacks across part of a contact line, half-covered rings, lofted
tables, wavy walls and inlays. Each refused, some of them before this rule was
asked. The row's "no such body has been built" still holds.

Two things about its extent:

- `recorded()` reads any record in the result whose cells lie on the two faces.
  Where a face of the *joiner* has merged with a piece's face, a record of the
  joiner's own touch could count as well.
- Reading point keys, which finding 1 needs, widens the same gap to faces that
  share a point key.

### 5. NOTE. Cost is up to about twice main's

Demonstrated. Confidence: likely, since other jobs were running.

`cost`, release, ε 1e-9: n coped rods on one host, joined by one bar, clearance
1e-3.

| n | main | head |
|---|---|---|
| 1 | 2.27 s | 3.90 s |
| 2 | 5.13 s | 9.09 s |
| 4 | 11.57 s | 19.91 s |
| 8 | 35.64 s | 47.56 s |

Twenty clear rods and a bar take 1.98 s on head and 2.06 s on main, since
question 1 or 2 presumably settles them. A box less a rod, which joins nothing, takes
0.01 s on both.

The PR body's "slowest found", 3.1 to 3.8 s, is not the slowest: at clearance
1e-6 one coped rod took about 12 s on head and a coped tube 20 to 24 s, on a
busier machine. I did not time those two on main.

### 6. NOTE. The sentence says less than the refusal knows

`mod.rs`, about 8001. Read, and the sentences were printed. Confidence: sure.

It says that the operation makes one solid of two pieces of the first or second
solid, with neither piece, face nor place. The finding often carries a witness
point. "Whether they touch could not be read" also covers every finding that is
not `UnrecordedContact`, so two pieces that the census found to interfere would
get it too.

### 7. MINOR. Two parts of the rule have no test

`census.rs`, `unparted`; `ops.rs`, `settles_the_pieces_it_joins`. Demonstrated
by the mutants below, over the 40 tests of the two suites about joined pieces.
Confidence: sure for those tests, likely for the rest of the tree, which I did
not run against the mutants.

- **That a shared vertex states a meeting.** Dropping it fails nothing. This is
  the line that finding 1 is about, so the fix changes code that no test holds.
- **That a finding at cells of the two faces refuses "whatever else states that
  they meet"** (the function's own doc). Treating such a finding like any other
  fails nothing, and neither does letting question 3 answer it.

## What I ran

**Head against main**, on the same scenes. The gaps are 0, 0.5 ε, 5 ε, 1000 ε,
1e-6 and 1e-3, in both orders. "Common" is about 27 scenes of ordinary parts,
"random" is 96 placed pairs over seeds 11 and 23, and `tack` is included too.

| ε | paired runs | newly refused, by gap | of those, main's gate was clean | head / main, total time |
|---|---|---|---|---|
| 1e-6 | 1,495 | 0: 85, 0.5 ε: 84, 1e-6 (= ε): 54, 5 ε: 10 | 157 of 233 | 195 / 176 s |
| 1e-9 | 1,495 | 0: 91, 0.5 ε: 92, 5 ε: 10 | 129 of 193 | 1702 / 1446 s |
| 1.37e-12 | 1,231 | 0: 91, 0.5 ε: 92, 5 ε: 8, 1000 ε: 4 | 132 of 195 | 5758 / 5101 s |

Every difference is a body that main built and head refuses
`JoinedTouchUnsettled`. The four at 1000 ε are finding 3. At 1.37e-12 the
`common` runs hit my 15-minute limit, so 264 runs there have no pair.

**Head alone at ε 1e-9**: every clear common part built or refused for a reason
that is not this rule's, and no touch built. Over 96 random scenes (seed 7),
every pose at 0 or 0.5 ε refused, as did those at 5 ε, and those at 1000 ε,
1e-6 and 1e-3 built, apart from `cone|ball` unions (finding 3).

**Is any other tie stated and not counted?** Not in what I ran, with
`point-key-diagnostic.patch` applied, at ε 1e-9 (`ties`). The ties were the
point keys of one cut's halves, and the records of unions: two rods seam to
seam, two rods side by side, a ball on the ground and an arc prism on its edge.
Each body was joined as made, as an instance, as a moved instance, as two
instances, after a union with a far part in both orders, and after a cut that
trims it. The joiners were bars, some of which divide the tied faces or take in
part of the touch, and a block that the body is cut from.

The operand kept its shared points or records in every form that could be made,
and **none of the 302 joins refused `JoinedTouchUnsettled`**. Two bases say
nothing about the rule: a ring on the ground refuses `CarryRefused` or
`ToolSeatUnread` in every join, and a cone in its seat fuses to one solid. So a
curved seat over an area is not covered. Two solids that share an edge or a
vertex key were not tried.

**The PR's tests.** CI at this head skipped tests, lint and the slow set, since
the PR is a draft. I ran the 40 tests of
`an_op_settles_how_the_pieces_it_joins_meet` and
`an_op_never_joins_two_pieces_that_rest_on_each_other` (dev, ε 1e-9): **40
passed**. I ran no other suite, and no clippy.

**Mutants**, over those same 40 tests:

| mutant | tests that fail |
|---|---|
| nothing is ever `stated` | 1 |
| everything is `stated` | 3 |
| records do not count as `stated` | 1 |
| **a shared vertex does not count as `stated`** | **0** |
| question 3 always says "apart" | 3 |
| question 3 never says "apart" | 1 |
| **question 3 is asked even where the finding is at the faces' cells** | **0** |
| **a finding at the faces' cells is treated like any other** | **0** |

**Not done:** the other suites and the slow sets, clippy, the mutants outside those 40
tests, and the new tests at other values of ε.

## Style

Questions exercised: Q1 (parallel roles), Q3 (can this test fail, by the mutants
above), Q4 (what else cites a changed premise), Q5 (promises not kept) and Q7
(how I would have done it). Q2, Q6 and Q8 were not worked through. The two
that matter most come first.

- **S1. `contact_cells` rebuilds what the record already gives** (matters;
  sure). `census.rs:10442` matches all six kinds of `ContactKind` back into two
  cells. `Contact::kind` (`boolean/records.rs:314`) made that kind out of
  `cells`, which `Contact::cells` (`records.rs:308`) returns. The match on
  `UnrecordedContact` in `left_open` likewise repeats the one in
  `census_contact_row` (about `census.rs:19826`). The class is a hand-written
  map between two spellings of a contact's cells, and `census.rs` has several.
- **S2. The timing block in `.config/nextest.toml` splits another's header from
  its list** (matters; sure). The new block, "How the pieces that an op joins
  meet", sits right after the header "An op that joins two pieces seated along a
  curved face" (about line 188). The older header now has no rows, and its rows
  read as timed on "this box, dev, one at a time".
- **S3. `Held::joined` and `Held::pieces` ask the same question twice** (sure).
  Their `asked` closures are the same (`ops.rs:8448` and `8494`), and each
  builds the result's face boxes and tree again, in `joined_rest` and in
  `unparted`. Both searches are counted under one site, `JOINED_FACE_PAIRS`, so
  the count cannot tell them apart.
- **S4. `left_open` returns `Option<Option<[Cell; 2]>>`** (sure). The outer
  `None` means "about other solids" and the inner one "no cells", and only the
  doc comment says which is which. Its one caller has to unpick both.
- **S5. `touches_faces` guards against a case that cannot arise** (likely).
  `census.rs:10519` checks that both faces are in the body, and they are always
  the operand's own keys. It is otherwise `cells_on_faces`.
- **S6. `SolidPairs::of` is built again for each pair** (sure). In
  `settles_the_pieces_it_joins` it is inside the loop over pairs, though the
  operand is the same each time.
- **S7. `JoinedPieces` is public with a private field that only this check
  reads** (likely). `BooleanBody::joined` puts it on the API, and nothing
  outside `topo` reads it. The unparted faces are working state of one check,
  carried on a result.
- **S8. `refusal()` turns every definite finding into a limit** (likely).
  `mod.rs:7005` maps any `Err` of the finding's own `refusal()`, which means "a
  definite finding", to `Limit`. The variant's doc gives that for a touch only,
  and says that anything else has the finding's own standing. A definite overlap
  between the two would be neither.

## Rerun on the fixed head: APPROVE

Tip `6e3cb2d9350`, which is the fixes (`37218e7b59d`) with main merged. Only the
four things asked were checked. The switches are in `mutants-fixed-head.patch`.

1. **Findings 1 and 2 are fixed.** Every scene of finding 1's table builds with
   a clean gate, with the volumes the diagnostic build gave. None of the 302
   `ties` joins refuses `JoinedTouchUnsettled`, and each answers as before. The
   four-rod tool now gives `solids: [null, 3v1]`, `faces: [null, 12v1]` and a
   finding at edges `null` and `18v1`: null for the fused solid, and the tool's
   own keys for the rod left alone.
2. **The mutants.** Two of the three survivors are now caught, each by one new
   test. The third, asking question 3 even where the finding is at the faces'
   cells, still fails no test. I agree that it changes no answer: it gave the
   fixed head's answer in all 1,744 `random` and `tack` runs at ε 1e-6 and 1e-9.
   Unmutated, all 43 tests of the two suites pass.
3. **No verdict changed** from `0eae14b0351` in those 1,744 runs.
4. **`cells_on_faces` cannot be handed a missing face today**, by reading. It
   has two callers. `tied` passes faces enumerated from the same body. The rule
   passes the operand's faces, which `Glue::of` enumerates from that operand,
   and the re-entry over cut operands keeps the same table. A missing face would
   now panic in `proven_face` for an edge cell, where it used to be skipped.
