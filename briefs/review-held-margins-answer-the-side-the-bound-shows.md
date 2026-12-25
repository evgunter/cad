# Review: a margin made from held bounds answers the side that the bound shows (2 of 2)

Common brief: `briefs/reviewer-common.md`. Row: `work/scalar/a-margin-less-a-bound-answers-the-side-the-bound-does-not-show.md`, the section "A margin made from `Held` numbers", whose table lists seven sites; the head has an eighth, in `link::metric::settle_held`. Implementer brief: `briefs/held-is-arithmetic-over-a-bound.md` for how `Held` came about. The first half was PR 11066 (`briefs/reports/review-pr-11066.md`), on main. Size M, a single full review, mostly by reading.

What is ratified about it: DESIGN `[tolerance.uncertainty]` and `[failure]` ("A cap decides whether there is an answer, never which"); `crates/geom-core/README.md` DL5.2.

The PR gives `Margin::held(..)` and `held_levered(..)`, with `hull_bound()` too, a `lower_bound()`: past the band it answers `Positive`, and anything else is undecided and never final. Where no bound went into the number, it keeps every answer. Eight sites use it.

## Claims to falsify

1. **Each of the numbers is a bound from below, in every factor.** Write the number out at each site: which factor is read, which is a bound, from which side, and what sign the read factor can have. A product of a *negative* reading and an arm bounded from below is a bound from **above**, so `lower_bound` is then the wrong name, though undecided is still safe. Two texts give a reason that covers a zero and not a negative: `factor_crosses` ("never decided against, since the factor's own arm may be longer") and the row's table ("either sign past the band"). My reading is that a crossing's `x` is an end of a hull, so a negative one shows nothing by itself. Is it so at every caller, a hull of one coefficient included?
2. **No answer that was shown is lost.** For each site: is there a body, or a unit input, where the old definite answer was *right* and now is open? Follow the new escalation to its last reader. `classify`, `end_read_factor` and `record` in `contact.rs` swallow one; `carry`'s ladder takes one as "cut finer"; what do `classify_seam`'s and `held_reads`' callers do?
3. **`sectors::cut_ray` is the only site that went on with a side not shown.** It named a ray by it. The head turns the margin round (`sine - charge` and not `charge - sine`), so that at a lever that is a bound it shows a bound *off* the line and never one along it. Check: at a read lever the answers are the base's, the zero included; the refusal's stated passing set (`SizedPass::Zero`, where the base said `NonNegative`) is true of what passes; and `off.sign == Zero` at a bound cannot come out. Then look for a body that reached it on the base: a curved sector whose lever is a bound, a ray nearly along the line. The row `a_bound_within_a_spline_faces_charge_names_no_ray` is made by hand.
4. **`bound_side::read` and its eighth site refuse the same bodies as before, for another reason.** The mark comes in at one line in `link::metric::settle_held`, which every distance goes through as well as every charge. Claims: a distance never has a bound in it; a charge with one is always from below, whatever the sign of what it is taken from; the slack's own arms (`moved`, `away`, and the `unreachable!` under them) still hold where the first reading may now be open. A tie at a bound was a refusal on every path, by the implementer's reading: look at each arm of the descent, `sectors::charged_side` and `given_side_read` too. The message changes from "too close to tangent" to "make the edge leave the face more steeply": is that true and does it help where the lever is a spline's certified arm?
5. **The envelope terms** (`add_bound`, in `pcurve_cache.rs`, `closed_bound.rs`, `projected.rs`) are bounds now where they were entered as read. A refusal that was final is no longer. Who reads "final": a retry, a finer cover, a message that offers a tolerance? DESIGN `[tolerance.recourse]`: does any refusal now offer a tighter ε that cannot help, or stop offering one that would?
6. **`HeldLowerBound<A>`** is two `Sealed` impls over one helper. Does a mark survive every route: `hull_bound().lower_bound()`, and `lower_bound()` on terms where the bound sits in the lever alone? The unit row covers one route.
7. **The k-stats record** is the same where nothing is a bound. `one_sample` nests one reading in another: does either sample get lost or counted twice?
8. **The implementer's table** of what the fast sets show, old doors against new, is reported and not repeated by you. Say what it cannot show.

## Style lane

As the common brief. Look especially at Q1 (`held_levered`, `hull_bound`, `lower_bound`, `upper_bound`, `less`, `less_between`, `metered_bound`: is there one way too many to say "this shows one side"?) and at Q4 (a sentence at one of the sites that still tells of two sides).

## Running things

This review runs inside another session, on its machine: **other agents share the machine.** Work in a git worktree of your own at `~/.local/share/cad-work/scalar-rv-held` (`git worktree add --detach`), with `CARGO_TARGET_DIR=~/.local/share/cad-work/scalar-rv-held-target`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `RUST_MIN_STACK=8388608`, one build at a time, and `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds. Do not use `git stash`. Remove the worktree and the target directory when you are done. Take your own files out of the way first: rows worth keeping go in the report as a patch.

The PR's own suites run in the lane, so do not repeat them. Mutants (each of the eight back to its old door) and probes on the claims are what is wanted, through nextest, since a test binary run directly takes an ε that is not admitted as the default. The least admitted ε is 1.37e-12.

The report is your final message, at most 200 lines.
