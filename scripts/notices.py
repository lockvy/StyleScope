"""Collect redistribution notices from the exact Cargo dependency graph."""
import json
from pathlib import Path
import subprocess

data=json.loads(subprocess.check_output(["cargo","metadata","--locked","--format-version","1"]))
parts=["StyleScope dependencies. Unmodified crate sources are linked below."]
for package in data["packages"]:
    if package["source"] is None:
        continue
    name,version=package["name"],package["version"]
    folder=Path(package["manifest_path"]).parent
    files=sorted(p for p in folder.iterdir() if p.is_file() and
                 p.name.lower().startswith(("license","notice","copying","unlicense")))
    if not files:
        raise RuntimeError(f"Missing notices for {name}")
    parts.append(f"{name} {version} ({package['license']})\nhttps://crates.io/api/v1/crates/{name}/{version}/download")
    parts.extend(p.name+"\n"+p.read_text(encoding="utf-8").replace("\r\n","\n") for p in files)
Path("DEPENDENCIES.txt").write_text("\n\n".join(parts),encoding="utf-8",newline="\n")
