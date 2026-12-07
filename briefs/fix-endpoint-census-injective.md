# Fix: main red — certified_endpoint_census reads injective.rs at (335, 109), the roster pins (317, 99)

Row: `work/embedchart/main-red-the-endpoint-census-reads-injective-at-331-and-105-since-square-run-poses.md`. It is unbanded; set it to P0 / M on your branch.
Discipline: `briefs/trace-then-fix-common.md` here, and the census file's own docs.

## The finding (measured on main at 12:55Z 2026-12-07)

`cargo nextest run -p geom-core --test all -E 'test(every_production_endpoint_read_is_counted_and_dispositioned)' --run-ignored all` fails with exactly one differing entry:

```
tree   ("crates/topo/src/injective.rs", 335, 109)
roster ("crates/topo/src/injective.rs", 317, 99)
```

So there are 18 new endpoint reads. 10 ask `is_certified()` and 8 do not. They arrived with EMBEDCHART's merges since the roster's last re-pin (27f19ecf475): PR 8575 (square-run-poses), 8636 (plane-torus graphs), 8667 (reflex unshared clip) and 8681 (sharp notch). The census is in the slow set, so per-PR CI did not run it.

## Ask

1. **Find the 18.** Diff the census's per-site output, or read its sweep, between 27f19ecf475's injective.rs and main's.
2. **The 8 that do not ask.** For each one:
   - make it ask `is_certified()` by name; or
   - argue it safe at the site (a selection a strict site later decides, a refusal payload, a bound that only widens), and extend the roster's remainder note for injective.rs to name it, in the file's existing style.
   - Prefer making it ask where that costs nothing.
   - Where a read is genuinely unsafe (a one-sided read of a bracket that may not certify, taking the certifying branch), that is a soundness defect. Fix it, and add a row that goes red without the fix.
3. **The 10 that ask.** Check that each really asks on the read itself, not on a neighbour.
4. **Re-pin** the roster to the new counts. Re-run the census test green. Run `topo`'s injective unit rows, and the fat-bar census door if any change touched a certification path.
5. **Prevent the recurrence.** Find out why a PR that adds endpoint reads to injective.rs does not run this census. Is it the slow set's path filter? Report that, and fix it if the fix is small and in CI config. Otherwise file a row.

Open a PR titled `embedchart/endpoint-census-injective: ...`, with the row set to `review`. Do not merge. Report via send_message to "@parent" with the PR number, the head, `gate ok`, and the per-read table: site, asks or argued, and the argument.
