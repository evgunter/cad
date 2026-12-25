# Review: a volume is a sum at `T` beside an enclosure

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. **The PR stands on another (`scalar/a-bound-answers-the-side-it-bounds`, not yours to review), and on main.** Yours is

    git diff $(git merge-tree --write-tree 955268649ac b3aac4e1447) 746009445e5

Row: `work/scalar/volume-bracket-ends-are-t-fields-built-from-f64-bounds.md`. Implementer's brief: `briefs/a-volume-is-a-sum-beside-an-enclosure.md`; the decision it builds: `briefs/fork-bound/decision.md`, point 6. Rules: `crates/geom-core/README.md` DL5.2; `crates/topo/README.md` on a shell's role; DESIGN `[scalars]`, `[tolerance.recourse]`.

**In one line.** `MassProperties` holds the closed-form faces' sum at the scalar, and beside it the quadrature faces' enclosure; the two meet in a decision or a report, and no middle of an enclosure is a `T` any more.

## Claims to falsify

1. **At `f64` nothing moves**: no sign, no number that a person reads, no golden. The author had finished no test set at the frozen head, so this is held by construction only. The reported numbers are said to be summed in main's order, face by face. Compare base and head to the bit on bodies with closed-form faces only, with quadrature faces only, and with both interleaved in the face order (a plane between two spline walls is what shows an order).
2. **No sign that decided on main fails to decide here**, at `f64`, `Interval`, `Sym` and `Sym<Interval>`; that is a stop. The bracket is `closed + quadrature` where it was `closed + middle ± pad`, "narrower and not wider": look for the body where it is wider. Thin shells whose volume is near zero are where a sign turns on it.
3. **One decision, `less_between(-hi, -lo)`.** Is its record (name, lever, margin, what an escalation says and how a drive splits it) the one that the callers of the role and of a claim read before? An enclosure that is refused, that is unbounded on one side, or whose ends are the same value: what does each give, and does a refused enclosure anywhere turn into two ordinary numbers? `VolumeEnclosure::volume: Option<Ends>`: who takes `None` as zero or skips it?
4. **`Straddles` could never be built.** The PR removes `ShellClassifyError::Straddles`, `BracketEnd` and `ShellRole::decided_at`, and says that production on main never built it. Check on main, at every scalar. If one path did, its refusal is gone here.
5. **A claim** (`relation_step`, `ClaimEnd`): its expression stays at `T`, and the quadrature's end joins the other allowance outward, on the right side for `at least`, `at most` and `equal`. Nothing divides a volume by an area (Ev's ruling on PR 10110). The told tolerance (`HoldsAt`) is said to hold when typed back "to that sum's last bits" at an enclosing scalar with a quadrature face. On main it holds: is that a promise lost, who types it back at such a scalar, and can the same order of summing give it back?
6. **At a dual** `closed` is the whole volume with its true tangent. By type, or by today's callers? What does a body with a spline face give at a dual, and does it say so, or give a volume without that face?
7. **Every reader.** 30 test files had read a bracket and would have gone on compiling with a point; they were found by a temporary type. The same trap waits in the *demos* and in any code that is generic over the scalar: look there. A reader outside the tests that takes `.volume` (now an `f64`) where it means a `T`.
8. **Python, the viewer, the demos** print the same numbers.
9. **The rows would have caught it**: put the middle back as a `T`; swap the enclosure's ends; drop the pad; sum the quadrature first; answer `None` as an empty interval.

The style lane is the other half. `props.rs` moves about 1,200 lines: is what is left shorter and plainer than what was there, and do the docs say what a reader needs to choose between `closed`, `volume` and `enclosure()`?
