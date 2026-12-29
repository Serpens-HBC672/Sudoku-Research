import subprocess,selectors,sys,time,os,pathlib
root=pathlib.Path(__file__).resolve().parent
jar=os.environ['HDK_JAR']
proc=None
for line in sys.stdin:
    i,puzzle=line.split()
    if proc is None:
        proc=subprocess.Popen(['java','-XX:ActiveProcessorCount=1','-Xmx1900m','-Djava.awt.headless=true','-Duser.language=en','-Djava.io.tmpdir=.', '-cp',f'{root}:{jar}','Batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
        sel=selectors.DefaultSelector()
        sel.register(proc.stdout,selectors.EVENT_READ)
    t=time.monotonic()
    print('start',i,file=sys.stderr,flush=True)
    proc.stdin.write(line.encode());proc.stdin.flush()
    result=proc.stdout.readline().decode().strip() if sel.select(180) else 'timeout'
    if not result or result=='timeout':
        result=f'{i},{result or "error"},{int((time.monotonic()-t)*1e6)},'
        proc.kill();proc.wait();sel.close();proc=None
    assert result.startswith(i+',')
    print(result,flush=True)
if proc:
    proc.stdin.close()
    assert proc.wait()==0
