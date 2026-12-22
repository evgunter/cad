---
id: main-red-prose-census-cannot-decide-certify-errors-check
kind: issue
title: main red: the prose census cannot decide CertifyError's two check reads in geom-brep certify.rs (pncad-py prose_census, every ε)
status: closed
opened: 2026-10-30
priority: P3
cost: E
closed: 2026-12-17
---


**What fails.** `pncad-py` `prose_census::tests::every_site_this_census_cannot_decide_is_named_with_its_reason` (`crates/pncad-py/src/prose_census.rs`, the `UNDECIDED` assertion, `:2291`) is red at every ε in nightly [41008276467](https://github.com/evgunter/cad/actions/runs/41008276467) (main `39bbdfc777`), and was green on 2026-10-29 (run 40823227622, `5648e577eb`). The census finds a site it cannot decide that `UNDECIDED` does not name: `("crates/geom-brep/src/certify.rs", "CertifyError", "check"): 2`. These are the two `check` reads in `CertifyError`'s refused-arm mapping, `Self::Image(check)` and `Self::ImageEscalated { check, cause }` (`crates/geom-brep/src/certify.rs:747` and `:751`), which read `check` through `arc_rim_check` and `map_or`.

The same row is also red on two `SelectionRefusal` sites in editor-core, filed on CLEAR as `work/clear/main-red-prose-census-cannot-decide-the-selection-refusal-face-arm.md`. The test goes green when both rows close.

**Attribution (read, not bisected).** PR 5959 (`splice/structural-rim`, merge `dd2a8b45`) is the only merge in the window that touches `certify.rs`, and it adds these arms.

**Reproduce.** `cargo nextest run -p pncad-py -E 'test(=prose_census::tests::every_site_this_census_cannot_decide_is_named_with_its_reason)'`

**What closing it takes.** Rewrite the two reads so the census can decide them, or give the site its `UNDECIDED` line with the reason.

## 2026-10-30 (GREEN, lane `green/nightly-77-pins`)

Pinned: `("crates/geom-brep/src/certify.rs", "CertifyError", "check"): 2` is named in `prose_census.rs`'s `UNDECIDED`, under a comment citing this row. The two sites are not the `RowRefusal::decision` arms the body cites (`Self::Image(check)`, `Self::ImageEscalated { check, cause }`); those are not in a `Display` impl. They are `CertifyError`'s `Display` arms for `Row`, which render `{check:?}` with `check` bound inside the field pattern, `refusal: RowRefusal::Image(Some(check))` and `refusal: RowRefusal::ImageEscalated { check, cause }`. The census reads no type through a nested pattern, the same reason `ReplayError`'s `verb` carries, and that is the reason on the line. Closing strikes the line. The census reads source and stops on nothing, so un-pinning owes no re-measure.

## Closed

2026-12-17. `crates/pncad-py/src/prose_census.rs` is deleted (PR 9505 point 2, Ev approved): its type resolver, its `UNDECIDED`, `KNOWN_BRACED` and `KNOWN_DEBUG_RAISES` rosters and its four slow-set rows. The rule it approximated is now held whole by `scripts/gates/prose-no-debug.sh`: no renderer formats with `Debug`, so no type has to be resolved and nothing is undecided.
