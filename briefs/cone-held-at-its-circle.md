# A cone is held at a circle beside its wall

**The row**: `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`, in the version on `oneround/ev-where-a-carrier-is-held` (main's is older). Read all of it: the state, what each mint does, and the steps. **The rule**: `crates/geom-core/README.md`, "Where a carrier is held", on the same branch. Ev approved the cone's paragraph (PR 11370, question 2, 2026-12-26). The paragraph about planes and lines is still being asked, and nothing in this unit rests on it.

**Read first**: `docs/prompts/implementer-discipline.md`, `docs/prompts/ci-and-merging.md`. The reports behind the row are `design/where-a-carrier-is-held/` on `oneround/design-carrier-726132bd`, `-bbc298c6` and `-581626f1`.

**No Co-Authored-By trailer in lane commits. No report names its model.**

## The ground that is moving

- `oneround/stored-direction` (reviewed, landing soon) changes how `Frame` and `Line` hold their directions, and has `oneround/twelve-numbers` (PR 11642) under it. **Branch from it**, as `oneround/cone-held-at-its-circle`, and merge main once both have landed.
- `oneround/conic-root-slacks` (in its fix pass) changes how a cone's arc ends and roots are read. Do not rework those readers until it lands. In step 1 you touch them only to spell the new field.
- PR 10985 (HONEONE's, unanswered) asks whether a cone surface is one nappe. **Hold the radius as a length in either case**, by turning the axis where a wall narrows, as the row says. Do not build one nappe: a face's nappe is decided as it is today.

## Step 1, which is your first PR: no behaviour changes

1. `Surface::Cone` gets its radius at the held point. Every mint gives zero, and its frame stays at the apex. The radius's type says what it may be: zero exactly, or decided positive. A radius that is neither has no way in.
2. **Every read of the apex goes through one accessor on the cone, and no code reads `frame.origin` of a cone as its apex.** The accessor divides the radius by the slope, so its doc says when a reader may ask for it: over a region that reaches the apex. At radius zero it returns the stored point, bit for bit.
3. Whatever evaluates the surface (point, derivatives, normal, distance, the inverse chart) is written for any radius now, since this is the formula that the later steps rest on. At radius zero it returns today's bits, or you show that a moved last place is right.
4. A list, in the row, of every reader of the apex, each with what it needs: the apex as a point of the piece (rulings, apex vertices, mesh fans), or a datum that it could take from the held circle. That list is the work of step 2, so its families are how you cut step 2 into PRs.

**What makes it right**: with the frame at the apex, a golden or a digest that moves is explained or is a defect. And unit rows evaluate a cone at a radius that is not zero against the same cone held at its apex, for walls that narrow by 0.3 to 1e-7 over their length, at the three ε, `f64` and `Interval`. These are the only rows that see the new formulas in this step.

## How it runs

- The review: a single full review of step 1. The step in which mints first hold a circle is tiered when it is specified, and I expect it to be dual.
- One target directory for the worktree, shared with nobody. Push often.
- Before you write step 1: read, count the sites, and send me the shape in at most 40 lines (the radius's type, the accessor, where the formulas live, and anything in the row that the tree contradicts). Go on without waiting for my answer unless the row is wrong.
- Freeze, send the head and the PR body, and end your turn.
