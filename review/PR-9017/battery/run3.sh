#!/bin/bash
# run3.sh <stem> <eps> : bodies through the three trees -> <stem>.y <stem>.n <stem>.b
Y=/home/user/review-target/release/examples/zz_battery; N=/home/user/review-target-no/release/examples/zz_battery; B=/home/user/review-target-base/release/examples/zz_battery
CAD_TOLERANCE_EPS=$2 $Y < $1.bodies > $1.y 2>$1.y.err; CAD_TOLERANCE_EPS=$2 $N < $1.bodies > $1.n 2>$1.n.err; CAD_TOLERANCE_EPS=$2 $B < $1.bodies > $1.b 2>$1.b.err
