import subprocess,re,os
N='/tmp/claude-0/s/931986972901/scratchpad/n4/'; W='/root/.local/share/cad-work/ovoid/rev-n4/crates/geom-brep'
ms='none lever_greatest ray_world rim_loose rim_tight shape_half shape_loose climb_once centre_foot radius_level uref_raw touch_scale depth_at_origin confirm_none confirm_band floor_none'.split()
for m in ms:
    for e in ('1e-9','1e-6','1.37e-12'):
        r=subprocess.run([N+'gbm','a_plane_cuts_a_spheroid','a_line_crosses_a_spheroid','a_spheroid_is_read','carrier_resolution','least_arm','line_quadric::','spheroids_least'],env=dict(os.environ,CAD_TOLERANCE_EPS=e,N4_MUT=m),capture_output=True,text=True,cwd=W)
        print(m,e,re.findall(r'\d+ passed; \d+ failed',r.stdout),re.findall(r'^test (\S+) \.\.\. FAILED',r.stdout,re.M)[:5],flush=True)
