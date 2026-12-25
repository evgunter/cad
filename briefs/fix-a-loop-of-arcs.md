# Fix list: PR 11230, after its review

The review is `briefs/reports/review-pr-11230.md` on this branch: APPROVE-WITH-FIXES. Its
rows to keep are on `scalar/review-a-loop-of-arcs` @ `dc45117d71` (the commit after it is
probes, not to keep). Work on `-fixes`.

## Taken

1. **Finding 1, a red row of the PR's own**: `a_cut_donut_whose_torus_faces_are_turned_is_refused`
   (slow). Mend its list for "less x > 1.6" and the comment above it. Then run the three
   slow rows of that file at the default ε, on the head that you hand over.
2. **Findings 3 and 7, and S1: one rule, in check 6.** A face that is the rest of the torus
   outside its loops cannot have an edge that one of its loops uses both ways: both sides
   of such an edge lie in what the loops bound. So where `is_the_rest` answers yes and a
   loop uses an edge both ways, the stored sense is wrong, whatever the loops wind, and the
   finding is `CurvedSenseInverted`, as on main. That gives a flipped whole-turn band its
   right words again, gives the torus less a disc (both seams and the rim in one loop) the
   right name in place of `TorusFaceOutsideItsLoops`, and check 9's corner arm is no longer
   the only thing that refuses a turned band. Check it before you build on it: is there a
   sound face, from a file or an op, that is the rest and has an edge used twice? A slit
   into the rest would be one, if any door admits it. If there is such a face, tell me what
   you find and what you would ask instead.
   The rows that assert that a name is *absent* (S7) then assert the name that is there.
   The README and the variant's doc say what they mean of a torus less a disc.
3. **Finding 2, a rest of no area**: `is_the_rest` meters what the loops bound and not what
   is left. The rest is metered too, by its own mean width, and one too thin refuses as the
   doc says. Only where the rest is what is read, so no patch gains a decision. Take the
   review's row, with its gaps of 1e-12 and 1e-10.
4. **Finding 4**, a patch narrower than the band at its mean width is now `VolumeUncomputable`
   where main took `abs()`: right as it is. One line in the PR body: the brief's "refuses
   nothing that main accepts" does not hold at that scale (36 ε by 12 ε rad).
5. **Finding 5, not this PR's: a seamless band with `same_sense` flipped** passes on main and
   here, at a wrong volume. Its own body is the file's: the bit is the only statement of
   which band is meant, and whether the other one crosses the rest is the embedding
   question. So: the review's table goes on EMBEDGATE's row
   (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), with the sentence "on a whole
   turn all nine are refused" put right there and on the parked row; `band_seam`'s doc
   says that no gate catches it yet, and names that row; and the sentence "no STEP file
   that was tried does" on `check-6-passes-an-analytic-…` is put right (PR 11204 edits
   that row too, so keep it to the sentence).
6. **Finding 6**, the three texts that this change made false.
7. **Claim 6**: the parked row says that the notched donut writes to STEP and that the import
   refuses it, no bound of its torus face being an outer one.
8. **S2**: the torus's whole area and flux have one home, or each names the other and says
   why there are two. **S3**: `is_rest_of_torus`, `cover::is_bounded_side` and the count
   answer one question. If `is_bounded_side` can ask `is_rest_of_torus`, it does; if not,
   each names the others. **S5**: `outside_its_loops`' doc says *where* a face that it
   reads as `Err` is refused. **S8**: cut `census_finding`'s doc to what the function does.

## Not taken

- **S4** (the bit inside `Tube::Ring`): your call. It is only worth it if item 2 or 3 is
  simpler for it.
- **S6** (the chart computed for check 6 and again for check 7): no, unless your own runs show
  that it costs.

## Then

`curved.rs`'s and check 6's rows, the 228 wrong-bit bodies of the review (its probe commit has
the corpus: with the rule of item 2 each must still be refused, and the whole-turn ones in
main's words), the three slow rows, clippy. Report the head once it compiles: I read the
delta while the rows run. PR 11204 conflicts with this one in `validate.rs` alone; whichever
is second merges main.
