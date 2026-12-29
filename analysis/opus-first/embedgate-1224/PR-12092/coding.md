# Blind coding, PR 12092, reviews A and B

Coding notes.
- `protocol.md` takes its BILATERAL / UNILATERAL criteria from another document (`docs/DUAL-REVIEW-PROTOCOL.md`, rule 6), which was not among the three files and was not read. The coding follows `protocol.md` and the brief only.
- `protocol.md` does not say that style answers are findings, so neither review's Style section is coded or counted.
- A finding is an item the review itself numbered and gave a severity. B numbers six confirmations (no defect) as NOTEs. A makes comparable statements under "The claims", with no severity. These are coded B only, marked "confirmation", and counted separately below.
- "Run" means that the review says it executed something that shows the finding.

## Findings table

| Id | Finding | Severity in A | Severity in B | Class | Demonstrated by a run |
|---|---|---|---|---|---|
| F1 | An open tracker row (`a-spheres-poses-group-its-circles-…`, line 19) still says that a pair whose cell holds both arcs is refused, which the PR made false, and its Fix points to a row the PR closes. | MINOR (A1) | — | A only | No: by inspection (A ran the behaviour, not the text) |
| F2 | A no-value `Form::Row` curve on the plane's own arc, against a side on another banded arc, now reads `Unread` and parts with ε conceded to each face; the disclosure does not name this case. | MINOR (A2) | MINOR (B5) | both | A yes (hand-built presentations at the reader; reachability unsure); B no (inspection) |
| F3 | "Whichever conic it is" is pinned by no row: holding only conics within ε of the plane leaves all five reader rows green, though it parts fewer pairs. | NOTE (A3) | — | A only | Yes |
| F4 | No row pins the ends (corner points) of a banded conic: listing them by membership stays green everywhere. A adds that no row has an ellipse; B lists ellipses only as not checked. | NOTE (A4) | MINOR (B6) | both | A yes; B yes |
| F5 | The PR body undersells the fix: main also refuses the turned bushings in the other order and several spun sphere-zone cases at `Interval`, and only the bushings have a body row. | NOTE (A5) | — | A only | Yes |
| F6 | The band reading of each side is not what refuses overlaps, `one_spread` is; the rows red under "by membership" pin refusals of gaping pairs, while the docs present the value reading as the guard. | — | MINOR (B4) | B only | Yes |
| F7 | Membership is no longer pinned through `certify_pair`: the rebuilt sphere row passes under the mutant that lists every arc. | — | MINOR (B7) | B only | Yes |
| F8 | Confirmation: no overlap past ε was certified. | — (claims 1 to 5) | NOTE (B1) | B only | Yes |
| F9 | Confirmation: nothing main certified is lost. | — (claim 7) | NOTE (B2) | B only | Yes |
| F10 | Confirmation: valid bodies embed under the PR where main refuses; the frustum on its twin does not build. | — (claim 8) | NOTE (B3) | B only | Yes |
| F11 | Confirmation: the PR's three mutants reproduce, and "only conics within 4 ε held" is equivalent everywhere. | — (claim 9) | NOTE (B8) | B only | Yes |
| F12 | Confirmation: over a box only refusals are added; the valid family lost at 0.6 ε is pinned as a refusal and has no tracker row. | — (claim 6) | NOTE (B9) | B only | Yes |
| F13 | Confirmation: `work.py lint` passes and both tracker rows read true against the code. | — | NOTE (B10) | B only | No: only the lint was run; the rows were read |

## Contradictions

1. **Do the docs match the code?**
   - A, claim 10: "The module docs, `on_one_plane`, `planes_through` and the README's clauses match the code. Finding 1 is the exception in the tracker."
   - B, findings 4 and 5: "The docs present the value reading as the guard", which B's mutants say it is not; and "'Held to one ε past each other' has an unstated exception the PR widens", citing module docs `396-402`.
   - A's own finding 2 grants that the disclosure does not name the two-arc case, so the conflict is over whether that makes the docs wrong.

Apparent conflicts that the texts do not settle:

2. **The tracker.** A, finding 1: "An open tracker row now states what this PR made false." B, finding 10: "Both rows read true against the code." B does not name its two rows, so they may not include A's.
3. **Holding only near conics.** A, finding 3: "It is a different rule: my fuzz parts 3,768 pairs under it against the PR's 5,170." B, finding 8: "equivalent everywhere, as expected: a far conic was never read zero." The mutants differ (A within ε, B within 4 ε), so both can be true.
4. **A row for the box loss.** A, on Q6: "disclosed with no row of its own; I would not ask for one." B, S3 (style, not counted) raises the missing `work/` file as a point. They agree on the fact and differ on whether it matters.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

13 distinct findings. Neither review raised a MAJOR.

| Class | MAJOR | MINOR | NOTE | Total |
|---|---|---|---|---|
| both | 0 | 1 (F2) | 0 | 2, with F4 (NOTE in A, MINOR in B) |
| A only | 0 | 1 | 2 | 3 |
| B only | 0 | 2 | 6 | 8 |

- All six B-only NOTEs are confirmations. Without them there are 7 distinct findings: 2 both, 3 A only, 2 B only.
- Per review: A has 2 MINOR and 3 NOTE (5); B has 4 MINOR and 6 NOTE (10).
- Demonstrated by a run: A 4 of 5 (all but F1); B 8 of 10 (all but F2 and F13). Without the confirmations, B 3 of 4.
- Demonstrated MAJORs that only one review raised: 0 each way.
