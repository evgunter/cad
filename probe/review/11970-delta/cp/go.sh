cd /home/user/rv-11970-scratch/cp; R="rustc +1.97.1 --edition 2024"
[ -f libgeom_core.rlib ] || { $R --crate-type rlib geom_core.rs; $R --crate-type rlib geom_brep.rs; }
$R --test lib.rs --extern geom_core=libgeom_core.rlib --extern geom_brep=libgeom_brep.rlib -o t 2>&1 | grep -E "^error" -A6; ./t 2>&1 | grep -E "^test |result"
