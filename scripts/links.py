"""Verify local README links, diagrams' files and Markdown headings."""
import re
from pathlib import Path
from urllib.parse import urlparse

def links(document):
    body=document.read_text(encoding="utf-8")
    refs=re.findall(r'\]\(([^)]+)\)|(?:src|href)="([^"]+)"',body)
    return [a or b for a,b in refs]

def anchors(path):
    text=path.read_text(encoding="utf-8")
    for title in re.findall("^#+ (.+)$",text,re.MULTILINE):
        yield re.sub(r"[^\w -]","",title.lower()).replace(" ","-")

count=0
for page in [*Path('.').glob('*.md'),*Path('docs').glob('*.md')]:
    for href in links(page):
        url=urlparse(href)
        if url.scheme:
            continue
        target=page.parent/url.path if url.path else page
        assert target.exists(),(page,href)
        if url.fragment:
            assert url.fragment in anchors(target),(page,href)
        count+=1
print(f"Verified {count} local links")
