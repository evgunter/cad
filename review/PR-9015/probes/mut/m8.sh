#!/bin/bash
cd /home/user/headclean && git status --porcelain | grep -q . && { echo dirty; exit 1; }
MUT_ROOT=/home/user/headclean python3 /home/user/rv/mut/apply.py M8
cd /home/user/rv/bat-hc && CARGO_TARGET_DIR=/home/user/review-target-hc cargo test --release --test wedge --test cone --no-run > /home/user/rv/mut/M8.build.log 2>&1
W=$(grep -o '/home/user/review-target-hc/release/deps/wedge-[0-9a-f]*' /home/user/rv/mut/M8.build.log | tail -1)
C=$(grep -o '/home/user/review-target-hc/release/deps/cone-[0-9a-f]*' /home/user/rv/mut/M8.build.log | tail -1)
cp $W /home/user/rv/mut/wedge-M8; cp $C /home/user/rv/mut/cone-M8
cd /home/user/headclean && git checkout -- crates && git status --porcelain | head -2
# rebuild the unmutated wedge for the head reference
cd /home/user/rv/bat-hc && CARGO_TARGET_DIR=/home/user/review-target-hc cargo test --release --test wedge --test cone --test pair --test direct --test contain --no-run > /home/user/rv/mut/M8.rebuild.log 2>&1
W=$(grep -o '/home/user/review-target-hc/release/deps/wedge-[0-9a-f]*' /home/user/rv/mut/M8.rebuild.log | tail -1); cp $W /home/user/rv/mut/wedge-head
echo done-m8 > /home/user/rv/mut/m8.done
