REPORT B: a-reached-cap

Read at origin/main 594c3d177. No code was run: every claim below is from reading.

## Recommendation

**A reached cap means the kernel stopped working with the question still open. It says nothing about the input.** So it is a fourth kind of failure, beside a kernel bug, a bad input and an unbuilt feature. One type says it, only a spent work counter can make that type, and its recourse is to raise the work limit.

**What makes a number a cap is one test: what would a larger number have changed?**

| A larger number would change | It is | When it is reached |
|---|---|---|
| only whether there is an answer | a **cap** | the typed refusal designed here |
| nothing: finer pieces say nothing new | a **floor** (a resolution) | the decision's own ending (a margin in band, a precision limit). If the loop always ends sooner, no outcome at all |
| nothing: the bound stopped improving | a **stall** | a limit of the method, `descent::Stop::Stall` today |
| the answer itself | a **setting** of the construction | nothing: the loop is done |
| which inputs are admitted, before any work | an **admission limit** | a refusal of the input, naming its size (row 1) |

**The invariant: raising a cap can turn a refusal into an answer, and never one answer into another.** This makes caps safe to configure, to leave out of the document and to change mid-session.

Confidence: the class and the test, `sure`. One counter type and one standing, `sure`. One run-wide factor as the configuration, `likely`. The ladder rank, `unsure`.

## Premise corrections

1. **"Reached cap" is several things under one word** (the table). The grep finds 210 lines, not about eighty, and many are not loop bounds.
2. **Some sites merge a cap with a floor, so retyping them as they stand would be wrong.**
   - `carrier_image::capped` is true when the rounds are spent, when the knots are spent, or when `asked == 0` (no span can take a knot, a floor). A collocation that no longer solves is reported the same way.
   - `ruling.rs::spent_on` is `width <= FLOOR || spent > BUDGET`.
   - `drive::BudgetKind::Resolution`, `CellBudget::Resolution` and `CellBudget::RunFloor` sit inside budget enums, though the first two's docs say that widening a budget does not move them.
3. **The configurable half is not only future work.** A recourse must be a change that would answer the refusal. While the caps are constants, the one true recourse does not exist. `FitError::BudgetExhausted` already tells a person to "raise FIT_REMOVAL_BUDGET", which is a Rust constant.
4. **The brief's evidence has moved.** `a-budget-refusal-drops-the-node-it-stopped-on` is closed (PR 9696). Ev approved deleting `TRIM_IMAGE_SPANS` on PR 9813 (2026-12-23), so it should not be converted.
5. **The certread row is not a cap defect.** A sign already decided over the enclosure cannot change in a sub-box, so that leaf should stop at once. The budget is only where the mistake shows.

## What the code lacks

Nothing represents "the work ran out". `bisect::Exhausted` is an empty struct and does not say which budget. `descent::Work` is a second counter; the drive and the clearance engine keep their own. So each caller chooses a story:

| Site | What the caller is told |
|---|---|
| `IMAGE_ROUNDS`, `IMAGE_KNOTS` | `ImageRefusal::Miss`: the certificate's limb 2 refusing the edge |
| `WALK_BUDGET` (`walk_loop`) | `None`, merged with other causes, then `Unread::Loop` standing `Limit`: "no band moves a winding count" |
| `SAMPLED_BUDGET` | `Near::Unsettled`, merged with "the carrier has no speed bound" |
| `RUN_BUDGET` | `Unsettled::Exhausted` through `cross.rs`, and `PoseRefusal::Meter` through `pose.rs`: one event, two names |
| `PIECE_BUDGET` on a spline | `Refusal::Unsettled`: "loosen the tolerance, as a last resort; may indicate a kernel bug" |
| `SSI_MAX_CELLS`, `SSI_MAX_STEPS` | their own arms, with levers or the last resort |

## The design

**1. One counter, one token** (`geom_core`; names are placeholders).

```rust
/// A work bound: what it counts, and how many by default.
pub struct WorkCap { counts: &'static str, default: usize }
/// Work left under a cap. The only maker of `CapReached`.
pub struct Work { .. }
impl Work { pub fn spend(&mut self, n: usize) -> Result<(), CapReached>; }
/// The work ran out with the question open. Private fields, `Copy`.
pub struct CapReached { cap: &'static WorkCap, allowed: usize }
```

- `bisect::Budget`, `bisect::Exhausted` and `descent::Work` become these.
- A `CapReached` cannot be made without running a counter out, so a floor or a stall cannot claim to be one. A loop that uses the counter cannot say anything else.
- The question's own refusal holds the token beside what it already names: the edge, the face pair, the enclosure reached. **No generic "how far it got" field**: progress has no meaning common to all questions, and the row's sketch of one was not decided.

**2. One standing and one ending.** `Refusal::Capped(CapReached)` and `Ending::RaiseCap(CapReached)`, read through the `Standing` trait that DESIGN already ratifies. A caller at any door then asks one question of any refusal ("did this stop at a cap, and which?"), and a script can raise the limit and retry. This belongs on top of `work/onecopy/row-2-is-a-typed-standing-in-code.md`. Example:

> Whether this edge lies on the wall is not decided: the kernel stopped at its limit of 4096 knots. Recourse: raise the work limit, or move the geometry …

The lever appears only where the question has one. "Loosen the tolerance" is never offered, since raising the limit is another way through. No ending suggests a kernel bug.

**3. Who is told.**
- *A reader with another sufficient reading* goes on. A reached cap means "this reading did not answer", and never "off", "near" or "tangent".
- *A ladder where nothing answers* refuses. Where which rung answers chooses the result (`Answering::First`), it refuses at the capped rung, as it does for any kept rung.
- *The box driver* bisects the leaf, as it does today for any undecided failure, since a narrower box can need less work.
- *The person* gets the question, the cap, the value in force and the recourse.

**4. One work bound per question, and every refinement also has a floor.** Ev approved the first half on PR 9475. The second is new: a refinement stops at the size below which the band can read nothing new, and ends there in its decision's words. Without a floor, input in the band spends any budget: `PIECE_BUDGET`'s docs name two rows that run out for exactly this reason. "Raise the limit" would then be false advice. A depth count becomes either a floor stated as a length or nothing.

**5. Configuration: one factor per run**, default 1, multiplying every kernel-owned cap.
- A person cannot act on "curve-pair pieces", but can act on "allow more work".
- Each cap keeps its own unit and default, as PR 9475 has it.
- A budget that a caller already states (a measurement's, a drive's, a run's member budget) stays in that question's unit, and the factor does not touch it.
- It reaches kernel code as an argument, never read ambiently. Unlike ε it may change between calls, so it cannot live in ε's once-set lock.
- It is not in the document, because no answer depends on it.
- A stored capped refusal is keyed by the limit, or not stored.

**Worked example: `carrier_image`.** It builds an image, and if that build hits its cap after landing on a side, it builds a second one with breaks there. A larger cap could let the first build succeed and return a *different* image. README C2 says the image is one function of the curve, the wall and the band, but today the cap is a hidden fourth argument. The fix is to take the breaks whenever the path lands on a side, not after a cap. After that the cap can only refuse. This has to come before the image's cap is configurable.

## Alternatives

- **A `CapReached` arm in each error type, with no shared standing.** Smaller. It lost because each type would still choose its ending, which is today's defect.
- **Fold it into `Refusal::Unsettled`**, where `Exhausted` stands today. It lost because that standing's ending is to loosen the tolerance and suspect a bug. Both are wrong for sound input that is merely complex.
- **An options struct with a field per cap.** The most control, and the one to choose if Ev wants to tune one search alone. It lost because it makes internal algorithm choices public API, and the person cannot tell which field matters. It can be added later over the same `WorkCap` declarations.
- **Every caller states every budget, as measurement does.** It lost because a boolean's caller does not know that a curve-pair walk exists.
- **No caps, only cancellation.** It lost because a run nobody watches would hang, and a time-based stop is not deterministic.
- **Leave as is.** Not coherent with PR 8918.

All of this is reversible. The factor is the easiest part to change.

## Ratified text to change

`[loud-failure]`, a fourth bullet:
> - **a question still open when its allowed work ran out** gets a typed refusal that names the limit. It says nothing about the input.

`[failure]`, replacing the paragraph "Every traversal is bounded":
> **Every traversal is bounded: never a hang.** A question that refines until it resolves ends in one of two ways short of an answer. At its *floor*, where finer work could tell it nothing new, it ends as its decision does. At its *cap*, the one bound on its work, it refuses as a cap reached. Raising a cap can turn a refusal into an answer, and never one answer into another, so no result depends on a cap. A number that changes the answer is part of the construction, and is not a cap. Today each cap is a constant in its question's own unit, named on its design page, times one factor that the run states.

`[failure.taxonomy]`, a new row 6, so that existing row numbers keep their meaning:
> | 6 | Reachable by input, **undecided when the allowed work ran out** | typed error, standing `Refusal::Capped` |

`[tolerance.recourse]`, a new bullet:
> - *Raise the work limit*: where a cap was reached. It is offered with the question's own lever where there is one, and never with loosening the tolerance.

`[tolerance.measure]`: "The kernel's own questions each state a fixed constant" gains ", times the run's factor".

`crates/geom-core/README.md`, "Which ending a refusal offers": the same new row. `crates/geom-brep/README.md` C2: the *Not yet* goes when the image is fixed. The docs of `KERNEL_LIMIT_LAST_RESORT` drop "a quadrature budget spent".

**Provenance.** "Fixed constant for now because it's easy and we can change it later" is Ev's (PR 6102). The one-bound-per-question text was written by an agent, and Ev approved it with "sounds good!" (PR 9475). "Never a hang" is from an agent's editing pass, according to PR 9475's body. I found nothing that settles configurability against this.

## Sites that are not caps

- **Floors:** `CROSSING_HALVINGS`, `end_root::HALVINGS`, `SAMPLED_DEPTH`, `SSI_FLOOR`, `ruling::FLOOR`, and the `Resolution` and `RunFloor` arms.
- **Never reached, so no outcome:** `piece::HALVINGS` (1100), `stretch::MAX_DOUBLINGS` and `MAX_HALVINGS`. `Budget::implied_by_*` exists only so that another bound binds first.
- **Settings:** `polish::STEPS`, `CLOSED_FORM_SPANS`, `MAX_PIECE_ASKS` (a coarser schedule, not a refusal), the `*_INIT_PIECES`.
- **A method's reach:** `outward`'s `DOUBLINGS`. It looks at most one piece-width past an end. When it finds nothing the caller says `Tangency` ("a double root"), which is false and is a defect of its own.
- **Admission limits:** the parsers' `MAX_NESTING`, `mesh::MAX_COUNT`.
- **Stalls:** `descent::PATIENCE`, `STALL_CUTS`.
- **Not bounds at all:** `memo::CAPACITY`, the viewer's layout constants, predicate names that contain `DEPTH` or `CAP`.

**Caps:** `IMAGE_ROUNDS`, `IMAGE_KNOTS`, `PIECE_BUDGET`, `RUN_BUDGET`, `SSI_MAX_STEPS`, `SSI_MAX_CELLS`, `SAMPLED_BUDGET`, `WALK_BUDGET`, `ruling::BUDGET`, `EXIT_PIECES`, `PAIR_BOUNDARY_PIECES`, `KERNEL_QUESTION_WORK`, `INVERT_MAX_CELLS`, `FIT_REMOVAL_BUDGET`, `OFFSET_FIT_SAMPLE_CAP`, `MAX_CORRECTION_ROUNDS`, `MAX_LENS_ROUNDS`, the clearance pair budgets, the drive's leaves and depth, the member budget. I read about thirty sites closely; the census must apply the test to the rest.

**`Sym`'s freezing budgets** (`REDUCE_STEPS`, term and degree limits) are caps inside one reading: a freeze declines and the numeric channel is asked. They are told to nobody unless nothing answers. I did not check that a larger one never changes an answer (`unsure`).

## What Ev decides, and what already follows

**Already follows from PRs 8918, 9475 and 6102:** typed and never a panic; one consistent way; not "not yet"; one work bound per question, in its own unit, that its refusal reads; caps become configurable.

**For Ev:**
1. Is a cap only a bound that can cost an answer and never change one, with every number that does change an answer treated as part of the construction? (Recommend yes. The table, the floor rule and the image fix all follow.)
2. Is the setting one work factor for the run, rather than a setting per cap? (Recommend yes.)

**Not for Ev, log it:** the type names, the taxonomy row number and the ladder rank. On rank, I would put `Capped` ahead of `Limit`, because "there is no way through yet" is false while more work might answer. Since `Limit` already ranks ahead of an in-band margin, that puts `Capped` first overall. *Measurement that would decide it:* over the `topo` and `sweep` suites, count the ladders that keep both a capped rung and an in-band one, and read whether raising the cap answers them.

## Order, and defects to file

Order: the counter and token; the standing, with the row-2 unit; the factor; then the sites, splitting merged floors first. SSIEDGE's image unit can start with a typed arm of its own, as its row allows.

Not filed, since I work read-only:
- `carrier_image`: a floor reported as a cap, and a second build triggered by the first one's cap.
- `walk_loop`: a spent budget stands `Limit`.
- `RUN_BUDGET`: one event with two names.
- `composite/walk.rs::end_or_window`: a reach that found nothing is called a tangency.
- `FitError::BudgetExhausted`: its recourse names a constant that no caller can set.

Assumed: no one needs to tune a single cap today. Not checked: the mesh and STEP import refusal texts, and Python's view of these errors.
