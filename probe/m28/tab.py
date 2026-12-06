import sys,glob; sys.path.insert(0,'/home/user/readcost-scratch'); from an import summary
for pat in sys.argv[1:]:
    for g in sorted(glob.glob('/home/user/readcost-scratch/runs/'+pat)):
        s=summary(g)
        if not s: print(g.split('/')[-1],'EMPTY'); continue
        print(g.split('/')[-1].replace('.m28',''), 'L',s['leaves'],'C',s['cert'], 'leaf_s',round(s['leaf_ms_med']/1e3,2),'sum_s',round(s['leaf_ms_sum']/1e3,1),'reads',int(s['reads_per_leaf']),'read_s',round(s['read_us_per_leaf']/1e6,3),'nodes',int(s['nodes']),'forms',int(s['forms']),'rssMB',s['rss_kb_first']//1000,s['rss_kb_last']//1000)
