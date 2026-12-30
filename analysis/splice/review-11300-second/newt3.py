import sys,importlib.util
def load(f):
    d={};pose={}
    for l in open(f,errors='replace'):
        if l.startswith('POSE'): _,i,w=l.split(' ',2); pose[int(i)]=w.strip()
        elif l.startswith('R '):
            h,s=l[2:].split(': ',1); i,k=h.split(' '); d[(int(i),k)]=s.strip()
    return d,pose
m,_=load(sys.argv[1]);h,p=load(sys.argv[2])
import re
for k,b in h.items():
    a=m.get(k)
    if ('t3' in b or b.startswith('NOVOL')) and not (a and ('t3' in a or a.startswith('NOVOL'))): print(k,p[k[0]],'\n  main',(a or '-')[:160],'\n  head',b[:120])
