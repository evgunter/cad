Designer A, corner fork, round 21 (a63c6bf6c; lane 1dcbd5ec9). Nothing run.

**1. The ulp-short turn is a hole in principle, except where the end is a line's copy (likely).**
- **Where the sliver is:** a window [lo, (lo + τ).lo()] covers less than a true turn. A point of the face in the sliver lies past the window's end, and its copy a turn down lies below lo. No copy of the window holds it.
- **Why that matters:** a crossing contained in that sliver (a partner's vertex or edge meeting the face on one meridian) would be presented in no cell. Unlikely, but not excluded.
- **Where it is covered: when the window ends at a line's copy.** That is the seam start with SEAM3's far end, `(a + τ).lo()`. The sliver then lies inside the seam's copy's enclosure, which is the line's conceded width. Its points are the seam line, read as the cell's side. So under N, seam-started windows are sound.
- **What INNER's end should be:**
  - **in general:** the start's copy by construction, so the window is never short of a turn. That means `(lo + τ).hi()`, main's outward end;
  - **at a line's copy:** the near bound of that copy, conceding only the line's width (SEAM3).
- **One principle covers both:** a window end never lies inside a line, and never short of a turn elsewhere. So INNER should apply only to seam-started windows. Other whole-turn windows keep main's outward end. The strip that INNER was added for needed a line at the end, and windows with no line there never had it.

**2. N or N′: if N passes the full list, land N (likely).**
- **Why N:** it is measured, and its key ("the window would be the canonical `full_turn()`, and the face has a seam") is decidable without a three-way test.
- **Mine is the reason, not the key.** My key (a line holds a window end) states why N works, and it belongs in the README's text.
- **What would change my answer:** if N's full list shows a refusal in a window N moved that had no line at its end, while N′ passes it.

**3. `sheets`' end type: the conservative half must land in this unit (sure about the direction); the full `extent_of` form can be filed.**
- **The risk on `min_separation`'s bare windows:** they carry no facts, so `end_along` cannot see a pole. It reads the pole end as `One`, which is exactly row 3's red, in the unsound direction, on a production path.
- **The minimum:** a boundary without facts reads its periodic axes as `Sheet::Unknown`, the free axis, which is main's behaviour for an unknown extent. It must never read a turn end as `One`.
- **Filing the rest:** the type taken from `extent_of`'s rows, so that a posed line's hull is never matched by bound, can be filed, pinned by row 3 for what it covers. That holds only if the lane confirms `min_separation`'s walk reaches `sheets` only through that fallback.

**4. The landing state, if N's full list is green:**
- the readers on the bullet, with main's two slacks named in PR 9588 (the vacuous touch and the cover's `inward`);
- **the whole-turn window:**
  - where it would be canonical `full_turn()` and the face has a seam, start at the seam and end at SEAM3's near bound of its copy;
  - every other whole-turn window keeps main's outward end. This is the one change from N as measured, and it needs one run: N with INNER confined to seam-started windows, on the cone top, the two-poles face and the ball guards;
- `sheets`: the pole end as a hull of many, kept out of the end fold, and the facts-less fallback to `Unknown`; gated on row 3 with the ±turn, pole and meridian clauses;
- **the pins:**
  - the revolved ball's old clause retired for rows 2 and 3;
  - the two-poles pin reading its width against the end's copy enclosure, three ways;
- out and filed:
  - the line cut, D;
  - the near-end reader;
  - CR_WINLINE;
  - the `extent_of` end type;
- the face-keyed mutants recorded, not gated.

**Then** the eight bodies at all four ε, and hosted.
