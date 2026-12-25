Throwaway. Times one loft and what is done with it. Removed by the next commit.

    cd loft-bench-scratch && cargo build --release
    loft-bench <body> 0 <steps>      CPU ms a step; steps run in a fixed order and need `finish`
    loft-bench full 0 finish,notch   the full circle and its rim cut, with the masses
    probe 2.0,1.0                    one `loft_body` at Sym<f64>, the lower bulge a parameter

Bodies: circ2, full, row (60/170/110), same30, arc200, lily. Steps: finish, mass, mesh,
step, embed, pocket, notch, stem, shell, fillet. `samples/`: frames of `probe 2.0,1.0`,
innermost first, 9 s apart, taken before main's PRs 10431, 10836, 10837 and 10717.
For main's side, copy this directory into a checkout of main.
