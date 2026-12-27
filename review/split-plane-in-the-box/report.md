# Review of PR 11787, `oneround/a-splits-plane-in-the-box`

Frozen head `cdee0c71e6c3d8d003f914260ed93678c3790632`, merge base `2b5b237369de3d0d5a407882dcf4c961d2fa2eb8`. One review, style first.

## VERDICT: NOT-MERGEABLE-AS-IS

The code does what it says, and I found no wrong body and no lost one. What stops the PR is its README text: it changes a design choice that Ev approved, says the opposite two sentences after the approved words, and the PR does not say so (MAJOR 1). That needs Ev's word and perhaps no code. The rest are sentences to correct and rows to add.

## The claims

**1. Such a point exists whenever the plane meets the box: holds.** The argument is right. From one line to the next the meeting moves by at most 1,000 m, since |n_a / n_k| is at most 1. The least and the greatest meeting are at the corners, and the plane meets the box exactly where the least is at most +1,000 and the greatest at least -1,000. A walk in steps of 1,000 cannot pass over an interval 2,000 long.

I ran 200,000 planes of my own through `Rod::nearest`, each compared with the exact test |c| ≤ 1000·(|n_x|+|n_y|+|n_z|). They run through a corner, an edge or a face, touch the corner exactly, or stand one part in 1e15 or one `f64` step outside it. Their normals have ties, zeros, and components of 1e-300 and 1e-12. A line was found for 146,785 and none for 53,215, and the two tests agree on every one. So "none of the nine, though the plane meets the box" does not occur. Where the plane misses the box, a split stores its foot and an import its stated point, as on main.

At `f64`, 34,715 of 200,000 drawn planes took a line. None landed past the box, and the farthest off its plane was 2.3e-13 m.

**2. The divisor: holds at the middle of the run's normal, and not "in every case".** Over a box of normals the choice is made at the middle, and the division is by the whole bracket. The least end of the divisor that I measured, by the half-width of each component before the normal is scaled:

| half-width | least end of the divisor |
|---|---|
| 1e-9 to 1e-3 | 0.591 |
| 0.1 | 0.457 |
| 0.3 | 0.238 |
| 0.5 | 0.055 |

None reached zero in this draw. A tie is settled the same way every time, to the first axis. See NOTE 1.

**3. The choice at `f64` cannot make an answer wrong: holds as far as I tested it.** I cut one block, 980 to 990 m along x and y and 900 m tall, by two planes 1e-15 to 1e-13 apart whose x and y components tie. They are stored at (915, 1000, 1000) and (1000, 915, 1000), 120 m apart. A union of the upper half of one with the lower half of the other gives the whole block at ε 1e-9: volume 90,000 and 6 faces, in all four draws, the same as with main's point. The least ε is below. By reading, no key or digest reads the stored point: a memo key hashes a node's inputs, and a second evaluation of one document makes the same choice. The choice is also the same for a plane and the same plane facing the other way.

At ε 1.37e-12, three of the four pairs are refused (`Escalated`, `topo::ContainRead::Vertex`). The different points are not why. Worked in exact arithmetic, those three pairs of planes really stand 2.0e-12 to 3.6e-12 m apart at the block's corners, inside the band where nothing is decided. The fourth stands 1.2e-12 apart and joins. Five pairs stored on one line behave alike: apart by up to 1.7e-12 they join, and at 3.2e-12 they are refused. The stored points add at most 3.5e-13 m to those distances. Main cannot be compared here, since it refuses both splits.

**4. Continuity: it jumps, and a selection sees it.** See MINOR 1. The largest jump is over 1 km, and up to 1,414 m in my draw.

**5. Nothing moves where the foot is in the box: holds.** Every such plane of 200,000 drawn answered the foot's own bits. The import's in-box branch is the same expression as before, by reading.

**6. The import's last case: the reason is not so as written.** See MINOR 2.

**7. The README: no.** See MAJOR 1. The row it closes is done in both halves as code. Its Resolution says that the second point is not met as asked, which is honest, and is the same departure.

**8. The mutants.**

| Mutant | the rows in `stored_point.rs` | the two rows on a split |
|---|---|---|
| third coordinate along the smallest component | 3 of 5 red | green |
| a line outside the box allowed | 3 of 5 red | green |
| the farthest line and not the nearest | 1 of 5 red | green |
| always the foot (main) | 2 of 5 red | the block red at the least ε |
| the point chosen in the space's frame, and not the body's | not reached | green (MINOR 3) |

## MAJOR

### MAJOR 1. The new README text changes what Ev approved for a split, and the PR does not say so (sure; by reading, with one demonstrated consequence)

`crates/geom-core/README.md`, "Where a carrier is held".

Ev approved this section in PR 11370, after the orchestrator wrote of the split there: "it'll take one beside the body it cuts, which that code already has in hand". The approved paragraph still stands. A carrier is held at the point that the author stated, "and otherwise one beside the piece that the carrier is made for".

The PR adds, in the next paragraph: "A plane's pose in the editor states no point, so a split stores its plane by the same rule ... The point reads the carrier alone, and nothing of the body that is cut or imported." So a split has no stated point, and its point is not beside the piece. The page now states a rule and its opposite. It stands as the rule and not as today's means.

This is a design choice and not a detail. CLAUDE.md asks that a PR which changes a ratified decision waits for Ev, and the PR body does not mention the approval.

I do not dispute the reason. My review of PR 11736 is where the point beside the body failed: it followed the drawing order. But that is an argument to put to Ev, with what it costs. One cost shows at the least ε. The block at 980 to 990 m splits now, with its cut face stored at (976, 1000), 17 m from the block's middle. Move one half by 3 m along x and y and it is refused (`PastRoundingReach`, 1.13 m over), though it still stands inside the box. The uncut block moves by 3, 5 and 9 m without trouble. A point beside the piece would travel with it. Main refuses the split itself, so nothing is lost against main.

**What would settle it:** ask Ev, by an `[ev]` in this PR's title and the one question at the top of its body; and make the first paragraph and the second agree.

## MINOR

### MINOR 1. A cut dragged by 2 mm changes a selection's answer, and the PR does not say so (sure, demonstrated)

A block, 900 to 910 by 740 to 750 m, cut upright at 30° at two offsets 2 mm apart. The cut face is asked where it stands against the wall at y = 750 (ε 1e-9 and 1.37e-12 alike):

| offset | stored at, here | here | stored at, main | main |
|---|---|---|---|---|
| 1154.699 | (999.999, 577.349) | inside | the same | inside |
| 1154.701 | (755.984, 1000.000) | outside | (1000.000, 577.350) | inside |

`GeomPred::PlaneDistance` and `face_frame` read the stored point, so a selection held by a script can lose the face. That a selection reads such a point is REFS's row, and it is wrong on main too. What is new is the jump. Main's point moves as far as the plane does. This one jumps where the foot leaves the box (488 m here, 1,000 m for a plane nearly along a face), and again where the choice of line or axis changes. A turn of 1e-3 moved it by 1,414 m at worst in 400,000 draws. So "up to a kilometre" is too low.

It needs a cut whose foot is more than 1 km out, so few parts meet it. It should be in the PR's "What moves" and in the REFS row, whose new section says that "main's answer hangs on where the part stands" and leaves the jump out.

What does not see it, by reading: a sketch placed on the cut face (its chart takes the face's normal and distance, and not its point), names, and memo keys. The numbers in a cut face's own chart do move, since they are measured from the point.

### MINOR 2. "It moves 1 km for a millimetre of the plane" is a reason about a box of planes, and is given for the import, which has none (sure, demonstrated)

`stored_point.rs`, module doc, and the PR body ("That is why the import's last case moves again").

The import runs at `f64`. There the nearest point is continuous, and the new one is not. On the plane nearly along a face (normal (1, 1e-6, 0), offset 999.9999995 to 1000.0000015), the nearest point goes along the plane in steps of 0.1 mm for each 1e-10 m of offset. The new point goes from (1000, 0.001, 0) to (999.999, 1000, 0) in one such step. So as the plane moves, the new rule moves 1 km for far less than a millimetre.

What is true is narrower. Computed over a bracket of planes, the nearest point's formula is wide and the line's is not. That is a good reason for the split. For the import the reason is that one rule serves both, and the text should say that. Consider also what it costs: an import's point moves twice in two days, for no gain in the import.

### MINOR 3. No row pins the frame that a split's point is chosen in (sure for the PR's rows, demonstrated)

`plane_of` is given the tool in the body's own frame, so the box asked is around the body's own origin. I chose the point in the space's coordinates and carried it back. For a block modelled at the origin and placed at (980, 980), the cut face's point moves from (5.9, 3.4) to (-3.7, 20). Both of the PR's rows stay green, since neither block is placed. A placed block with its face's origin asserted would hold it.

I then ran `editor-core`'s other rows named `split` under this mutant, for seven minutes. 171 passed before I stopped it, and four failed: the flag and pivot row and three `m10_bulge` rows, which are on the PR's own list of reds. I ran the first again without the mutant and it fails the same way. So I found no row that pins the frame, though the run did not finish. **That run took in some of the slow rows that I was asked to leave alone**, because the filter was too wide. Its results stand nowhere else in this report.

### MINOR 4. The rows on a split do not test the new choice (sure, demonstrated)

The three mutants of the line's choice leave both editor rows green, and the PR body says the same of "never that point". `geom-core`'s rows catch them all, so the rule is held. But the first editor row asserts only "in the box, 500 m³", so it would not notice that the split stopped calling this rule for another that also lands in the box. Asserting the point, (976.34, 1000, 0), would.

## NOTE

1. **"At least 1/√3" and "as sharp as the plane is" are said without the condition** (sure). `Rod`'s doc, the module doc and the README. True at the middle of the normal. Over a wide box of normals the divisor's least end falls (table under claim 2). In no draw was the point unbounded, so this is a sentence only. For narrow boxes the line's point is about three times as wide as the foot (17 against 5.7, in units of the plane's own offset), which "as sharp" passes over.
2. **"Inside the session box" at `f64` is an observation** (likely). `left / over` rounds, and the row allows 1e-12 past, while the editor's row asserts none. I saw none past in 34,715. If one is, a STEP round trip would move it once.
3. **The slow rows are open** (sure). The PR body lists seven failures and two unfinished rows, with the comparison to main not in. They should be in before the merge. The flag and pivot row fails on this head for me too, at a rounded corner; I did not run it on main.
4. **An improvement that the body could claim** (sure). The far block, cut and then driven over a toleranced corner of ±1e-6, ±1e-3 and ±0.1 m, certifies here in one leaf at the least ε, where main refuses to build it.

## Style

Exercised: Q1 (parallel roles), Q2 (comments doing code's work), Q3 (can the test fail), Q4 (premises cited elsewhere), and the prose. Nothing here blocks the merge.

1. **One rule is written as two procedures** (Q1, likely). `of_plane` and `of_offset_plane` each do foot, box test, line, solve. One is exact and rounds once, the other works in `T`. `Rod::meets` and the loop in `of_offset_plane` are the same sum twice. There is a reason for two, and `of_offset_plane`'s doc says that it is "`of_plane`'s rule", but no row compares them. One that asks both at `f64` for the same plane, to a rounding, would keep them together.
2. **The page has the same fact three times** (Q2, likely): the divisor in the module doc, in `Rod`'s doc and in the README. That is why NOTE 1 has three places to correct.
3. **"Rod"** (taste, unsure). The word already means a round bar in this tree's tests, in PR titles and in the REFS row that this PR edits. The README says "two coordinates at 0 or the box's faces", and the PR body "lines of the box". One name would do.
4. **The module doc argues against a rule that never landed for a split** (likely): "The plane's nearest point in the box has no such bound ...". It reads as history to someone who has not seen PR 11736.
5. **The two editor rows build the same document twice**, with different blocks (taste, unsure). One helper with the ring, the height and the plane would halve the file.
6. **The section in the REFS row** (Q4, sure): correct as a table. "The last two were a version of PR 11736 that did not land" is right.

## What I ran, and what I only read

Run, on the frozen head with the scratch edits in `scratch_probes.patch`, each edit off unless an environment variable turns it on:

- `cargo test -p geom-core --lib stored_point`: the five rows green, and four probes of mine.
- `editor-core`'s two new rows at ε 1e-9 and 1.37e-12, and my probes in `probe_editor.rs`, at both.
- The mutants above.
- On the clean head: `scripts/work.py lint` (0 problems), and the gates `bounds-allowlist`, `no-extra-real-bounds` and `sole-bounds`, all green.

Only read: the import's code, the readers of the stored point, the keys, the PR body's own runs, and PR 11370's thread. Not run to the end: the slow split and cut rows (MINOR 3 says what I started by mistake). Not run at all: `step-import` and clippy.
