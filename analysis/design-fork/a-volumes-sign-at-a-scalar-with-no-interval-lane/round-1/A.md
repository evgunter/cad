## For Ev

**Recommendation (likely): there is no volume-sign read without an interval lane, so delete it rather than repair it.** A volume's sign is a selection: it returns a role and no number. Every scalar the kernel has reads it in interval arithmetic at its value scalar, where the enclosure is the bound. `rounding_bound`, `ROUNDING_TERMS`, `certify_role`'s lane-free arm and `SignLimit::Scalar` go, and nothing replaces them.

Terms used below:
- **Value scalar** (`Real::Value`): the scalar with its tangent removed. It is the scalar itself at `f64`, `Interval`, `Probe` and `Sym`; it is the base at `Dual<f64>` and `Dual<Interval>`.
- **Measuring lane**: the certified quadrature that gives a curved-cut face a flux enclosure.
- **Certifying read**: the walk's faces re-derived in interval arithmetic about a vertex of the shell (`rederive`), whose enclosure's sign is the role.
- **Structural door**: a `_structural` twin, documented as "the door holding no certified lane, check 7 made through the closed form".

### Premise check

The brief's case, "a scalar with no interval lane", is two different things under one `Option<T::QuadLane>`. Neither is a scalar that lacks interval arithmetic.

1. **A dual** (sure). Its value scalar certifies. Three ratified texts already say who decides at a dual:
 - DESIGN `[scalars]`: "`Decide` classifies the value only".
 - geom-core README DL5.3: a selection is taken "on its value alone", and one "reached through the value view may rest on certifying arithmetic at the value scalar".
 - DUAL-DESIGN DL3 (your signed text, PR 8350): "a reading of a verdict, a certificate or a tier-3 fact takes the base body".

 `ScalarLanes::within_band` (your ruling, PR 7898) is this exact shape, already built: a dual forwards to its base on the value part and no scalar comes back. The unit `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (cut from PR 8350, dispatched) applies it to one caller, the piece sort. So the dual half of this question is ruled; what is new is doing it once in the reader, not per caller.

2. **A structural door at a certifying scalar** (sure). `f64` has the lane; the door does not pass it. The one argument carries both the measuring lane and the certifying read, so giving up the first silently gives up the second. The doors' own doc says the twin gives up "the quadrature's REACH, never the verdict on a body the closed form computes", and the code breaks that sentence. The separation already exists: `role_walk` takes `measure` and `certify` apart, and point containment's `at_infinity_side` measures in closed form and certifies through the lane, in production.

DESIGN `[coincidence.booleans]` (your `[ev]` needle-class PR) says a role is read off "the certified sign of its volume", "certified by its enclosure alone". The lane-free arm's `[V − b, V + b]` is, by its own doc, "a stated bound, not a certificate". It was never an instance of that clause.

### Worked example (from `shell_role_reader`'s needle rows, ε = 1e-9)

A unit-long needle 1e-8 across has V = 1e-16 m³ and is a valid body.
- **Certified door, `f64`:** the role is read off the exact polygon volume, and the needle validates.
- **Structural door, `f64`:** `b` is about 5e-14 (my estimate from the formula), larger than V. The door refuses `VolumeSignUnresolved { Scalar }` with the words "this scalar carries no interval to certify its sums". That is false of `f64`.
- **`Dual64`, same recipe:** the same refusal wherever no aimed ray reads the role first. A dual build can therefore stop where its own base build goes on.

`b` is a charge on a sum the interval lane has already re-posed (the exact polygon volume; each face about a vertex of its shell). Under your ruling it goes with that re-posing.

### Final states

**A. One certified reader, at the value scalar (recommended).**
- The role read stops taking an optional certifying lane. It is a per-scalar read on the value channel, shaped like `ScalarLanes`.
- One sentence per scalar: at `f64`, `Interval`, `Probe` and `Sym` it is the scalar's own interval re-derivation. At `Dual<B>` it is `B`'s read of the body's base values, the base build's role bit for bit, with no derivative entering.
- Structural doors keep one meaning, "measure in closed form only", and certify the sign like every other door.
- What it makes true:
- Every role is an enclosure's sign, so it is right by containment.
- A refusal is `Open` (the body's own rounding), `WorldOrigin` or `Quadrature`, each true. No refusal blames the scalar.
- No rounding bound exists at a non-`Interval` scalar.
- A dual's role is its base's, and the certified and structural doors agree on every body the closed form computes.
- What it leaves possible: nothing new. An open enclosure is still refused loudly.
- Consequences:
- The needle rows flip from `Scalar` to the certified door's answers.
- `SignLimit` loses an arm, and the Python sentence for it goes.
- `MassProperties`' reader rule becomes "re-derives it".
- At a dual it needs the body's base values, which is the dispatched unit `a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map`. That is sequencing, not design.
- Reversible: yes. The arm and bound could be re-added behind the same reader.

**B. Decide on the bare `f64` sum** ("well conditioned, then exact"), now that faces are read at the face. Rejected (likely).
- The sign of a divergence sum is a cancellation. Its conditioning is set by the body's shape (a thin curved wall cancels R·A down to t·A), not by a pose a formula fixes.
- The sign is bandless by your clause, so the admission headroom does not cover it.
- On a body thinner than its rounding it guesses silently, and it cannot tell that it is in that case. That breaks "never guessed".

**C. No lane, no sign: always refuse.** Rejected (sure).
- It holds no bound and reports no wrong role.
- But structural check 7 could then never pass.
- A dual build would refuse wherever no ray reads.
- The refusal's reason would still be false at `f64`.

### Ratified text I would change

- geom-brep README `[geom-brep.face-anchored.bound]` describes `rounding_bound` and retires with it. It was agent-written in a fix pass (`git log -S` finds "onedoor fix 2") and is not a design choice.
- No change to DESIGN, DL1, DL3 or DL5.3. A applies them.

### Confidence

- Recommendation: **likely**. The residual doubt is whether today's value views reach everything `rederive` reads at a dual before the body map lands; I did not run that.
- The dual half is already ruled by ratified text: **sure**.
- The measure/certify split works at `f64` with no quadrature lane (`at_infinity_side` does it): **sure**.
- `b` is not a certificate: **sure**, by its own doc. I did not search for a body where it reports a wrong role.
- The estimate `b ≈ 5e-14` for the needle: **likely**. It is computed by hand from the formula; the test pins only that the sign is unresolved.

## For the orchestrator

**Context the brief lacked.**
- PR 8350's state and its dispatched units decide the dual half: `work/boxfinish/the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel.md` and `a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map.md`. I found them through DESIGN-FORK-LOG row 8350.
- Option A generalises the piece-sort unit: do the read in `certify_role` / `role_walk`, and that unit's site, `at_infinity_side` at a dual and the structural doors all inherit it. Consider folding the two, or sequencing this after the body map.
- The tally issue's own closing question (may a structural door measure in closed form and still certify?) was left "for the orchestrator" and never answered. A answers it yes.

**Errors in the brief.**
- `validate::shell_role(…, None)` and "the census's gate-shell filter" as lane-free readers are stale. The census reads `census::gate_role` through `T::quad_lane()`, and no census runs at a dual.
- The production lane-free sign reads today are:
- at a dual: `pieces::sort_into_pieces` via `ShellRead::of`, and `solid_contain::at_infinity_side`'s certify lane;
- the `_structural` doors at any scalar, whose callers are tests, probes and `topo/examples/lane2_e2e.rs` only. No production caller outside `topo` exists (grep over `crates`).
- `shell.rs`'s role read is generic, but the shell door is absent at a dual.

**Not checked.**
- I ran nothing; everything is read from `origin/main` at `3977ab921e`.
- I did not open the designers' cuts on `boxfinish/briefs`.
- I did not verify that `Surface` / `Curve3` value views cover `LoopEdge`, `FaceRun.about` and the polygon route's vertex points. The piece-sort unit's opening note covers the same ground.

**Off the question.**
- Three docs still describe the pre-PR-5119 behaviour ("decides on the walk's own sums", "can give opposite verdicts", "can read a role the certified door refuses"): `validate_geometric_structural`, `validate_pseudomanifold_structural` and `classify_shells_structural`. They are stale now and moot under A; fix them in the same unit.
- Under DL3 as signed (no tier runs at a dual, a dual makes no finding), the `_structural` validators at a dual have no meaning, and at `f64` no production caller. Whether they survive is the PR 8350 units' question. A does not depend on it.
- `props.rs`'s Dual impl has a duplicated doc line above `spline_chart_meetings` ("The arm reads certified enclosures…" twice).

**Housekeeping.** I made no worktree and no build. My scratch copy of three files under `~/.local/share/cad-work/designer-6ce951eb-notes-x7q` is removed, and nothing in `/home/user/cad` was touched.
