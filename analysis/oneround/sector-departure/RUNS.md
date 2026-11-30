# The departure unit's measurement: how it was run

## measure.sh

```bash
#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
variant() {
  local dir=$1 label=$2 probe=$3
  cd "$dir"
  for eps in 1e-9 1e-12; do
    if [ -n "$probe" ]; then export SD_PROBE=/home/user/sd-logs/m/probe-$eps.tsv; rm -f "$SD_PROBE"; else unset SD_PROBE; fi
    CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/$label-$eps.log 2>&1
    echo "done $label $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
  done
}
variant /home/user/sd-base base ""
variant /home/user/sd-head head ""
variant /home/user/sd-probe probe 1
echo ALLDONE >> /home/user/sd-logs/m/progress
```

## probe.sh

```bash
#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
cd /home/user/sd-probe
cargo nextest run $PKGS --profile ci --no-run > /home/user/sd-logs/m/build-probe.log 2>&1
echo "built probe $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
for eps in 1e-9 1e-12; do
  export SD_PROBE=/home/user/sd-logs/m/probe-$eps.tsv; rm -f "$SD_PROBE"
  CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/probe-$eps.log 2>&1
  echo "done probe $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
done
echo ALLDONE >> /home/user/sd-logs/m/progress
```

## head.sh

```bash
#!/bin/bash
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/user/sd-target
PKGS="-p topo -p geom-brep -p sweep -p editor-core -p step-import"
cd /home/user/cad
cargo nextest run $PKGS --profile ci --no-run > /home/user/sd-logs/m/build-head2.log 2>&1
echo "built head2 $(date -u +%H:%M) $(git rev-parse --short HEAD) dirty=$(git status --short crates | wc -l)" >> /home/user/sd-logs/m/progress
for eps in 1e-9 1e-12; do
  unset SD_PROBE
  CAD_TOLERANCE_EPS=$eps cargo nextest run $PKGS --profile ci --no-fail-fast --test-threads 3 --status-level all --final-status-level none > /home/user/sd-logs/m/head-$eps.log 2>&1
  echo "done head2 $eps $(date -u +%H:%M)" >> /home/user/sd-logs/m/progress
done
echo HEADDONE >> /home/user/sd-logs/m/progress
```

