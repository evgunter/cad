# Fix list: PR 11219, after its review

The review is `briefs/reports/review-pr-11219.md` on this branch: NOT-MERGEABLE-AS-IS,
for two things. Its rows are on `scalar/review-a-corner-on-record` @ `c988a89da96`.
Work on `-fixes`, and push after each piece. What you have in hand already (the length,
the one allowance, the rows that read one wall against one plane) goes on as agreed.

## Taken

1. **Finding 1** (a wall far below its corner passes): in hand. Take the review's three
   rows in: `a_dip_on_uneven_weights_is_no_clear`, `a_descent_shared_among_cells_is_no_clear`
   and the body, `a_rim_on_uneven_weights_that_dips_is_never_sound` with its STEP file. The
   last returns early at 1e-6, silently: it says so by
   `test_utils::vacuity::stood_down`, or takes its dip from ε.
2. **Finding 2** (two slow `step-import` rows): `foxtrot/abstract_pca.step` now imports,
   and rightly. Mend both pins (`tier_gate.rs` to `Pass(2, 2, 9, 15, 10)`, and `wild.rs`'s
   list), hold the volume 563.446 mm³ there, and say it in the PR body: it is a file that
   a user can now import. Run the *slow* rows of `editor-core` and `pncad` that pin an
   unrecorded contact, by their names; no fast set shows them.
3. **Finding 3** (`lying` builds other bodies than its rows are named for): take the
   review's corrected frame. Then the class, S1: a row that only asks for *a* refusal is
   green for any body that is wrong. `never_sound` names the pair that it expects the
   finding on, and each scene asserts where its lowest point stands.
4. **Finding 4** (arms that no row holds): your rows of one wall against one plane answer
   it. The review adds why its own scenes could not: a whole revolution has a seam whose
   trough catches every dip, so the crest arms want *partial* walls. Run its list of
   survivors again and put what still survives in the PR body, each with the reason.
5. **Finding 5** (a ring on its lowest circle, where that circle is an edge): the refusal is
   right, since that touch is on no record. But nothing can be recorded for it, so the body
   has no way through. File it, on the row that already asks for a record of a curve's
   touch if there is one (search "curve-touch lane" under `work/`), with the numbers, and
   list it in the PR body under what changes.
6. **Finding 6** (a dip that does not build at 1e-6): the dip follows ε.
7. **S2**: the module doc and `rises`' doc say what is true after the mend.
8. **S3**: whether a chart is closed has one reading. Use the one that `pcurves` has, or say
   in the report why its answer is another question.
9. **S4**: `Cell`, `Side` and `sides_along` serve both `spline_trim` and `stands_on`. They
   live on one side, and the other imports: no two-way import. If `curve_cells` can be
   `bezier_cells` or `bezier_pieces` with an argument, make it that.
10. **S6, and it may be more than prose.** `held_on` lends the edges of every neighbour
    *confirmed* against `f`, a tangency along a line or at a point among them. Such a
    neighbour's edges need not lie in the plane. `self.area` stands beside it and holds
    just the pairs that rest over an area. Take the seats from `area`, or show why an edge
    lent by a tangency answers for no touch that it does not make. A row either way: a wall
    that shares an edge with a face that is only tangent to the plate, and comes back to
    the plate along that edge.

## Not taken, or later

- **Finding 7** (the refusal does not say that the wall comes back): only if the reason is
  already in hand where the finding is made (`Unshown`) and naming it is a few lines.
  Else a row, P3.
- **Finding 8**: main's own, and it follows from what the band is. No action.
- **S5**: look once. Nothing is owed if they are two questions.
- Not settled by the review, and yours to say in one line each: decision logs compared
  between the trees; `Sym`; a wall a few ε clear of the plate.

## After PR 11129 (on main since 21:23Z, `5a9ab4d7f53`)

Merge main in (`5a9ab4d7f53` or newer; `topo` did not compile between `d02f0ce8fd5` and
`1014c13b199`; the toolchain is 1.97.1 now, so the build is a cold one). The conflict in
`a_rest_with_an_arc_is_one_record.rs` takes your side. The five rows of
`an_op_never_joins_two_pieces_that_rest_on_each_other` and the union's poorer refusal are
as I wrote.

## Then

Report the head once it compiles, before the long runs: I read the delta, and the reviewer
runs its random nets, its mutants and its bodies again on it.
