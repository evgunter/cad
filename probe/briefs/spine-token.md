# The unit: a fillet's spine token is the only holder of the spine it was decided for

You are probe 5, now the IMPLEMENTER of
`work/boxfinish/a-fillets-spine-token-is-matched-by-value-equality-which-the-symbolic-scalar-answers-false.md`
(P1, letter M; review tier single FULL on Fable 5.2: a certificate
token's identity is a claim every reader trusts). Read the row: it is
your M30 section 6 as a specification, and it names what has to be
found before a line is written.

Binding, by path: `docs/prompts/implementer-discipline.md` (read it in
full again: you were a probe), `CLAUDE.md`. Foreground rule, both
halves: never arm waiters or background chains for your own builds or
tests, and launch any job that would outlive a 600 s foreground call
`setsid`-detached to a log, record its PID and poll it in the
foreground; never end a turn with a job running. Your own
`CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`. No
Co-Authored-By trailer, no model names anywhere. Branch
`boxfinish/spine-token` from `origin/main` (not from your probe
branch: the probe's instrument does not ship); push as you go; PR
against `main` when it builds.

## PLAN FIRST, and wait for my answer

Before any non-test edit, send me a note of at most forty lines:

1. **Where the two values come from.** At `Sym`, one node less itself
   is exactly zero, so `a − b` reading `±3.55e-15` means the record's
   spine and the token's spine are different nodes. Name both
   derivations (the record's: `ArmRecord`, `blend/arms.rs`; the
   token's: `SpineRegular::decided`, through `Size::new`), and say
   whether they are two computations of one number or one computation
   that a door between them re-enters as another node.
2. **Every reader and maker of the token**: who mints it, who presents
   it, who matches it (`certifies`, `same_number`), and for each match
   what breaks without it (what bad state would a token presented for
   another spine reach?). `same_number`'s other callers too.
3. **The final states you see**, each as code after the work is done
   (`docs/prompts/designer.md` §4's questions are the right ones): at
   least the one in which nothing is matched because the token is the
   only holder of the spine and tube it was decided for (the band's
   surface is made FROM the token), and whatever else you find. For
   each: what it makes unrepresentable, what it leaves to a run-time
   check, and one sentence per scalar the signature admits (`f64`,
   `Interval`, `Sym<Interval>`, a dual) for what the token claims
   there.
4. **The class**: the same shape at the fillet's and chamfer's other
   tokens and at any other `same_value`-then-difference match in
   `geom`, `geom-brep`, `sweep` (the hit list goes in the PR body
   later; give me its size and its worst member now). The neighbour
   row is `work/inlane/held-value-equalities-decided-on-the-value-channel.md`.
5. Whether `Real::same_value` answering false at `Sym` is right as it
   stands for its other callers, in one paragraph: do not change it in
   this unit without my answer.

If two final states are both defensible and differ in what the token
MEANS, say so plainly: that is a design question and I take it to the
designers; do not pick.

## What done looks like (the row)

Every fillet that builds at `f64` and plain `Interval` builds at
`Sym<Interval>` at the nominal: M30's 18 `editor-core` builds and the
tour's 33 (teapot, gallery), re-counted with your instrument on the
head; a token cannot be presented for a spine it was not decided for;
a refusal at this mint is logged, never silent.

## Rows the unit owes

- A fillet whose spine radius has rounding width builds at
  `Sym<Interval>` at the nominal and over a box of real width on its
  radius; red on main.
- "A token for another spine" does not compile, or is refused and
  logged at every scalar (say which, and the mutant).
- The standing of the three scalars at this node agrees on the ten
  files you traced.

## Report

After the plan and my answer: ONE report when the PR is open and its
checks have run (head sha, the hit list, rows and mutants, pins that
moved with old and new, what ran and what did not, rows filed). First
line of each message: your estimate of the time left.
