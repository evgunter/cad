# PR 9031 — delta read 4

Range `47975b89fd..d8d40f9a7d` (`39c7d605c9`, `d8d40f9a7d`), head
`d8d40f9a7d496ba891d6ed7f872fc376b6676944`, reviewed detached. One file,
`crates/geom-core/src/linalg/rigid_motion.rs`, +23 −24. PR thread: 0
comments, 0 review comments.

## Verdict: APPROVE

No MAJOR, no MINOR. Four NITs and a scope note.

## Scope note (sure)

The dispatch says `det_margin` is factored out in `39c7d605c9`. It is
not in this range: `git log -S'fn det_margin'` puts it in `47975b89fd`
(fix pass 4). I checked it anyway (claim 3). Fix pass 4 itself,
`164193d64e..47975b89fd`, has been in no delta handed to me; beyond
`det_margin`, `keeps_its_bits` and `kept_cross` as these two commits
touch them, I have not read it.

## Claims

**1 — stands, with N1.** Read: `exact_gram_within` (`:344`) lifts each
stored `f64` and the identity's 1 by `Interval::from_f64` (a point,
exact), forms the entry at `Interval`, and compares the enclosure's two
ends against `±KEPT_GRAM_DEFECT` (9·2⁻⁵³, representable; the comparisons
are exact). No `f64` product, sum or bound remains before the exact
read. Executed: over 400,000 constructed columns the enclosure held the
exact entry every time (checked by exact expansion against both ends).

**2 — stands.** Executed: 400,000 columns with one Gram entry driven to
±9u and scattered a few ulps either side, diagonal and off-diagonal,
axis frames and squared random frames; 56,795 landed within 4 ulps of
±9u and 231,519 straddled. `exact_gram_within` agreed with the row's
exact oracle and with a strictly exact comparison (the expansion less
±9u, read by sign) on every one. Entries placed exactly at 9u and 1, 2,
3 ulps either side, both signs: within at and below, not within above.
NaN, ±∞, 1e200 and `f64::MAX` in any slot: not within, no panic.
Subnormal and 1e-170 entries agree with the strict comparison. Two
wrong-side mutants of the `Interval` branch (a straddle read as past; a
straddle read as within) are each killed by
`the_keeps_interval_read_decides_as_the_exact_read` and by three or five
other rows.

**3 — stands.** Read: `det_margin` (`:689`) is the former seventh
tuple's arithmetic in the same order, and `charged_margins` maps the
other six as before. Executed: 300,000 matrices (unit scale and scaled
across twelve decades, jogged by 1e-15, 1e-3 and 1), `det_margin`'s
value and charge bit-identical to the `164193d64e` arithmetic at `f64`
and at `Interval`, and all seven `charged_margins` entries bit-identical
at `f64`.

**4 — stands.** At 8,000 draws
`a_stored_frame_measured_again_keeps_its_bits` is red with the keep
threshold lowered to 4u (a `gram_schmidt` frame moves a bit), with every
frame squared (`jogged 4.4u` moves a bit), and with the `Interval`
branch reading a straddle as past. It is green with the raw cross
restored at `gram_schmidt`, at the quarter turn, or at the squaring's
`v`, as its own doc says and as it was at 20,000: those are a few in ten
million, and the pinned row
`a_frame_whose_raw_cross_falls_past_the_keep_is_stored_within_it` reds
on each of the three. The cut loses no mutant I tried. Release time
locally 0.06 s; the hosted kernel job on `d8d40f9a7d` is green.

## Findings

**N1 — NIT, DEMONSTRATED, sure. The exact read rounds once, so an entry
a hair past 9u is kept.** The tail compares
`components().iter().sum::<f64>().abs()` with 9u. Columns
`[1, 2⁻¹¹⁰, 0]`, `[9u, 1, 0]`, `[0, 0, 1]` have the exact entry
9u + 2⁻¹¹⁰; the enclosure straddles, the expansion is
`[7.7e-34, 9.99e-16]`, its `f64` sum is 9u, and the function answers
within. The new doc sentence "the decision is the exact read's on every
input" is true; "every decision is from an enclosure or exact" holds
only up to that rounding (half an ulp of 9u, about 1e-31, with no bound
held for it). Predates this range; of no numerical consequence.

**N2 — NIT, BY-INSPECTION, likely.** The PR body's ruling section still
reads "Fix pass 4 puts a plain-`f64` filter in front of the exact read
(below)"; what is below now says the filter is replaced by the
`Interval` read. A reader of that section alone takes the filter as
current.

**N3 — NIT, BY-INSPECTION, sure.** The edited doc of
`the_keeps_interval_read_decides_as_the_exact_read` has an 88-column
line where the rest of the comment wraps at 76. The row asserts only
that some draws are kept and some are not; that both the deciding branch
and the straddling branch are reached is not asserted (it is so: the
enclosure is a few u wide against a 9u threshold, and both mutants
above are killed).

**N4 — NIT, BY-INSPECTION, unsure.** `keeps_its_bits` reads the
determinant's margin as `|value| ≤ charge` with no check that the charge
is finite, where `within_rounding` beside it has one. Its callers pass
columns already shown finite, so I see no input that reaches it; it is
fix pass 4's, not this range's.

## Hosted

Run 50538197319 on `d8d40f9a7d`: lint, kernel, app, corrupt input, mesh
meter, freecad green. The slow-set job read `in_progress` when I looked;
the body says it timed out in its build. I did not run the slow set
locally for this range; the one file it changes is covered by the
`geom-core` rows above.

## Style lane

Questions exercised: does the dispatch's premise match the tree (no:
scope note); does each doc sentence match the code under it (yes for the
rewritten function doc and the `from_f64` marker; N1 on "exact"); does a
fix mint a fresh instance of what it closes (no: the hand-written γ₃
bound is gone and nothing f64 replaces it); is each renamed thing
renamed everywhere (yes: no `plain_filter`, `keep_filter` or "plain
filter" left in the tree; N2 in the body); does each row say what it
asserts (N3).

## Executed and read

Executed, release, in `geom-core`: the probe beside this file
(`zz_d4_probe.rs.txt`, appended to `rigid_motion.rs` and removed); nine
planted mutants against the `mint_rows` and `construction_mint_rows`
rows (three raw crosses, keep at 4u and 6u, always square, exact Gram
off, two `Interval`-branch sides). Read: the two commits' diff, the
function and its callers at head, the PR body, the check runs.
