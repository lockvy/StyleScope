"""Derive tables and a readable speedup chart from raw measurements."""
import json
from pathlib import Path
from statistics import median

cases=json.loads(Path("benchmarks/results.json").read_text())["cases"]
times=["| Input | Rust ms | JS ms | Speedup | Time saved | Rust / JS MB/s |",
       "|:--|--:|--:|--:|--:|--:|"]
usage=["| Input | Peak MiB Rust / JS | CPU % Rust / JS | Process ms Rust / JS | Gzip bytes Rust / JS |",
       "|:--|--:|--:|--:|--:|"]
svg=['<svg xmlns="http://www.w3.org/2000/svg" width="960" height="490" viewBox="0 0 960 490">',
     '<rect width="960" height="490" rx="14" fill="#14181e"/>',
     '<g font-family="Segoe UI,Arial,sans-serif" fill="#eff6fa" font-size="19">',
     '<text x="38" y="48" font-size="25" font-weight="600">Analysis speedup vs. CSS Stats 4.0.5</text>',
     '<text x="38" y="80" fill="#9ca7b6" font-size="16">JavaScript time ÷ Rust time  ·  fresh processes  ·  higher is faster</text>']
y=125
for label,row in cases.items():
    if label=="startup":
        continue
    def both(key,scale=1):
        return [median(run[key] for run in row[lang])/scale for lang in ["Rust","JS"]]
    a,b=both("ms")
    speed=b/a
    throughput=" / ".join(f"{x:.2f}" for x in both("MBps"))
    times.append(f"| {label} | {a:,.3f} | {b:,.3f} | {speed:.2f}× | {100*(1-a/b):.1f}% | {throughput} |")
    mem=" / ".join(f"{x:,.2f}" for x in both("peak_bytes",1048576))
    cpu=" / ".join(f"{x:.1f}" if ms>=20 else "—" for x,ms in zip(both("cpu_percent"),[a,b]))
    wall=" / ".join(f"{x:,.2f}" for x in both("wall_ms"))
    gzip=" / ".join(f"{row[lang][0]['metrics'][-1]:,}" for lang in ["Rust","JS"])
    usage.append(f"| {label} | {mem} | {cpu} | {wall} | {gzip} |")
    assert all(r["metrics"][:7]==row["Rust"][0]["metrics"][:7] for l in ("Rust","JS") for r in row[l])
    width=speed*27
    svg.append(f'<text x="38" y="{y}">{label}</text><rect x="220" y="{y-17}" width="{width:.1f}" height="18" rx="3" fill="#63e6b4"/><text x="{240+width:.1f}" y="{y}">{speed:.2f}×</text>')
    y+=46
svg.append('</g></svg>')
Path("assets/benchmarks.svg").write_text("\n".join(svg)+"\n",encoding="utf-8")
print("\n".join(times)+"\n\n"+"\n".join(usage))
