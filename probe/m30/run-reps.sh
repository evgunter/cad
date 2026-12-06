source /home/user/probe5-scratch/env.sh
cd /home/user/cad
mkdir -p /home/user/probe5-scratch/reps
while read pred test; do
  M30_PROBE_DIR=/home/user/probe5-scratch/reps/$pred M30_IV=1 M30_SHAPE=1 M30_SHAPE_PRED=$pred M30_TRACE=1 \
    timeout 600 cargo nextest run -p editor-core --profile ci --no-capture -E "test(=$test)" > /home/user/probe5-scratch/reps/$pred.log 2>&1
  echo "$pred $?"
done < /home/user/probe5-scratch/reps.txt
echo EXIT
