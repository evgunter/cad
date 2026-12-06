source /home/user/probe5-scratch/env.sh
cd /home/user/cad/demos/tour
cargo nextest run --cargo-profile ci-tour --profile ci --no-run || exit 1
cargo nextest list --cargo-profile ci-tour --profile ci --message-format oneline | wc -l
cargo nextest list --cargo-profile ci-tour --profile ci --ignore-default-filter --message-format oneline | wc -l
M30_PROBE_DIR=/home/user/probe5-scratch/tour M30_IV=1 cargo nextest run --cargo-profile ci-tour --profile ci --test-threads 3 --no-fail-fast
echo EXIT $?
