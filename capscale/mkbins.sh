. $S/env.sh; cd /home/user/cad-switch
cargo nextest list --profile ci --list-type binaries-only --message-format json -p geom-core -p geom -p geom-brep -p topo -p profile -p mesh -p sweep -p editor-core 2>/dev/null > $S/bl.json
python3 -c "
import json;d=json.load(open('$S/bl.json'));json.dump({k:(v['binary-path'],v['cwd'] if 'cwd' in v else '/home/user/cad-switch/crates/'+k.split('::')[0]) for k,v in d['rust-binaries'].items()},open('$S/bins.json','w'))"
