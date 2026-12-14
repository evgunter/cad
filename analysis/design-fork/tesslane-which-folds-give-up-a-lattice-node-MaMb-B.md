TESSLANE fork 12, designer, on M-a and M-b. (Read addendum-2.md and addendum-3.md; arithmetic below computed by me, nothing run.)

**(a) The recommendation stands. The stated cause changes; the README sentence does not.**

The odd cell does not void the answer, it corrects how I stated the cause. I said "counts differ ⇔ refuses" and, in my last `For Ev`, "where they are equal … nothing folds, at any thickness". The second half is wrong, and M-a's cell is the counter-example.

Computed from the lane's numbers at r 0.02, c 0.95: the columns are 47.37° wide from −14.213°, so the first node column is at −61.58°. The first rim chord runs −18.195° to −64.425° (w 46.23°, middle −41.31°). That node is 2.84° inside the chord's span, 20.27° off its middle. On the row at v 135°, ρ = 1 − 0.02·0.7071 = 0.98586, and ρ·cos 20.27° = 0.9248 > R·cos(w/2) = cos 23.115° = 0.9197. So it is past the chord's line and folds, by the row's own inequality. The second column (1.70° inside its chord) gives 0.9172 < 0.9197 and does not. At this thickness a node may stand at most about 2.0° inside a chord's end; at tube 0.1 the allowance is about 15°.

So the cause, stated correctly: **a lattice node at an azimuth strictly inside a rim chord's span, past that chord's line** (ρ·cos φ > R·cos(w/2) on the inner half). There are two ways to get one:
- the counts differ by one: some column stands near a chord's middle (129 of the cells);
- the counts agree, but the window overhangs the rim's ends by e (3.98° here), which puts the outer columns up to e·(1 − 2/n) inside their chords, and the tube is thin enough that this is already past the line (this cell).

The count predicate was a fit that held because at tubes 0.1 and 0.05 the equal-count offsets stay inside the allowance. It is a consequence, not the cause. What I recommended acts on the cause as now stated: with a column at each chord point no node is strictly inside any chord's span, and at a chord's end ρ·cos(w/2) < R·cos(w/2) for every ρ < R. M-b's result on this cell (meshes, no round, at five δ) is that prediction measured.

*README sentence:* unchanged, as both designers signed it in round 3 (with "can be"). It never mentions counts. *What changes is the explanation to Ev:* replace "its rim cut into one fewer chord than the face has columns" by "a lattice column standing inside a rim chord's span; usually because the rim has one fewer chord than the face has columns, and on a very thin tube even when the counts agree". And strike "where they are equal nothing folds at any thickness".

One consequence for the option I ranked low in my first report (chord the rim at the lattice's laid column width so the counts agree): this cell shows it would not have been enough. Only shared points are.

M-b also settles two things I had marked open: δ 0.3 to 0.1 mesh with no correction round under aligned columns, so the "correction point past a chord" class is not reached on these cells; and removal on and off are identical there, as expected.

**(b) Measurements this makes necessary** (none replaces M-d or M-h):

1. *The corrected predicate, on main (no hack, removal off), the same 130 cells.* For the inner face log, per lattice node on the two rows nearest the rims, the largest ρ·cos φ − R·cos(w/2) over the rim chord whose span holds the node's azimuth (φ from that chord's middle). Output per cell: that maximum, and the outcome. Expect: positive ⇔ refuses, on all 130, the odd cell included (+0.005 there). One exception reopens the cause again.
2. *Thinness under the hack.* r 0.02, 0.01, 0.005, 0.002 at c 0.85, 0.9, 0.95 and at c = 1 − r − 0.005 (the largest overhang against the tube), δ 1e9 and 0.1, on main and under the hack. Outputs: outcome, rounds, panics. This tests "at any thickness", which M-b reaches only down to 0.02. A fold here would most likely be in the overhang between the rim's end and the section curve, where no column is aligned to anything.
3. *An overhang longer than one step.* The hack lays no column past the rim's ends; the signed sentence says the lattice "keeps its step past the rim's ends". Cells: r 0.25 at c 0.70, 0.74; r 0.4 at c 0.55, 0.59 (overhang about 30° to 53°, the last over the 50.625° cap). On main and under the hack, δ 1e9 and 0.1. Outputs: outcome, rounds, and the widest column gap the face was meshed with. If the hack leaves a gap over the cap and meshes, the unit must lay those columns; if it refuses, the sentence's second clause is carrying weight and needs its own means stated.
4. *Why the row said "r 0.02: none".* Run r 0.02, c 0.95 on main `ecb3bc6ad` (the row's commit) once. If it refused there too, the row's table is wrong and should say so; if it meshed, something moved the window or the chords since, and that is worth knowing before a row pins this cell.

**For the orchestrator.** The lane's note that one rim "often shows one point fewer" because an end vertex lands a rounding off v1 says the hack's `v == v0 or v1` read is fragile. The unit should read the rim's chord points from the edge's chords, not by comparing chart v, and "deduplicated at 1e-9" should not survive into the code: the clearance bullet says nothing asks whether two points are the same. Two rims within rounding of each other need a rule that picks one rim's points (a node 1e-9 inside the other rim's chord does not fold unless the tube is under about 1e-6 of the ring; computed).
