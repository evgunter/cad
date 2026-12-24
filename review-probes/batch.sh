S=/tmp/claude-0/s/796588781816/scratchpad; cd $S; export POSES=2
./runm.sh z1 150 countersink cone-tip teardrop goblet apple1 lentil spin-biconvex p-apple p-lemon p-ogive counterbore oring bead nozzle pulley needle rivet drilled apple-thin apple-cone apple-cored apple-half
export POSES=1
./runm.sh z2 120 vase capsule bullet egg hollow-dome bicone football dimple p-cone p-coneneedle p-coneflat p-ball p-dome p-drum p-ring plate bar chamfer step slot rib hole groove rev-chamfer rev-bore rev-tip rev-ring ball bowed-side hollowed-side sliver-lens half-lens tiny-cube jog wedge wedge-notch kink cone-flat cone-needle horn tan-arc stadium scaled-cube scaled-rod scaled-cone cone-biconvex sph-biconvex sph-plano spin-plano ogive barrel waist p-lemon
./runm.sh z3 420 "crossbore0.1:z=0.02" "crossbore0.4:z=0.02" "crossbore0.8:z=0.02" "crossbore0.4:z=1" "crossbore0.4:z=0.005" crossflat apple-wide disc
echo ALLDONE
