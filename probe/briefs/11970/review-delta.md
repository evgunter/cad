You were one of the two reviewers of PR 11970 at 28a61885dc5. This is the DELTA review of its fix pass, at the FROZEN HEAD that your prompt names. Both reports and the decisions on them are `probe/briefs/11970/findings.md` at 344b84baeb52525582bc12978c1eeebc14abfdc5: you may read the other report now. Your first brief still says how to work and what a finding looks like; what this page says goes before it.

The delta is what the branch itself changed since 28a61885dc5, main's merges left out. The fix pass is long, and the rule for an edge that the plane holds was changed twice in it, so read `corner_pass.rs`, `splitting/neighborhood.rs`, `plane_side.rs`, `link/forms.rs` and the two new sections of `link/README.md` as they stand and not commit by commit. The PR's body is new as well: read it. All of these are hypotheses.

## What changed in answer to the findings

- **A's M1.** An edge's side is `Off(side)` or `Held(..)`: in the plane over its OWN length. Under half a turn beside an edge off the plane the corner passes nothing; at half a turn or more the edge is taken along the plane's line, and the distance between the two is not asked; under half a turn between two held edges each edge's bearing is read at the face's reach.
- **A curved wall** is asked at every edge held in the plane which way the wall goes past it (`sweep`), and refuses in band.
- **A's M2.** The refusal of a flanged cone turns from `ConsecutiveOnSectors` to `SliverSector` at the seam's foot. The cure is a row.
- **A failed join names its vertex** (`short_side`, `leaves_past_the_band`), asked only after the join has failed.
- **`line_pairs`** asks over the face, as rule (a) does, whether the face is crossed.
- The reading of two bent walls left the PR. `off_plane` reads one wall against its own tangent plane.

## Claims to falsify

1. **Nothing that main builds right is refused or built otherwise.** The author's counts say 0 lost of some 260,000 poses. Run your own first generator on this head against today's main, then a generator that is neither yours nor theirs: corners with TWO or THREE edges held in the plane by their shortness, at different bearings, on faces that also have a long side; the same under planes that slant along the held edge; held CURVED edges. ε 1e-9, 1e-6 and 1.37e-12. A loss or a wrong body is a MAJOR.
2. **"What lies past its far end is that end's own corner's to read."** This is the argument that the whole rule stands on. Is there a pose where BOTH ends' corners leave it out, so that a side of the plane is passed and nobody reads it, and a body comes out? The far end may be a corner under half a turn, a slit's tip, a smooth point, on another loop's vertex, or joined to the near end within the band.
3. **The new builds are right.** 11,648 of report A's family, of which 2,485 cut off less than the band may hide, and some 3,600 of report B's that are judged by the two volumes' sum alone. Take a sample of both kinds and judge them another way: which side each vertex of the two parts is on, the faces' areas, a second cut, the same pose turned.
4. **The refusal after a failed join says what is true.** Does `short_side` or `leaves_past_the_band` ever name a side or an edge that has nothing to do with the failure, as in a body with a short side elsewhere? With `among` at `None` it takes the first in the body. A user who is told of the wrong vertex is told something false.
5. **Over a box**: record and answer against the members', with a side that is held at some members and off at others, and a corner whose turn passes half a turn. The body says that the second cannot be built; is that so?
6. **The rows can fail.** Two mutants of your own, one of them in the arm "under half a turn beside an edge off the plane".

Style: only what the fix pass brought in. Weigh Q5 and Q2 above the rest: `corner_pass.rs`' header, and the three sentences that say why a distance is not asked (there, in the README and in the plan).

## How much

About an hour and a half. Read first. Claims 1 and 2 come before the others. If you demonstrate a MAJOR early, say so at once and carry on.

Your final message is the report, at most 100 lines: a verdict on the ladder, the findings (DEMONSTRATED or BY-INSPECTION, with a confidence), one line for each of your old findings (cured, not cured, or not looked at), `## Style`, and what you ran and what you only read.
