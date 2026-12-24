# Blind coding, PR 10466 (reports A and B)

Coded from the protocol and the two reports only. "Style" means the item sits in a report's style section with no MAJOR/MINOR/NOTE label. "Ungraded" means it is stated in the body without a label.

## Findings table

| # | Finding | Claim | A severity | B severity | A basis | B basis | Coding |
|---|---|---|---|---|---|---|---|
| 1 | Whole-stretch enclosure unguarded | With the wall's partials / chart curve's rate read only at a stretch's middle, all 8 rows stay green (`wall_row.rs:100-103`) | MINOR (1) | MINOR (1) | run | run | bilateral |
| 2 | Half step unguarded | Halving the mean value step also stays green; the 1.02 ε rows are too coarse | MINOR (part of 1) | - | run | - | A only |
| 3 | Vertex condition unguarded | Dropping `c.along.vertex` (`wall_row.rs:52`) turns nothing red, so "Red for each condition dropped" is false | MINOR (part of 2) | MINOR (part of 3) | run | inspection | bilateral |
| 4 | `may_read`'s face/map condition unguarded | No row tests its requirement of a spline wall in its own chart (`wall_row.rs:66-70`); only the carrier is tested | MINOR (part of 2) | MINOR (part of 3) | run | inspection | bilateral |
| 5 | Division by the normal's length unguarded | Dropping it (`wall_row.rs:104`) stays green, as fixture normals are unit | MINOR (part of 2) | Style (Q3, "low weight") | run | run | bilateral |
| 6 | Exemption not guarded by the body row at default ε | With the exemption off the body holds at 1e-9 and 1e-6 and is refused only at 1e-12 (`Departure`, 24 splits) | NOTE (1) | MINOR (2) | run | run | bilateral |
| 7 | "Closes with the square" lacks its premise | At a kink inside a stretch the bound closes linearly; the sentence (`wall_row.rs:23-28`) needs a smoothness premise | NOTE (2) | - | inspection (consistent with a run) | - | A only |
| 8 | Exemption's cost when nothing signs the pair | Such a pair now runs to the depth floor or budget, and its refusal's name changes | NOTE (3) | - | inspection | - | A only |
| 9 | Closed edge's join | Across the join the mean value form omits the step there | - | NOTE (4) | - | inspection, unsure | B only |
| 10 | Carrier arm can now return `TurnContradicted` early | A pair that used to reach later arms can be refused first; claim 6 otherwise holds | Ungraded (claim 6) | NOTE (5) | inspection | inspection | bilateral |
| 11 | `leaves_by` runs before the free checks | Unsigned curved pieces under other carriers pay a rate reading for nothing (`wall_row.rs:60`) | - | NOTE (6) | - | inspection | B only |
| 12 | Body-level reach | Size 1e-3 holds; 1e3 and offset 1e3 are outside the session box; 1e-3 at offset 1 fails upstream in the union | - | NOTE (7) | - | run | B only |
| 13 | README wording | "held within ε separately" is looser than the one summed ε the PR holds | - | NOTE (8) | - | inspection, unsure | B only |
| 14 | Admission spelled more than once | `may_read`, `held` (and, in A, `departs`) match overlapping conditions with nothing keeping them in step | Style (matters most) | Style (matters most) | inspection | inspection | bilateral |
| 15 | Visibility wider than use | `bent`, `patch`, `net` in `quadric/rows.rs` widened but unused outside | Style | Style | inspection | inspection | bilateral |
| 16 | Fixtures borrowed across sibling test modules | `wall_row`'s rows depend on `quadric`'s; shared fixtures want their own home | Style | - | inspection | - | A only |
| 17 | Work thrown away in `spline_jet` | Unused second partials, and boxes built afresh 32 times a cell (`wall_row.rs:100-101`) | Style | - | inspection | - | A only |
| 18 | Hard comment in the carrier arm | "a plane's is read by the image's own bound" reads as if a plane had the image | Style | - | inspection | - | A only |
| 19 | Unwrapped lines | Two row docs, e.g. `wall_row/rows.rs:165` | Style | - | inspection | - | A only |
| 20 | Identity `JetFrame` written twice | `wall_row.rs:86-90` and `quadric.rs:147-151` | - | Style | - | inspection | B only |
| 21 | `spline_jet` called directly | `Presented::image` and `jet_on` already read the same wall and might serve | - | Style | - | inspection, unsure | B only |
| 22 | `Zero::along`'s doc is stale | It says the signing "is `sign_on` with no partner"; `departs` is now also one | - | Style | - | inspection | B only |
| 23 | `unsigned_by_row`'s doc | Carries a second "read off the code, not shown" premise | - | Style | - | inspection | B only |
| 24 | Unread cases not filed | "What it does not read" names no `work/` file beyond the reflex corner | - | Style | - | inspection, unsure | B only |

Coding choices that affect the counts:
- A's MINOR 1 is split into rows 1 and 2, A's MINOR 2 into rows 3, 4 and 5, and B's MINOR 3 into rows 3 and 4, because the reports overlap by part.
- Rows 17 and 21 both concern the `spline_jet` call but ask for different changes, so they are separate. Merged, they would make one more bilateral.
- Rows 10 and 12 are observations and ask for no change. They are counted because B labels them NOTE.
- Row 23 asks for no explicit change; it is counted as an implied one.
- Not counted: confirmations of claims, and B's remark on the `nextest.toml` time.

## Contradictions

Opposite statements or results:
1. **Does the middle-only break accept a wrong wall? (row 1)** A: "Neither my oracle nor my reading gave a body that the middle-only version wrongly accepts". B: its tent row makes that version read a wall 29 ε off the plane (sum 58 ε) as held. Both say the real code is sound and grade it MINOR.
2. **Does the module doc match the code? (row 7)** A: the rate claim at `wall_row.rs:23-28` lacks its premise. B (Q5): "The module doc matches the code."
3. **Can the exemption cover a side `departs` never reads? (row 14)** A: yes, since `may_read` leaves out `past`, `vertex` and the single edge. B: the two agree today, because a row with `past` or a vertex always has `run`. B does not address the single edge.

Same finding, different grade:

4. **Exemption at default ε (row 6).** A: NOTE. B: MINOR. The measured results agree.
5. **Division by the normal's length (row 5).** A: part of a MINOR. B: a low-weight style item, since production normals are unit.
6. **`TurnContradicted` (row 10).** A: ungraded remark. B: NOTE.

Possible tension, not clearly a contradiction:
- **Rate terms.** A: its oracle misses the plane or image rate being dropped, and the PR's own rows catch both. B: its oracle misses the rate-term breaks, the PR's row covers "one" and its tent row "another". B may count the middle-only break as the other.

Differences of evidence only: rows 3 and 4 were run by A and inspected by B.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 4 | 4 |

Both verdicts: APPROVE-WITH-FIXES.

## Counts

- Distinct findings: 24
- Bilateral: 8 (rows 1, 3, 4, 5, 6, 10, 14, 15)
- A only: 7 (rows 2, 7, 8, 16, 17, 18, 19)
- B only: 9 (rows 9, 11, 12, 13, 20, 21, 22, 23, 24)

| As labelled by the report | MAJOR | MINOR | NOTE | Unlabelled style bullets |
|---|---|---|---|---|
| A | 0 | 2 | 3 | 6 |
| B | 0 | 3 | 5 | 9 (one, Q5, asks for no change) |
