---
id: a-placement-trial-re-assembles-the-product-on-the-window-thread
kind: issue
title: The one-mate offer, and every placement press, re-assemble the whole product on the window's thread: 0.24 s beside the die
status: open
opened: 2026-12-28
priority: P1
cost: M
design: true
refs: [an-offer-of-one-mate-solves-the-document-on-the-ui-thread]
---


## Finding

Found by the investigation of
`an-offer-of-one-mate-solves-the-document-on-the-ui-thread` (its section
"2026-12-26: P1, to investigate and not yet to fix"), which closes on this
row.

**The whole trial that judges a placement's bundle spends almost all of its
time making the product again.** `DocSession::stood`
(`crates/viewer/src/session.rs`) runs the scratch document whole over the kept
results (`try_out`) where the landed run is whole. Beside the tour's composed
die, with two tubes placed in the world, that run recomputes two nodes of 38:
the edited copy, and the world's `Assemble`, which takes 223 of its 227 ms
(traced node by node). The offer (`DocSession::way_out`) reads only the
copy's own pose off that run (`OneMate::find`). Run by the copy's reads alone
(`DocSession::read_run`), the same pose comes out bit for bit in 2.3 ms.

The same whole trial is the door of **every** placement press
(`DocSession::judged_bundle` through `DocSession::bundle_judgement`), and the
press is judged on the window's thread. So the offer's cost is not the
offer's alone: any draft pressed beside the die waits about as long.

What the trial buys is the landing run's: the press takes what the trial made
(`Stood`'s hold on the kept results), so the run after the press re-assembles
nothing. In the app that run is on the evaluation worker.

### Figures

Release build, `crates/viewer/src/session/lag.rs` at commit 929c9fa0bc87 (the
command is at its top; taken out in the next commit). Eight sessions, two per
run, four runs, on a 4-core box shared with another lane's build (load average
1.4 to 1.8). The spread is the range of the four runs; one run read 0.40 s for
the offer and one 0.75 s from nothing, beside a tight rest.

| | 2026-12-23 (PR 9796's box) | now | the range |
|---|---|---|---|
| the refusal alone | 3 ms | 10 ms | 9.8–10.8 |
| the offer, as it is (whole trial, kept) | 0.9 s | 0.28 s | 0.27–0.40 |
| the offer, the copy's reads alone | | 54 ms | 54.0–55.4 |
| the press after the offer (door, memo kept) + the commit | | 5 + 11 ms | |
| a pair that lands, from nothing (no kept results) | 1.98 s | 0.57 s | 0.57–0.75 |
| a pair that lands, from the landed run (the press's door, cold) | 0.88 s | 0.24 s | 0.24–0.25 |
| the scratch document, the copy's reads | | 2.3 ms | 2.1–2.8 |
| the scratch document, every copy's reads | | 3.2 ms | 3.1–3.8 |
| `savable` / one proposal | | 8 / 9 ms | |
| the landing run after a trial (offer or cold door) | | 0.31 s | 0.30–0.32 |
| the landing run after a press that no trial preceded | | 0.53 s | 0.53–0.60 |

Of the narrow offer's 54 ms, the run is 2.3 ms; the rest is what the offer as
it is pays too: the proposals that `WayOut::find` and `OneMate::find` derive
(9 ms each) and `savable` (8 ms). How many proposals that is was not
counted.

## The options

The cost is the product's assembly, 0.22 s, and every option chooses where it
is paid. That is a choice of behaviour, so none is built here.

- **A. The offer judged by the copy's reads alone, outside the memo.** About
  20 lines in `way_out`: the bundle staged, `savable`, `read_run` of the copy
  over the landed run, `standing_at`. The refusal's frame goes from 0.28 s to
  54 ms. The offer then shares no judgement with the door and the press, so
  the press of the offer judges whole: 0.24 s at the press, as every other
  placement press pays today. The cost moves to the press, and is saved only
  where the offer is not taken.
- **B. Every placement judgement reads every copy, and not the product.**
  About ten lines in `stood`: `read_run` over `doc.placements()` in place of
  `try_out`, for the door, the picture and the press alike, which keeps the
  memo shared and `Stood` answering every copy's pose. The offer would take
  about 55 ms, and the door of every placement press about 15 ms (estimated
  from its parts: `savable` 8, every copy 3.2, `standing_at` and the staging;
  not run end to end). The press still lands with what its trial kept, but
  that no longer holds the product, so the landing run re-assembles it on the
  worker (0.31 s to 0.53 s there), and the product's faults arrive with it.
  - It changes what `crates/viewer/README.md` ("A button that answers a fault
    clears it") says the press takes of a placement draft's trial, and
    `review_11044::drafts_judged_meanwhile_leave_the_offered_acts_tried`
    takes "a draft works out the cut" as its premise, which B makes false.
  - A trial that stops: the whole run hands back every copy that settled
    (`run.reads_settled()`); to keep that, `read_run` hands back the
    `Underway` that `editor_core::eval::evaluate_reads` stopped with, and
    `stood` keeps its three arms.
- **C. The trial off the window's thread**, the button drawn when it answers
  (the service PR 9783 brought for acts tried). The press stays free; the
  refusal draws without its button until then. The largest.
- **D. An `Assemble` that makes again only what moved**
  (`work/perf/an-assemble-with-one-member-moved-is-made-again-whole.md`).
  Cures the offer, every placement press and the landing run together, in the
  kernel, at the cost of an `Assemble` that is incremental in its members.

This sitting's read is B, since it takes the assembly off the window's thread
for every placement press and not only for the offer, but it changes what a
placement press is pressed for (nothing, today), and the README rule above
says so.
