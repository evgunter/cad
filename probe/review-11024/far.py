import sys
fn=sys.argv[1]; src=open('truth.py').read().split("print(fn,dict(c))")[0]
sys.argv=['x',fn,sys.argv[2]]; exec(src)
d=sorted(float(b[1]) for b in best); u=[x/(10*float(eps)) for x in d]
print(fn,'distance over Ke: median %.4g, 90%% %.4g, max %.4g'%(u[len(u)//2],u[len(u)*9//10],u[-1]))
b=max(best,key=lambda b:b[1]); print('   farthest:',b[3],' '.join(b[4]),'|',' '.join(b[5]))
