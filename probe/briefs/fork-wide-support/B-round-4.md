## For Ev

**Recommendation (likely): three separate defects that look alike, plus several cases that only resemble them. Each defect gets one general answer, and every per-site repair of the first kind stops.**

Terms. A *box* is a product of parameter intervals B; a *member* is one point p ∈ B. A document is a map p ↦ configuration, and each stored value is a function v(p) on B. At the box scalar `Sym<Interval>` each value carries two things: its *value channel*, an interval computed op by op, which encloses v(B); and its *expression*, a hash-consed graph over the parameter symbols (E12). Its *normal form* is that expression as a polynomial in the symbols with exact coefficients. In the normal form `sqrt`, the trig functions, `min`/`max` and numerically computed values are *atoms*, opaque functions of their arguments. A *read* is any place where a value is consulted rather than passed on: a sign decision, or a validity (domain) check.

**Premise check.** The question is whether "the same parameter enters twice" is one phenomenon. It is one phenomenon in a single way only: the product of the value enclosures is far larger than the image of B. But the cases you were shown come from three different defects that produce that, plus look-alikes:

- **A. The graph knows the function, and the read ignores it.** The margin is an explicit function of p, and the graph holds it. The decision reads only the value channel, which evaluates as if each occurrence of a parameter were a separate number. Instances:
  - PR 7852's margins;
  - PR 7724's offsets read twice and its ~25 sibling offsets;
  - the radius gap `‖w‖ − r` (PRs 7370 and 7686);
  - the invalid denominators `√disc − b`, where `b` is zero at every member but its enclosure is as wide as the box.
  Example: a tilted cap's census residual is `n·(p − o)`, with p_z = top and o_z = top + 0.2. The value encloses ±0.094; the normal form is the constant 6.6e-19, because top cancels. (sure)
- **B. A choice is built as a function of p.** The side reader's ray, and the face anchor of PR 7659. Any point would serve, but the code computes the point from moving values. DESIGN `[scalars]` already rules this out: "a continuous value that varies over the box is no choice". This is not an enclosure problem. Even with a perfect enclosure, the instrument would still be a family of rays where one ray is wanted. (sure)
- **C. The function exists, but no graph holds it.** A foot, a polished root, a march point: an implicitly defined t(p) with F(t, p) = 0, minted as an opaque unknown at `Sym`. Neither A's answer nor B's reaches it. This is E12's named frontier. (sure)
- **Not instances, fixed where they arise:**
  - a period tie carried as the hull of two candidates one period apart. That is an undecided branch carried as a value; a branch is a decision.
  - an angle read off a vector of rounding size (`[simple.conditioned]`).
  - the 2,394 nominal-point escalations. These are at zero width, so there is no box: they are ties against the least band, gates and divisors at a point.
  - the tour's 301 refusals, which are true `assert_bound` crossings. (likely)

**The final state.**

1. **A: every read at the box scalar reads the value's expression as well as its value.** Concretely, it reads the meet (intersection) of the value channel and the normal form enclosed over B, with each atom enclosed from its own arguments' forms. This is PR 7852's form reading, extended in one respect: it covers **validity as well as sign**.
   - A value made invalid only by width is read again from its form. Examples: a divisor whose enclosure reaches 0 although its form does not; `√disc − b` with `b`'s form zero; the radius gap's `s`.
   - As specified, PR 7852 leaves invalid margins out. On the tour's first drive they are half the undecided asks (35,044).
   - Both enclosures contain the real margin, so the meet does too. An empty meet is a kernel bug.
   - It lives in one place, the decide path, and edits no site.
   - With it, "re-spell the reader so its parameter enters once" and `Real::meet_readings` (two spellings intersected) are no longer the remedy for over-wide readings. Nothing more of that kind is built. The landed ones are removed unless a re-spelling is also the well-conditioned `f64` spelling (`[simple.conditioned]`); that reason stands on its own. Of 7724's re-spellings, the quadratic posed about the nearest point is probably one that stays for that reason.
   - Plain `Interval` over a box is only the driver's tier-off reproduction, so it is not a reason to keep a re-spelling. (likely)
   - Where a form misses a cancellation the form is extended, never the site. For the radius gap, √(r²·c) = r·√c where r's enclosure is positive: a rule that reads a value, so it is allowed at a decision but not in the value-free structural question. (unsure on reach; see measurement 1)
   - Your PR 7852 question 2, about what a leaf promises for a member's own `f64` build, is unchanged by this.
2. **B: one mechanism for a choice read off a value, and it already exists.**
   - `Real::chosen_point` ("a point of this value, chosen") is on every scalar. At `Sym` it is a literal, so it is constant in the parameters. It merged for the face anchor on 12-01 (PR 7659) and at `Sym` today (PR 8270).
   - Its admission rule is in substance PR 7835's: "only for a caller to whom any point of the enclosure is as good".
   - So PR 7835's door and its opaque place type are **not built**. The side reader takes its aim and direction through `chosen_point` instead.
   - Two texts are owed you:
     - (i) The geom-core README's re-entry clause (DL5.2) says "a place is never a T", yet `chosen_point` yields a T and no ratified text states it. One sentence states that a choice may be read off a value, as a constant, only where every point of the enclosure answers alike.
     - (ii) The call sites go on a gated list, each with its invariance argument (today: the anchor and the ray), as `register_equal`'s are.
   - Whether a choice should be a `T` or a value with no accessor (PR 7835's form) is the one real fork here. I lean to `T`: one mechanism exists and its consumer (the anchor) stores it. (likely)
3. **C: an implicit value carries its defining equation.**
   - At `Sym` an admitted root is minted with F and its certified enclosure. A read encloses it over B by a parametric interval-Newton step (Krawczyk), and its first-order dependence dt/dp = −F_p/F_t keeps p visible downstream.
   - The dual side of the crossing door already carries exactly this tangent. This is the filed `param-box-certification-of-implicit-quantities`.
   - **Not built now**: no measured leaf is blocked by it, only leaf time. The foot's gap row (read the clearance first) is valid on its own. (likely)

**What stays possible that should not.** A's form reading cannot see through a `min`/`max` that straddles over the box. PR 7724's clamp spellings are exactly that case, so a few of its meets may still earn their place at `Sym`. Measurement 1 decides it.

**Rejected.**
- *A Taylor-model or affine value channel replacing the graph.* It sees through atoms (A's limit) and through implicit roots (C), but it is lossy where the normal form is exact, and it cannot prove identities.
  - E12's rejection of it argued only from identities. Its clause "plain intervals suffice for the real margins" was agent-written and has never been measured; it is false, and goes.
  - A centred (mean-value) reading was measured on PR 7852 and was weaker than the form.
  - Keep it as the possible atom-level complement under C, not as the channel. (likely)
- *Tightening the value channel per operation from the form.* Forms are lazy, and only reads need them. (likely)

**Measurements that decide the open parts** (by the probe lane, all on verb-built documents through the driver):
1. Turn on the form reading at reads, with validity included. Then revert PR 7724's `meet_readings` and its read-once re-spellings, keeping the nearest-point pose.
   - Run it on the tour, the editor's 312 drives and the tilted cut, and measure certified mass and leaf time.
   - Unchanged → those repairs go.
   - A loss → name the select atom responsible; that points at the form's handling of selects, not at sites.
   - Also count how many of the 26,784 `√disc − b` asks, and the radius-gap asks, decide once validity is read from the form.
2. Side reader at `Sym<Interval>` on the slab and on the tilted bricks (±0.05 to ±0.45), three ways: (a) the riding ray with the form reading, (b) the `chosen_point` ray, (c) both.
   - (b) ≈ (c) > (a) confirms B is needed for reach as well as for meaning.
   - (a) ≈ (c) means B is owed by `[scalars]` alone and buys nothing measurable.

**Reversibility.** All three are additive at reads, so they are easy to back out. Removing site repairs is the only step that loses code, which is why it waits on measurement 1.

## For the orchestrator

- **Off-brief finding, load-bearing.** `Real::chosen_point` exists (PR 7659 merged 12-01; `Sym` impl PR 8270, 12-05). No round in `probe/briefs/fork-side-reading/` mentions it. PR 7835's premise that the reader "grants no read of a value's bracket, so there is no way to obtain that line" does not hold on today's main: `chosen_point` is on `Real` with no gate.
  - I did not check that the side reader's aim and direction compose with it. Its default leaves `Dual<Interval>` riding, which is the same as PR 7835's dual detail.
  - PR 7659 / PR 8270 added a value-to-choice capability on every `T: Real`, with no DL5.2 row and no call-site gate. Consider filing a row (owner: ONEHOME / geom-core README).
- **Gap in PR 7852's design.** It reads the form only where the value "reads no sign". Invalid margins (`MarginDiag(Invalid)`) never reach it, though they are the same phenomenon (row: "half that drive's undecided asks are invalid margins … reach no reading at all"). Unchecked: how `sym/quotient.rs` represents a non-constant divisor (as an atom or as a rational form). This decides how validity is read from the form.
- **Hull atoms.** PR 7852's "the enclosure enters … hull atoms" buys nothing for `Period::run_from`'s tie: the children differ by a period at every member. That row's own diagnosis (decide the branch) is right.
- **Brief corrections.**
  - `the-box-lane-escalates-at-the-nominal-point` is zero width, so it is not this phenomenon.
  - `the-census-between-carried-members-at-plain-interval-…` does not exist at that path on `origin/boxfinish/orchestrator`, so I could not read it. I classified it as A (or as a plain-`Interval`-only artifact) without evidence.
  - The tour's first drive is unmoved by any of this (211/301/511 are true crossings), so the case for A rests on the editor drives (142 leaves) and the tilted cut.
- **Provenance.** The affine rejection in E12 is in agent commit 5b17b062e6 (2026-09-03, "proposed"), ratified as part of the E12 whole on #1712. I found no words of Ev's on affine forms.
- **Assumed:** plain `Interval` over a box of nonzero width has no consumer other than the driver's tier-off mode (`drive.rs`, around line 1604). I only checked `editor-core`; tests in `sweep` and `topo` may drive it. If they do, the "remove landed site repairs" step needs their owners' view.
- **Not checked:**
  - whether PR 7724's ~25 sibling offsets are all polynomial, or pass through clamps;
  - M20's finding that the unlogged side-reader checks are undecided in certified leaves. That may be a further instance of B and should be re-measured after measurement 2.
- **Sequencing.**
  - Measurement 2 is cheap and should run first, because it settles PR 7835.
  - Measurement 1 settles PR 7724's meets and the extent of PR 7852.
  - PR 7700's parted-leaf clause still gates both, as before.
