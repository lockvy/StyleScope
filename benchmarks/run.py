"""Run from the repository root. No network or shell commands during measurement."""
import hashlib
import json
import os
import platform
import statistics
import subprocess
import time
from pathlib import Path
import psutil

root = Path("benchmarks")
inputs = root / "inputs"
inputs.mkdir(exist_ok=True)
exe = "./target/release/examples/measure" + (".exe" if os.name == "nt" else "")
commands = {"Rust": [exe], "JS": ["node", "--max-old-space-size=12288", "benchmarks/measure.cjs"]}
cases = {"startup": None, "fixture": Path("tests/fixtures/upstream.css")}
for name, n in zip(["10 KB","100 KB","1 MB","10 MB","100 MB"], range(4,9)):
    # Cycle through 4096 distinct selectors. Exact decimal size, valid trailing whitespace.
    size = 10**n
    path = inputs / f"{size}.css"
    with path.open("wb") as f:
        i = 0
        while True:
            line = (f".grid .item-{i%4096}:hover > span {{ color: #{(i*7919)%16777216:06x}; "
                    f"margin: {i%16}px; padding: 0; display: block; opacity: .85; }}\n").encode()
            if f.tell()+len(line)>size:
                f.write(b" "*(size-f.tell()))
                break
            f.write(line)
            i+=1
    cases[name] = path
cases.update({"Pure 3.0.0": root/"node_modules/purecss/build/pure-min.css",
              "Bootstrap 5.3.8": root/"node_modules/bootstrap/dist/css/bootstrap.min.css"})

def run(command, path):
    start=time.perf_counter()
    proc=psutil.Popen(command+([str(path)] if path else []),stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    peak=cpu=0
    reason=None
    while proc.poll() is None:
        try:
            mem=proc.memory_info()
            peak=max(peak,getattr(mem,"peak_wset",mem.rss))
            times=proc.cpu_times()
            cpu=max(cpu,times.user+times.system)
            if peak>10*1024**3 or psutil.virtual_memory().available < 2*1024**3 or time.perf_counter()-start>300:
                reason="resource guard"
                proc.kill()
                break
        except psutil.NoSuchProcess:
            break
        time.sleep(.002)
    out,err=proc.communicate()
    elapsed=time.perf_counter()-start
    if proc.returncode:
        print(err.decode(errors="replace")[-300:])
        return {"error":reason or f"exit {proc.returncode}"}
    result={"wall_ms":1000*elapsed,"peak_bytes":peak,"cpu_percent":cpu/elapsed*100}
    if path:
        ms,*metrics=json.loads(out)
        result.update(ms=ms,MBps=path.stat().st_size/(1000*ms),metrics=metrics)
    return result

def version(*args):
    return subprocess.check_output(args,text=True).strip()

data={"os":platform.platform(),"cpu":platform.processor(),"threads":psutil.cpu_count(),
      "memory":psutil.virtual_memory().total,"rust":version("rustc","-V"),"node":version("node","--version"),
      "cases":{}}
for name,path in cases.items():
    row=data["cases"][name]={"bytes":path.stat().st_size if path else 0,
        "sha256":hashlib.sha256(path.read_bytes()).hexdigest() if path else None,"Rust":[],"JS":[]}
    for i in range(1 if name=="100 MB" else 3):
        for lang in (["Rust","JS"] if i%2==0 else ["JS","Rust"]):
            result=run(commands[lang],path)
            row[lang].append(result)
            print(name,lang,result,flush=True)
            (root/"results.json").write_text(json.dumps(data,indent=2)+"\n")
