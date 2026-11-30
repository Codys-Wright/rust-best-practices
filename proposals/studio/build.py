"""Check the proposed graph and build the picture. Run: python3 build.py"""
import json, pathlib, sys, collections

here = pathlib.Path(__file__).parent
crates, order, folders = {}, [], {}
for line in (here / "graph.txt").read_text().splitlines():
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    if line.startswith("@"):
        folder, names, about = [part.strip() for part in line[1:].split("|")]
        folders[folder] = {"crates": names.split(), "about": about}
        continue
    name, kind, area, deps, what = [part.strip() for part in line.split("|")]
    assert name not in crates, f"{name} is listed twice"
    crates[name] = {"kind": kind, "area": area, "deps": deps.split(), "what": what}
    order.append(name)

# Every crate lives in exactly one folder.
placed = [name for folder in folders.values() for name in folder["crates"]]
assert sorted(placed) == sorted(crates), f"folders and crates disagree: {sorted(set(placed) ^ set(crates))}"
for path, folder in folders.items():
    for name in folder["crates"]:
        crates[name]["folder"] = path
        # A crate's area is the folder it's under, so the two can't disagree.
        top = path.split("/")[1] if path.startswith("features/") else path
        assert crates[name]["area"] == top, f"{name} says area {crates[name]['area']} but is in {path}"

# Which kinds a kind may depend on. The whole plan rests on this table.
ALLOWED = {
    "contract": {"contract"},
    "library": {"contract", "library"},
    "impl": {"contract", "library"},
    "ui": {"contract", "library", "ui"},
    "assembly": {"contract", "library", "impl", "ui"},
    "app": {"contract", "library", "assembly", "ui"},
}
problems = []
for name, crate in crates.items():
    for dep in crate["deps"]:
        if dep not in crates:
            problems.append(f"{name}: depends on {dep}, which isn't in the plan")
        elif crates[dep]["kind"] not in ALLOWED[crate["kind"]]:
            problems.append(f"{name} ({crate['kind']}) may not depend on {dep} ({crates[dep]['kind']})")
if problems:
    sys.exit("\n".join(problems))

users = collections.defaultdict(set)
for name, crate in crates.items():
    for dep in crate["deps"]:
        users[dep].add(name)

def rebuilds(name):
    seen, todo = set(), [name]
    while todo:
        for user in users[todo.pop()]:
            if user not in seen:
                seen.add(user)
                todo.append(user)
    return seen

for name, crate in crates.items():
    crate["rebuilds"] = sorted(rebuilds(name))
    # The promise: an implementation is used by assemblies and nothing else.
    if crate["kind"] == "impl":
        outside = [u for u in users[name] if crates[u]["kind"] != "assembly"]
        assert not outside, f"{name} is an implementation used by {outside}"

by_kind = collections.defaultdict(list)
for name, crate in crates.items():
    by_kind[crate["kind"]].append(len(crate["rebuilds"]))
print(f"{len(crates)} crates, {sum(len(c['deps']) for c in crates.values())} edges, every edge allowed\n")
print("kind        crates  rebuilds when edited (fewest / typical / most)")
for kind in ["contract", "library", "impl", "ui", "assembly", "app"]:
    counts = sorted(by_kind[kind])
    print(f"{kind:<10} {len(counts):>6}  {counts[0]:>3} / {counts[len(counts) // 2]:>3} / {counts[-1]:>3}")
print()
for name in ["reverb", "stretch-pv", "audio-item-player", "lighting-cue-player", "dmx-artnet", "sampler", "project-document", "lighting-cue-item", "track", "item", "processor", "dsp-core", "time", "ui-kit", "timeline-view", "light-fixture", "dmx", "studio-engine"]:
    c = crates[name]
    print(f"edit {name:<18} ({c['kind']:<8}) rebuilds {len(c['rebuilds']):>3}: {', '.join(c['rebuilds'][:9])}{' …' if len(c['rebuilds']) > 9 else ''}")

# The page on its own brings its own colours. Embedded somewhere that has a
# theme (the T3 thread), it uses that theme's.
STANDALONE = """<style>
  :root { --background: #f7f8fa; --foreground: #15181d; --muted-foreground: #5b6470; --card: #ffffff; --secondary: #eef0f3; --border: #dde1e6; --ring: #7b8794;
          --primary: #1f3a5f; --primary-foreground: #ffffff; --warning: #b7791f; --warning-surface: #fdf3dc; --info: #2b6cb0; --destructive: #c0392b; --success: #1e7a4c;
          --radius: 10px; --font-sans: system-ui, sans-serif; --font-mono: ui-monospace, "JetBrains Mono", monospace; }
  @media (prefers-color-scheme: dark) {
    :root { --background: #131518; --foreground: #e6e8ec; --muted-foreground: #98a2ae; --card: #1b1e23; --secondary: #23272e; --border: #2c323a; --ring: #6b7785;
            --primary: #8ab4f8; --primary-foreground: #10141a; --warning: #e0a94a; --warning-surface: #3a2f17; --info: #7fb2e5; --destructive: #f08a7c; --success: #6fcf97; }
  }
  body { margin: 0; background: var(--background); }
  .sg { max-width: 1100px; margin: 0 auto; padding: 24px 16px 48px; }
</style>"""
template = (here / "viewer.html").read_text()
data = json.dumps({"order": order, "crates": crates, "folders": folders}, separators=(",", ":"))
page = template.replace("/*DATA*/null", data)
(here / "graph.html").write_text(page.replace("<!--STANDALONE-->", STANDALONE))
(here / "graph-embed.html").write_text(page.replace("<!--STANDALONE-->", ""))
print(f"\nwrote {here / 'graph.html'} (open it in a browser) and graph-embed.html")

# A second, plain page: every feature folder by area, with what it is.
import html
areas = collections.OrderedDict()
for path, folder in folders.items():
    parts = path.split("/")
    area = parts[1] if parts[0] == "features" else parts[0]
    areas.setdefault(area, []).append((parts[-1] if parts[0] == "features" else "", folder))
cards = []
for area, features in areas.items():
    top = f"features/{area}/" if any(name for name, _ in features) else f"{area}/"
    cards.append(f'<h3><span class="dim">{html.escape(top.rsplit(area + "/", 1)[0])}</span>{html.escape(area)}/</h3><div class="grid">')
    for name, folder in features:
        crates_html = " ".join(f"<code>{html.escape(c)}</code>" for c in folder["crates"])
        title = f"<b>{html.escape(name)}/</b>" if name else ""
        cards.append(f'<div class="card">{title}<span class="about">{html.escape(folder["about"])}</span><div class="crates">{crates_html}</div></div>')
    cards.append("</div>")
FEATURES = """<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Studio features</title>
<!--STANDALONE-->
<style>
  .sf { font-family: var(--font-sans); color: var(--foreground); font-size: 12.5px; line-height: 1.35; }
  .sf h3 { font-family: var(--font-mono); font-size: 13px; font-weight: 600; margin: 12px 0 5px; }
  .sf h3:first-child { margin-top: 0; }
  .sf .dim { color: var(--muted-foreground); font-weight: 400; }
  .sf .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(215px, 1fr)); gap: 5px; }
  .sf .card { background: var(--card); border: 1px solid var(--border); border-radius: var(--radius); padding: 6px 9px; min-width: 0; }
  .sf .card b { font-family: var(--font-mono); font-size: 12.5px; display: block; }
  .sf .about { color: var(--foreground); }
  .sf .crates { margin-top: 4px; display: flex; flex-wrap: wrap; gap: 3px 6px; }
  .sf code { font-family: var(--font-mono); font-size: 10.5px; color: var(--muted-foreground); }
</style></head><body><div class="sf">""" + "".join(cards) + "</div></body></html>"
(here / "features.html").write_text(FEATURES.replace("<!--STANDALONE-->", STANDALONE.replace(".sg {", ".sf {")))
(here / "features-embed.html").write_text(FEATURES.replace("<!--STANDALONE-->", ""))
print("wrote features.html and features-embed.html")
