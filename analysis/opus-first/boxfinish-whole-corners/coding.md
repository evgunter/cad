# Blind coding of reviews A and B, head 28a61885dc

"style" means that the finding stands in a style section with no MAJOR, MINOR or NOTE label. "unlabelled" means that it stands only in a claim-by-claim section.

| # | the defect | A: where, severity | B: where, severity | coding | class | demonstrated | note |
|---|---|---|---|---|---|---|---|
| 1 | A short side that reads On by its far vertex is taken as lying along the plane's line (`EdgeSide::along` means both), so `Sweep` at the face's reach reads a definite side that no point of the corner is on, and splits that main answers right are refused. | M1, MAJOR; claims 2 and 4; style Q4/Q7 (`along`) | - | UNILATERAL-A | code | A yes, B no | A has it in three places: the finding, the type's double meaning, and the body's false "No split's answer moves". B's claim 4 holds the opposite on its own draws ("No pose that main answers is refused"). Nearest in B is row 22, see the hard cases. |
| 2 | Two committed cone-apex rows of `sweep`'s slow set, green on main, are red at ε 1e-6 (`UnpairedCrossings` where `ConsecutiveOnSectors` was), and the body and a tracker item do not say so. | M2, MAJOR | - | UNILATERAL-A | code | A yes, B no | B lists `sweep`'s `all` binary and the slow sets as not run. A did not trace the cause. |
| 3 | `forms::parting` at `f64` loses the determinant to cancellation for two nearly equal bends (`product`, then `product / farther`) and names the wrong kind. | m1, MINOR | MINOR 1 | BILATERAL | code | A yes, B yes | Same severity, both call it latent. A: rods that cross read Clear or Touch. B: a touch reads Cross. B adds that the module doc's claim is too broad. |
| 4 | No row fails when a horn between two edges along one ray passes a side: the row that claims it uses edges where the extra side is stripped anyway. | m2 mutant 2, MINOR | - | UNILATERAL-A | test-gap | A yes, B no | |
| 5 | `left_between`'s trim of a last side like the next edge's is unpinned, since the oracle row builds its expectation with `left_between` itself. | m2 mutant 3, MINOR | MINOR 3; style Q3 | BILATERAL | test-gap | A yes, B yes | Same severity. |
| 6 | No row fails when an in-band ray stops counting as inside in `vertex_section`. | m2 mutant 7, MINOR | MINOR 4 | BILATERAL | test-gap | A yes, B yes | Same severity. |
| 7 | `line_pairs`' arm for a face along the plane (`Parallel`) has no row. | m2 mutant 8, MINOR | claim 5, unlabelled | BILATERAL | test-gap | A yes, B no | Both say that the body discloses it. B argues that no valid solid reaches it. |
| 8 | No row fails when an apex's extremal ruling in the plane is not handed to rule (a). | m2 mutant 9, MINOR | MINOR 2; claim 3 | BILATERAL | test-gap | A yes, B yes | Same severity. |
| 9 | `star::germ_line`'s written argument (sectors under half a turn, a definite edge at `span`) no longer holds now that it is handed undivided corners. | m3, MINOR | style Q4 (cut.rs part) | BILATERAL | doc | A no, B no | A MINOR, B style. Both are unsure of an effect. B has it in one bullet with row 16. |
| 10 | The body says that it closes `splitdoor/a-face-hinged-…`, but the row is still `status: open`. | m4, MINOR | NOTE (Body) | BILATERAL | claim | A no, B no | A MINOR and sure, B NOTE and unsure whether closing is the merge's. |
| 11 | The comment's reason at `vertex_section.rs:588` does not always hold: `Along` is read at the corner's arm and the sine at the face's reach, so the sine can read definite and not refuse. | n1, NOTE | - | UNILATERAL-A | code | A no, B no | B's MINOR 4 says of the same comment only that no row holds it (row 6), not that it fails. |
| 12 | Two boxes (seeds 95, 114) close while members say otherwise, on `ChartPlacement` signs. | n2, NOTE | - | UNILATERAL-A | code | A yes, B no | On main too. B's parting box (row 23) is at another read. |
| 13 | A few boxes refuse `ResultNotAtRest` where each member builds. | n2, NOTE | - | UNILATERAL-A | code | A yes, B no | On main too. A has it in one note with row 12. |
| 14 | The same corner sweep is written more than once (`neighborhood.rs`, `vertex_section.rs`, by B also `link/arc.rs`), with levers that have drifted apart. | style Q1 | style Q1 (starred) | BILATERAL | code | A no, B no | A adds the two `stand`s, B the `width` closure and the third copy. |
| 15 | `forms::parting` is built ahead of its use: two dead fields under `expect(dead_code)`, and a second face that is always a plane. | style Q7 | - | UNILATERAL-A | code | A no, B no | B states the same facts (MINOR 1's one caller, Q6's scheduled dead-code expects) but as in order, not as a defect. |
| 16 | Prose under `splitting/` and beside it still describes the divided star (refined, subdivision, sub-sector, bisector). | style Q4 | style Q4 (starred) | BILATERAL | doc | A no, B no | The lists of places overlap in part. |
| 17 | `forms::parting` calls another thing of the same name, `geom_brep::parting`, in its body. | style Q1 | - | UNILATERAL-A | code | A no, B no | |
| 18 | `rulings` travels beside the star as a parallel list joined by index, and does not belong to the sector. | style Q7 | style Q7; style Q2 (rules.rs:206) | BILATERAL | code | A no, B no | B splits it: carried and read twice, and a shorter list silently yields fewer readings. |
| 19 | `line_pairs` drops the reason that a face has no reach (`map_err(\|_\| …)`, join.rs:660). | style Q7 | claim 5, unlabelled | BILATERAL | code | A no, B no | |
| 20 | An extremal ruling is read through the divider's type (`BoundSupport::Bisector`), though the module doc says that no such direction is there. | style Q5 | style Q1 | BILATERAL | code | A no, B no | |
| 21 | The module docs of `rules.rs` and `vertex_section.rs` argue at length, and the PR adds to both. | style Q2 | - | UNILATERAL-A | doc | A no, B no | |
| 22 | `Sweep` at the face's reach can read a definite side for a face that lies wholly in the band (a long edge along the plane on a thin face). | - | claim 4, unlabelled | UNILATERAL-B | code | A no, B no | B: rule (a)'s own lever, inherited, with a tracker row. Nearest in A is row 1, see the hard cases. |
| 23 | The body's conic box closes at zero width and parts from members at ±1e-13 at `SplitOrderRead::LineOrder`, a false certificate that B would rank above P2. | - | claim 7, NOTE | UNILATERAL-B | code | A no, B yes | Disclosed, and on main for three of four poses. B leaves open whether the brief makes it a MAJOR. A says only that it did not re-run this pose. |
| 24 | `entered_faces` says `false` for any corner with an edge in the plane, one over half a turn whose other ray is inside the face included, so the body's "reads whole corners too" does not reach that arm. | - | NOTE | UNILATERAL-B | code | A no, B no | Main does the same. |
| 25 | `parting`'s lines are off by 1e-7 to 7e-6 rad at `f64` in 15 of 910 crossings. | - | NOTE | UNILATERAL-B | code | A no, B yes | B calls it fine for a germ. |
| 26 | `CornerStand` cannot say "crosses along two lines", so the closure returns `Along(On)` and passes the truth out through a captured `crossed` flag. | - | style Q1/Q7 (starred) | UNILATERAL-B | code | A no, B no | |
| 27 | The `corner_pass` oracle row's `stand` is always `Across`. | - | style Q3 (starred) | UNILATERAL-B | test-gap | A no, B no | In one bullet with row 5. |
| 28 | "An arc between edges lies off the plane" is held by convention in three `unreachable!`s over parallel vectors and a `PlaneSide` that has `On`. | - | style Q2 (starred) | UNILATERAL-B | code | A no, B no | |
| 29 | `link/arc.rs:12-14` says that a corner's span between its own edges is not an arc, and `corner_pass` hands `ends_by` a corner all the same. | - | style Q1 | UNILATERAL-B | doc | A no, B no | |
| 30 | `corner_turn` spells `corner_shape`'s one-edge and slit-tip handling again. | - | style Q1 | UNILATERAL-B | code | A no, B no | |
| 31 | `turn_rung` never returns `Whole`, so `Straight \| Whole` in `sector_shape` is half dead. | - | style Q1 | UNILATERAL-B | code | A no, B no | In one bullet with row 30. |
| 32 | The rows of rules (a) and (b) and of the reach still build `Star::walk`, a star that the split no longer uses. | - | style Q3 | UNILATERAL-B | test-gap | A no, B no | |
| 33 | The split's own `sweep` and `width` closures have no unit row. | - | style Q3 | UNILATERAL-B | test-gap | A no, B no | |
| 34 | `Clear.reach` is documented as the reach from below, but at an apex it is `extent`, from above. | - | style Q5 | UNILATERAL-B | doc | A no, B no | |
| 35 | `corner_width(turn, edges[0].class, \|\| sweep(End::Out))` pairs the own edge's class with the next edge's sweep. | - | style Q7 | UNILATERAL-B | code | A no, B no | In one bullet with row 18; B unsure. |

Left out as no finding: every "holds", "identical on main" and "not run / not covered" statement; A's gained boxes and "no Boolean reached it"; B's 137 `CensusUndecidable` and 136 `KnifeEdge` refusals (as on main), "no document reaches `Parting::Cross`", the brief's expected `nextest.toml` conflict (about the brief), F102, Q6 and the index audit; both reports' scores, which only repeat findings.

## 1. Counts

- Rows: 35.
- Bilateral: 12 (rows 3, 5, 6, 7, 8, 9, 10, 14, 16, 18, 19, 20).
- Unilateral to A: 9. MAJOR 2 (1, 2), MINOR 1 (4), NOTE 3 (11, 12, 13), style 3 (15, 17, 21).
- Unilateral to B: 14. MAJOR 0, MINOR 0, NOTE 3 (23, 24, 25), style 10 (26 to 35), unlabelled 1 (22).

## 2. Tally candidates

- **Row 1** (A's M1): UNILATERAL-A, MAJOR, code, demonstrated by A. It depends on the first hard case below.
- **Row 2** (A's M2): UNILATERAL-A, MAJOR, code, demonstrated by A (red rows, green on main).
- None for B, which raised no MAJOR. No bilateral row was raised as MAJOR by either.

## 3. Hard cases

1. Rows 1 and 22 name the same read at the same lever. Kept apart: A's cause is a short side misread as along the plane, new here, with a wrong side and lost answers; B's is a thin face in the band, inherited, with no lost answer. Coded as one, the row is BILATERAL (A MAJOR, B unlabelled, consequence not seen) and leaves the tally.
2. Row 23 is a NOTE by B's label, but B asks whether the brief makes it a MAJOR. Kept as NOTE, and apart from A's row 12, which parts at another read.
3. Row 11 against row 6: B says that the comment's reason is unpinned, A also that it can fail. Coded as two, the second unilateral.
4. Row 15: B states the facts but finds them in order, so it is unilateral.
5. Compound bullets: A's `along` style finding went into row 1, B's rules.rs:206 into row 18; A's n2 and B's `corner_turn` bullet were each split in two.
