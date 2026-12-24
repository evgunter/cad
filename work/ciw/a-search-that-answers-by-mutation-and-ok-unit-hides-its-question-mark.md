---
id: a-search-that-answers-by-mutation-and-ok-unit-hides-its-question-mark
kind: issue
title: The two escalation gates miss a search that returns Ok(()), a call rustfmt wraps, and an arm that returns on a refusal
status: open
opened: 2026-11-12
priority: P3
cost: M
---


Found by the full review of GAUGE's PR 6832 (2026-11-12).

## What

`scripts/gates/escalation-question-marks.sh` counts a band-reading `?`
inside a loop only where the outermost loop has an early answering
exit. It reads a `return` of `Ok(())` as no answer (the header near
line 28, and the awk near line 128). A search that answers by mutating
its input and then returning `Ok(())` therefore has its `?` go
uncounted, though it is a first-refusal search like any other.

Witness: `insert::choose_starts` (`crates/topo/src/boolean/insert.rs`,
added by PR 6832). Its loop over the choices of a shared vertex's
starts swaps each choice in, reads `blocked(..)?`, and returns `Ok(())`
on the first clear one. That `?` is the right shape: the choices are
read in order of preference, so an earlier choice the band cannot read
is a premise of the later ones. PR 6832 records that in
the callee register's comment (the register is gone; the sites carry
`// question-mark:` markers). The gate itself
does not count the line.

The blind spot is the gate's, not this site's. Other searches of the
same shape are invisible to it.

## Owed

Read a `return Ok(())` that follows a write to a binding the loop
mutated, or to a `&mut` parameter, as an answering exit. Register the
sites that turns up, `choose_starts` among them.

Moved from GUARD to CIW on 2026-11-20, by `git mv`, when GUARD merged into CIW: GUARD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CIW carries.

## Merged from `a-gates-line-shaped-matcher-loses-a-site-rustfmt-wraps` (2026-12-24)

The same gate counts a `?` on a call that reads `band` where both stand on
one line. When rustfmt breaks the call, `band,` and `)?;` part and the site
leaves the count. If the site carried a marker, the gate then calls it
stale and asks for it to be removed, with the `?` still there; a new site
written so is never seen. Met at `crates/topo/src/pcurves/site.rs`
(`site_rows`, PR 7180) and `crates/topo/src/boolean/factored_crossing.rs`.

**Owed:** read a call as one statement, joining its lines up to the `?`,
for the `decide*(…)?` rule and the rungs as well. Plant a `band` argument
and a `)?` on different lines.

## Merged from `escalation-discards-misses-an-arm-that-returns` (2026-12-24)

`scripts/gates/escalation-discards.sh` counts an `Err(_)` arm on one line
whose body is `continue`, `break`, `{}` or `()`. It does not see, and its
header does not all name:

- an arm that returns, `Err(_) => return Ok(false)` (met in
  `crates/sweep/src/skin.rs`, PR 6949);
- a closure that discards its argument, `.map_err(|_| …)`;
- an `Err(_)` inside a tuple pattern, `(Err(_), Some(refusal)) => …`, or
  after an `Ok` arm whose body is a value.

**Owed:** widen the pattern to these, or name each under "WHAT IT CANNOT
SEE" with why; then sweep, and mark each site found.

- 2026-12-24 (tracker clean-up): cost E to M for the three together.
