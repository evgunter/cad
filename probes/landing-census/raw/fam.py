# fam.py: one no-verdict test of each kind and the five new refusals, under the ask and pair loggers; 40 CPU min each, 3 at a time
import sys,os,subprocess,resource,json
from concurrent.futures import ThreadPoolExecutor
S='/tmp/claude-0/s/804891962778/scratchpad/'; src=open(S+'rerun.py').read().split("out=S+sys.argv[2]")[0]; exec(src)
T=['a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order','a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order','a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_a_cones_side_builds_in_every_order','a_rod_crossing_a_cones_side_at_a_tangency::a_narrow_cone_crossing_the_cones_side_builds_with_k_first',
'a_finished_revolved_body_moved_rigidly_stays_finished::a_finished_revolved_body_moved_rigidly_stays_finished_with_its_home_volume','operand_gate_support_plates::plates_at_the_exact_support_of_a_frustum_and_a_torus_are_right_at_every_op','a_plane_moved_to_a_cone_apex::a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op','a_plane_moved_to_a_cone_apex::a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op','a_rod_down_the_donuts_tube_answers_its_chord_integral::a_rod_down_the_tubes_inner_side_answers_each_volume_its_chord_integral_does']
def cap(): resource.setrlimit(resource.RLIMIT_CPU,(2400,2405))
def go(t):
    r=subprocess.run([B['sweep::all'][0],'--exact',t],cwd=W+'sweep',env=dict(os.environ,NEXTEST_TEST_NAME=t,NEXTEST_BINARY_ID='sweep::all',RUST_MIN_STACK='8388608',CAD_COUNT_LOG=S+'fam-asks.tsv',CAD_PAIR_LOG=S+'fam-pairs.tsv'),capture_output=True,text=True,preexec_fn=cap)
    i=r.stdout.find('panicked'); j=r.stderr.find('panicked'); open(S+'fam.jsonl','a').write(json.dumps([t,r.returncode,(r.stdout[i:] if i>=0 else r.stderr[j:] if j>=0 else '')[:6000]])+'\n')
T=[t for t in T[4:]+T[:4] if t not in {json.loads(l)[0] for l in open(S+'fam.jsonl')}]
with ThreadPoolExecutor(int(sys.argv[1]) if len(sys.argv)>1 else 3) as x: list(x.map(go,T))
