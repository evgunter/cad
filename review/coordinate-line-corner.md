# Review A: PR 8159 `embedcorner/coordinate-line-corner`, frozen head `a7b17f0c4`

Brief: `briefs/review-coordinate-line-corner.md` (`fad543500f`). Probes: `injective.rs`'s
`presentation_rows::review_probe_8159` and `focal_rows::review_probe_8159_cone_two_lines_apex`.
They print and assert nothing. Mutant driver and per-mutant records: `review/probes/`.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. One MINOR (M-1): the code's stated reason for the ML subsumption is false. Every
certification claim I could test holds.

## Per claim

1. **Admission: HOLDS** (demonstrated).
   - Refused (`Local`): a lone vertex in the cell (1a), another wall's vertex in it (1b), `O` closed
     at `V` or shorter than 1e-6 (1d). Read: `O` at 1e-6; the triangle E V–V′, O V–F, W F–V′ (1e).
   - A second edge at `F` (1c) refuses, but by `beside_wall`'s three-wall arm (`[i, j, k]`), not by
     admission. Four local walls never reach the line corner: a control with an extra wall listed
     local but out of the cell also refuses (1b2). See style S6.
2. **One domain: HOLDS** (demonstrated).
   - Walls in the across-part refuse from each side (4a; the PR's row).
   - The turn case: `O` nearly a turn long, its far end's copy in the cell across the ruling (2a),
     or touching the cell's far side (2b). Refused with no extent, its own extent, and the
     fixture's narrower extent.
   - Cone, a rim and a ruling to `F`, a curve from `F`: read clear of the apex; refused run down
     through `v = 0`, and read there under MD. The P2 case is refused, by the hull defence.
   - Gap: no row of the PR pins MD for a straight `O`; its MD row is a section arc.
3. **`leaves_line` for a straight `O`: HOLDS.**
   - A "ruling" `O` tilted s off `u = 1` (3): refuses for s ≤ 1e-7 (and s = 0), reads for s ≥ 1e-5.
     Image ends widened ±1e-12 read, ±1e-9 refuse. End::Start (3b) reads like End::End.
   - Under M1 every one of these refusals reads: the decision is the guard.
4. **Strict wall test: HOLDS.**
   - Parallel shared (4a): one ulp above reads; on it or one ulp below refuses. Walls on the ruling's
     continuation below `V` (4b) refuse. MS, MU2 (the lane's MU) and my opposite MU red 4a as expected.
   - 4c (a wall lying on or crossing `O`) refused only by the four-wall count; untested with three.
5. **Arm boundary: HOLDS** (inspection plus the PR's MB row).
   - `curved_walls` is entered iff a local edge is curved. `beside_wall` skips a pair whose
     `present_corner` errs, so no cell main read is lost. `beside_curve` asks `corner_read` only at a
     vertex with a curve; `unread_corner` short-circuits two lines (`lines()`); `c.alone` is `None`.
   - Where both the line pair and a later pair read, the line pair now wins: disclosed. I did not
     re-run MB.
6. **Mutants: HOLD.** I re-ran each mutant alone over `injective::` at the head; these rows include my
   2 probes, all 372 green unmutated.

   | mutant | reds |
   |---|---|
   | M0 | 3 |
   | ML | 2 (the two curved-loop rows) |
   | MD | 1 |
   | MR | 2 |
   | MS | 9 |
   | MF | 4 |
   | MU2 | 3 |
   | M1 | 18 |

   - Every name and count matches the table, except M1: 18 here against the table's 14. The head
     has 370 `injective::` rows to the table's 369 (likely the main merge); I did not reconcile the
     other 3.
   - Not re-run: M1F, MA, MLF, M5, MB.
   - The ML survivor is disclosed in the code, but with a false reason: M-1.
7. **Nothing certifies wrongly: HOLDS.**
   - Census records: rounded fixture 28 → 16 refusals; 4v1 asks 16 → 0; the existing exits
     8v3×11v3 (23v1) 2 → 4 and 9v1×10v1 (22v1) 1 → 3. Other five fixtures identical (times stripped).
     No `Crosses` before or after. Tour walk verdicts identical, benches `Crosses (1v1, 8v1)`.
   - Suite pins: §8.
8. **CI: HOLDS.**
   - `test (kernel)` on `a7b17f0c4` (job 144813076142) is red on exactly three rows:
     - `ruled_region_rows::a_cones_circle_legs…` (30 against 29, all three ε). The same row is
       red on `green/p1-batch-a` (job 144803983186) and
       `scalar/a-value-view-door-returns-a-selection` (job 144800322625). Row
       `work/green/main-red-a-cones-circle-legs-row-counts-30-…`.
     - The two slow-set rows.
   - I softened their panics and ran both at opt-level 1, on main `6e003f20b` and on the head.
     The same 9 legs move to Holds/Embedded in both, line for line: `BASE_CUT_BESIDE_THE_WRAP`'s
     8 legs, and the grid ∪ mirrored Interval leg. This PR adds no move.

## Findings

**M-1 MINOR (DEMONSTRATED): the stated reason the straight `O`'s walk domain is subsumed is
false.**
- `injective.rs:8609-8613` says a copy a turn on "meets the hull only in a cell a turn wide, which
  [`sheets`] refuses".
- Probe 2a: `O` nearly a turn long, its far end's copy at `u = 1.02` in a 0.1-wide cell. Probe 2b:
  that copy at `u = 1.05` on the cell's far side, the face's own extent: `sheets` sees one copy.
- 2b is refused by the walk over the hull and, again, by the walls over the hull. With ML and MR
  applied together, 2b reads `Of((0.95, 1.0), (0.45, 0.55))`. The face's closure meets the cell on
  `u = 1.05`, outside `R`. Each mutant alone stays `Local`.
- So MR doubles the guard, not `sheets`; the brief asks the real subsumption be stated beside it.
- Class: check `walk_from_vertex`'s doc (`:9677`), whose "on a curve no longer than a turn …
  [`sheets`] refuses" argument has the same shape.

**N-1 NOTE:** no row pins MD, or the hull walk, for a straight `O`. My cone probe and probe 2b are
ready-made rows.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 partly: I read `reading_in`,
`present_line_corner`, `corner_reach`, `far_corner` and `wall_past` whole, not the 38k-line file.
- S1 (`injective.rs:7603`, `:9403`, `:6664`), likely. "An edge's chart path over its span" has
  three spellings: `Reading::Line((ChartCurve, (f64, f64)), Reflex)`, `FarCorner { path, span }`,
  and `wall_paths`' tuple. `FarCorner::leaves` even takes `path` beside its own `self.path`.
- S2 (`:7724-7733` against `:7741-7756`), likely. The `regular` list of four surfaces restates the
  match arms below it. The comment ("on any of the four charts") is what keeps them in step.
- S3 (`:7737`), likely. The curved `O` still builds its path by hand from `o.arc`. The straight
  `O` and `far_corner`'s `O′` take theirs from `wall_paths`, which builds the same pair for a curve.
- S4 (`:8639-8640`), likely, Q4. "Only presentation rows reach this with a wall beside; no body
  row … does". This PR's own sweep body row now reaches it (the ellipse leaving `F`). The sentence
  is true only of `topo`'s suite, and its "nothing guards" premise has moved.
- S5 (`:7619`), sure. `Reflex::Unread` says "a corner of two lines on any chart", but the reading
  is given on four.
- S6 (`beside_wall`, `:5728`), unsure. That `F` has no second edge in reach is held by the
  three-wall arm's count, not by `corner_beside`'s admission. Any wider arm, or `curved_walls`
  calling `present_corner` with more walls, would admit `F` regardless of its degree. Sound
  today, since such a wall is read past the line, but nothing says so beside the admission.
- S7 (`:7719`, `:4234`, `:5671`), unsure. "Is a coordinate line" has three spellings: the
  `line` closure (one use, not `full`), `lines()` (every use iso), and `is_curved` (any use not
  iso). Each differs by intent; none names the difference.
- S8 (PR body, third bullet), likely fine. Not building `leaves_line` from `F` is the weaker,
  still-sound demand. It is an improvement, so no schedule is owed.
- S9 (`:8606-8613`), likely. The comment that carries the ML subsumption is longer than the
  guard, and is wrong (M-1). Q2's shape.
