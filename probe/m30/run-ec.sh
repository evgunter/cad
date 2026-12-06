source /home/user/probe5-scratch/env.sh
cd /home/user/cad
cargo nextest run -p editor-core --profile ci --no-run || exit 1
date +%s > /home/user/probe5-scratch/ec.start
M30_PROBE_DIR=/home/user/probe5-scratch/ec M30_IV=1 cargo nextest run -p editor-core --profile ci --test-threads 3 --no-fail-fast
echo EXIT $?
date +%s
