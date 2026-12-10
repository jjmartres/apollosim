#!/usr/bin/env python3
"""Audits the website's descent replay (site/timeline.js) against its source.

Every quote must appear verbatim in the Apollo Lunar Surface Journal transcript at its GET,
spoken by its speaker; events by "—" are the Journal's own notes. Run it after editing the
timeline (it needs the network, so CI does not run it):

    scripts/check-timeline.py            # fetches the Journal page
    scripts/check-timeline.py page.html  # or uses a saved copy
"""
import html
import json
import re
import sys
import urllib.request

URL = "https://www.apollojournals.org/alsj/a11/a11.landing.html"

js = open("site/timeline.js", encoding="utf-8").read()
E = json.loads(js[js.index("/* BEGIN TIMELINE */") + 20: js.index("/* END TIMELINE */")])
if len(sys.argv) > 1:
    s = open(sys.argv[1], encoding="latin-1").read()
else:
    req = urllib.request.Request(URL, headers={"User-Agent": "Mozilla/5.0 (source check)"})
    s = urllib.request.urlopen(req, timeout=60).read().decode("latin-1")
t = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", s)))
bad = 0; prev = ""
for ev in E:
    if ev["get"] < prev: print("ORDER", ev["get"]); bad += 1
    prev = ev["get"]
    if not ev["text"]: continue
    ok = False
    for m in re.finditer(re.escape(ev["get"]) + r" (\w+)", t):
        nxt = re.search(r"\d{3}:\d\d:\d\d \w+", t[m.end():])
        seg = t[m.end(): m.end() + (nxt.start() if nxt else 600)]
        who_ok = ev["who"] == "—" or m.group(1) == ev["who"]
        if who_ok and ev["text"] in seg: ok = True; break
    if not ok and ev["who"] == "—":
        # A Journal note quoting another source: the GET and the text close together.
        ok = any(ev["text"] in t[m.start(): m.start() + 300] for m in re.finditer(re.escape(ev["get"]), t))
    if not ok: print("MISMATCH", ev["get"], ev["who"], ev["text"]); bad += 1
print(f"{len(E)} events, {bad} problems"); sys.exit(1 if bad else 0)
