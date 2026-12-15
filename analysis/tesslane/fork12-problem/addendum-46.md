# Fork 12 — addendum 46: both of you said yes; the runs so far, and one branch of the rule that does not hold as written (2026-12-15)

The same for both of you.

## 1. Where it stands

Both of you signed addendum 45's text (lines closer than `⟦NAME⟧` of
the division's step, or that the fold read cannot resolve apart, are
one line …), with B's clause that both thresholds apply to a division
point beside an undroppable line and to two such lines alike, and A's
line for the PR body about the residue that needs a shallow tangent
and a small far rim at once.

## 2. What the lane has measured under that text (its figures; I have not re-run them)

- **Small far rim** (ring 1e-6, tube 1e-7, moved by 500 on each axis;
  2⁻²⁰ of a step is 0.49 allowances there): main meshes all 16 cells.
  With one allowance in place of K, a cell refuses at 1.2 allowances
  (`UnresolvedWinding`), as B predicted. Under the text at K = 16 and
  K = 1024 every cell meshes; the least laid piece reads 13.5 times
  the bound at K = 16 and 744 times at K = 1024.
- **Two ends** (a brick turned about z so two circles end g apart):
  every cell meshes in every state, K = 1 included (least dot 1.22 at
  1.5 allowances: the third corner is a section chord point well off
  the rim). Under the text the ends are one line from 1e-15 m up to
  0.99 of the fraction and two lines at 1.01; the end standing off the
  merged line by nearly the whole fraction reads over 1e3 times the
  bound at tubes 0.005 and 0.001; the line is the rim's own end bit
  for bit.
- **The 100 controls**: all mesh with no fold or correction round;
  K = 16 and K = 1024 give identical bytes; no division point is
  dropped; shortest rim piece 5.3e-3 of a step.
- **Tangent cell**: at α = 1e-4 the boolean refuses the body (a typed
  escalation, on main too); α = 1e-2, 1e-6 and 1e-7 build, and at 1e-6
  the kernel holds the edge and the rim's end as distinct things. The
  mesh runs there are not in yet.

## 3. The branch that does not hold: a rim with no end in the cluster, shared by faces that place the line differently

The lane's report is at the foot, word for word. In short: no body it
could build puts two physical ends within the fraction on a run with a
face that owns neither, so it forced the threshold wide on the
split-equator cell to run that code. The faces did what the text says:
a face that owns neither end took the lesser coordinate, and a face
that owns one took its own end. But a **full-circle rim shared between
one face of each kind** has no end of its own there, takes a chord
point at every line of the faces it bounds, and so got **both
positions**. "One line" is then two chord points on that rim, as far
apart as the two ends were.

At a physical threshold that distance is what the merge was for: two
points a few allowances apart on one rim, the shape that refused in
the regression. The lane has not built a physical body with this
topology, and says so.

## 4. The question

What does the rule say on a rim that has no end among the merged
lines? Either the text already answers it and the probe misreads it
(say which words), or the text needs a clause. If a clause: write it,
say what it makes true on that rim and on each kind of face, and say
whether "each rim's own end serves on its rim" survives it, since that
clause is what keeps a rim's chord on its own vertex.

The lane's two candidate fixes are in its report as its own inference;
they are data, not a recommendation of mine.

---

## The lane's report, word for word

(a) THE OWNS-NEITHER BRANCH: it runs, and it shows a FLAW in the rule as written. Measured, with an artificial threshold.

The cell: I could not build a run whose physical ends fall within 2^-20 of a step with a face owning neither. In every body I built (one-rim, the two-ends turn, the quarter-arc turned about z), each face owns one end of the pair. Turning the brick also tilts its other faces, and that destroys the v-rims I needed.
So instead I took cell A (quarter-arc torus, brick y > 0.3r, r 0.05, c 0.8798), where faces 3v1 and 6v1 hold only full-circle rims and own no end at all. I forced part 2's threshold to 0.03 rad (LANE_R2=U0.03) and set part 1 to 1/1000 of the step. That merges the end clusters {−333.198°, −331.620°, −330.160°} and {−29.840°, −28.380°, −26.802°}. This exercises the code path; it is not a physical threshold. δ 1e9 and 1; both mesh (162 triangles) with no round.

What the faces take:
- 3v1 and 6v1 (own neither): the lesser of each cluster, 330.1597° and 26.8019° in their charts (COLS), as the rule says.
- 1v11 and 2v5 (each owning some members): their own end, per the rule ("each rim's own end serving on its rim"). For example 1v11's line is its own end, not the lesser.

THE FLAW: rim 6v1 is held by 1v11 (an owner) and 3v1 (owns neither). It is a full circle, so it has no end of its own to serve. It is laid from the union of both faces' lines and gets BOTH positions from one cluster: on 3v1, B40 at 330.1597° (3v1's lesser) and B41 at 331.6198° (1v11's own end), 1.46° apart. Rim 8v1 (2v5 and 6v1) does the same: B51 330.1597° and B50 28.3802° beside B49 26.8019°.
So "one line" is not one point on a rim shared between a face that owns an end and a face that owns neither: the rim carries every face's choice.

Inferred, not run: at a physical threshold, two ends 1.5 allowances apart on such a run would leave a 1.5-allowance piece on the shared rim. That is the shape that refused in the regression (dot 0.948 of the bound).
Inferred fixes, not built (design is the designers'):
- the whole run takes one position for the merged line (for example the lesser everywhere), and each rim's own end still serves on its own rim;
- or the rim is laid from one face's choice only.

Not tested: a physical body with this topology. Unchecked: whether the two positions on 8v1 also leave a sliver triangle (here they are 1.5° apart, so no).

(b) Far rim under State 3 K 1024 at δ 1e9, 1 and 0.1, ε 1e-9, 1e-6 and 1e-12: the results are in, and I am reading them now; they follow next.
