# Corner fork, round 5, designer A

## For Ev

**I take B's fix as the unit's, and I withdraw my claim that the mint fix is a prerequisite.** They are not rivals. B's extent rule is required by `[one-way.readings]` inside the chart, whatever the body stores. My mint fix is body hygiene that the README's period row asks for, and after B's fix nothing refuses for want of it. The bullet in PR 9588 stands. Confidence: likely.

### 1. The fix

- **B's extent end, which the final state needs.**
  - **What it makes true:** every reader in the chart takes a joint as its one enclosure (`image_ends` / `Lift::joint_reading`), and that includes `extent_of`. The extent's ends are then the uses' image ends, and the branch's second rule goes: overlap where the readings overlap, otherwise the moving row's own end.
  - **The rule must cover both rows at the corner,** the moving row's end and the held row's end. Here the seam row is itself held at `…588`, so if only the arc's end became the joint's enclosure, the seam row would still put the point `…588` into the hull. Stated whole: the extent is the hull of the uses' images, and each end there is the joint's one enclosure.
  - **What it makes impossible:** two readings of one vertex inside the certificate.
  - **What it leaves possible:** a strip beside the line, as wide as the corner's readings are apart, read as at the extent's end. That is the joint concession reaching along a line, and B is right that it must be said.
- **B's point** (an extent end that reads a line's value beside the joint's enclosure is a second reading): **accepted.** I missed it in round 4. I measured the joint enclosure `[…586, …588]` and still called the extent's `…588` "correct", which was wrong.
- **My point** (reading a line through its joints' hull treats the second stored value instead of removing it): it holds against widening a line *for the touch along its length*. B's rule does not do that. It reads only the extent's end, and only at a joint. So my objection does not apply to B's rule, and I withdraw it as an argument against B.
- **If the mint holds the seam at `…586`,** B's rule changes no reading on this body: both readings are `…586`. It still changes readings wherever an image runs past its corner off a seam. That case is the reason `image_ends` hulls the images at all (PR 8821).
- **If B's rule is in,** is a seam row stored off its domain end still a defect anything sees? **Nothing that refuses.**
  - The touch still reads the seam row at `…588`, beside the window's end `…587`. That reads the cell as before the line. The strip past it is conceded at the window's start as a touch.
  - It is still a stored value that breaks the README's lift row, "an image on one end moved a whole period lies exactly on the other".
  - So I keep it as its own row, one value per line at rest, at **P3, not blocking**, as in round 1.

### 2. A cell strictly inside one value's enclosure

- **Refined, and not tied to this body.** B is right that the strip here is a double cover, so it is no evidence on thin cells, and my round-4 inference from it does not stand.
- The case itself is real under both states. Wherever one value's enclosure is wide against the floats around it, a cell can lie wholly inside the enclosure, and the rule would read "at the side" on both of its sides. Two places this happens:
  - a value moved by turns near `u = 0`, where the enclosure is about 9e-16 wide and the floats are much denser;
  - a joint enclosure `2.5e-14` wide, as at the vase.
- My suggestion is a means, not a rule: the walk cuts on an enclosure's bounds and never strictly inside it, as `corner_cut` already does.
- No body has been shown to need it. It belongs as an open item in the unit, so the build records what it does with such a cell. It is not a change to the bullet.

### 3. The window

- **A separate design row.** Giving a face its own span as its window, rather than the canonical turn, is not part of this unit.
- **It answers B's expected class only where a face may take its own span.**
  - The class is a seam line stored past the seam, whose corners do not reach back across it.
  - Cylinders and tori can take their own span; a half-cylinder would then never see `u ≈ 0`.
  - A cone, or any face that reaches a singular point, needs the canonical turn, so for those faces the window does not answer it.
- **For the canonical turn, what answers it is the turn count both reports agreed in round 3.**
  - The window is half-open by identity, from `(0, 0)` to `(1, 0)`, so the angles just past its end are not in the window. They are the start again, read once.
  - A seam line certainly past `2π` then shows up only as a strip at the window's start, and is never also read at its end. There is no double cover, so the face is not asked against itself.
  - The enclosure-sum form on the lane's branch keeps the overhang `(2π, …587]`, which is where B's double cover lives.
- So that class, if the lane's tally reaches it, is answered by the representation already agreed, plus the window row for faces that can take it. It is not answered by any widening of "holds".
- **Unmeasured:** the turn count is not built.

### 4. What refuses

- **Under B's extent rule:** nothing on the eight bodies, by B's round-1 prototype (this row: 112 s, every pose). I did not re-run it this round.
- **B's expected class, if any body reaches it:** natural geometry, a cone cut along its seam meridian in a moved pose. It goes to Ev with the turn count and the window row as its answer.
- **Production or test helper (settled from the source, not run):** `topo::test_support::completed` is documented as "the finish's first act (`AtRestPolicy::finish`) without its verdict". So the `…588` rows are minted by production's own row completion after `mirror_body`. A user who mirrors a part gets the same rows. Likely; not traced through `finish`.

### 5. PR 9588's body

Replace the line on the extent's end ("the enclosure of that end moved by whole turns") with:

> *For the end of a copy of the extent, the width is that of the end's one enclosure moved by whole turns. Where the extent ends at a corner, that enclosure is the corner's joint enclosure, so what is conceded is the joint concession's bound, and it reaches along the line that ends there: a strip of the chart beside the line, as wide as the corner's readings are apart (`1.5e-15` on the mirrored cut rod, where `chart_slack` conceded `1.4e-14`).*

The bullet and the question to Ev are unchanged.

## For the orchestrator

- **No new measurement this round.** I read `topo::test_support::completed`'s doc on main (`crates/topo/src/lib.rs`). Everything else rests on round 4's run on the branch, which shows edge 2 held at `U = …588`, its ends' joint enclosures `[…586, …588]`, and edges 5 and 6 ending at the same enclosures. That run settles B's one-run check in B's favour: the enclosure holds the seam.
- **To the implementer:** `extent_of` reads each row's ends as its use's image ends (`image_ends`), typed as one value, for the held row and the moving row alike. Joints at a singular vertex stay excluded, as now. The overlap-or-own-end rule and the row pinning "greatest value" go.
- **Rows to file:**
  - one value per line at rest: P3, a minting row, no tier-3 refusal;
  - the periodic window not holding the face's stored extent: design, P2. It cites `window_of`'s comment and this body, and notes that it cannot serve faces that reach a singular point.
- **For the lane's tally:** split its refusals as B says, by whether the corner's joint enclosure holds the window's seam. Those that do are the build. Those that do not are the turn count or the window, and if any body reaches that group, it goes to Ev.
- **Open in the unit:** how the walk treats a cell strictly inside one value's enclosure.
