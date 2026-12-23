import subprocess,sys,os,resource,threading,time
# cap.py GB secs cmd...
gb=float(sys.argv[1]);t=float(sys.argv[2])
def pre(): resource.setrlimit(resource.RLIMIT_AS,(int(gb*1e9),)*2)
s=time.time()
p=subprocess.Popen(sys.argv[3:],preexec_fn=pre,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
threading.Timer(t,p.kill).start() if False else None
try: o,_=p.communicate(timeout=t)
except subprocess.TimeoutExpired: p.kill();o,_=p.communicate();print("TIMED OUT")
print(o.decode()[-2500:]);print("rc",p.returncode,"peak MB",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//1024,"s",round(time.time()-s,1))
