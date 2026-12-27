import re,subprocess,os,sys,numpy as np
def run(f,s,arm=None):
    e=dict(os.environ,RAYON_NUM_THREADS='1'); 
    if arm: e['REVIEW_ARM']=arm
    return subprocess.run(['bin/ring.zz',f,str(s),str(s+1)],env=e,capture_output=True,text=True).stderr.split('\n')
P=lambda t:np.array([[float(a) for a in m] for m in re.findall(r'\{ x: ([-\de.]+), y: ([-\de.]+), z: ([-\de.]+) \}',t)])
def inside(pt,poly):
    n=np.zeros(3)
    for i in range(len(poly)): n+=np.cross(poly[i]-poly[0],poly[(i+1)%len(poly)]-poly[0])
    k=np.abs(n).argmax(); u=[i for i in range(3) if i!=k]; p=pt[u]; q=poly[:,u]; r=False
    for i in range(len(q)):
        a,b=q[i],q[i-1]
        if (a[1]>p[1])!=(b[1]>p[1]) and p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0]: r=not r
    return r
if __name__=="__main__":
  for f,s,arm in [('holes',139,None),('holes',210,None),('holes',759,None),('holes',5015,None),('corners',171,'/h0:1'),('tilt',1067,None),('tilt',5158,None)]:
      L=run(f,s,arm); last=[]
      for l in L:
          if l.startswith('ZE edge'): last=[l]
          elif l.startswith('ZE    in'): last.append(l)
          elif l.startswith('ZZ'):
              e=P(last[0].split('its faces')[0]); mid=(e[0]+e[1])/2
              print(f,s,arm or '',l[:260]); print('   ',re.search(r'after \d+ partings',last[0])[0],'edge',np.round(e,3).tolist())
              for g in last[1:]:
                  p=P(g); print('    face',re.search(r'FaceKey\(\w+\) surf SurfaceKey\(\w+\) rings \d',g)[0],re.search('divides \w+',g)[0],'holds the edge\'s middle:',inside(mid,p),len(p),'corners', np.round(p,3).tolist() if 'nplaced' in l else '')
  