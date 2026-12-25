# Never merge: plates with star-shaped holes, split over a box

The draws behind the 2026-12-24 entry of
`work/attempts/a-ray-asks-the-gap-of-an-edge-its-start-or-its-span-then-drops.md`.
Seeds 1 to 4, 400 each. eps 1e-9, `Sym<Interval>`, 4096 terms, degree 128,
`SymRules::shipped`, `SymRetry::kept_atom`.

- `src/bin/rings.rs`: the generator as it ran. `cargo run --bin rings -- <seed> 400 box`.
- `src/bin/rings_one.rs`: one draw, with what it leaves open. `cargo run --bin rings_one -- 1 43 box`.
  `SHRINK=0.0625` narrows the box.
- `src/bin/pose.rs`: one draw's pose, every place. `rustc -O src/bin/pose.rs && ./pose 1 43`.

**The traced draw is seed 1, index 43.** Loop 2's vertex 10 slides along x by
+-1.9942343834296958e-5. On main 32621a4ac it leaves two
`SolidPointRead::Edge` open.

**It may not be open on a newer tree.** A build of
`boxfinish/a-second-cuts-ties-are-ties` of 2026-12-24 17:00Z, since merged as
PR 10682, certifies it. It was not run on today's main.

Draws open at `SolidPointRead::Edge`, as seed:index.

- main 32621a4ac: 1:43 1:101 1:158 1:253 1:267 1:280 1:303 1:308 1:335 1:361 2:14 2:42 2:44 2:75 2:160 2:177 2:204 2:291 2:297 2:303 2:305 2:340 2:372 2:382 3:76 3:110 3:111 3:133 3:237 3:278 3:373 3:374 4:25 4:29 4:42 4:60 4:108 4:114 4:128 4:178 4:233 4:251 4:264 4:299 
- the branch at the time (another face order, the same bodies): 1:82 1:101 1:158 1:253 1:267 1:280 1:308 1:335 1:361 1:379 2:14 2:42 2:44 2:75 2:87 2:160 2:177 2:204 2:286 2:291 2:297 2:303 2:305 2:340 2:343 2:372 2:382 3:13 3:76 3:110 3:111 3:133 3:237 3:278 3:374 4:25 4:29 4:42 4:108 4:114 4:128 4:168 4:178 4:233 4:251 4:264 4:299 4:321 4:387 
