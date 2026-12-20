# SPARE plan

No slate of its own. Each sitting:

1. Pick a dispatchable row (P0 or P1 first) from another program that
   needs no designer and no dual review; recheck its premise against
   main, and on an older or lower-band row also check that nothing
   design-relevant has moved since it was filed. A row whose wanted-ness
   is unclear gets a note in its own body and is left where it is.
2. Claim it by `git mv` into `work/spare/` on its unit branch
   (`spare/<unit>`), noting the claim on the source program's log when
   an orchestrator holds that program.
3. Implement, review (single tier, Opus while Fable is exhausted; the
   tier line names why), merge.
4. Only then take the next.

When the sitting ends, a row still in flight here is handed back to the
program it came from by `git mv`, and this program closes once it holds
no live row.
