#!/usr/bin/env python3
"""Build and check the prompts for a text-to-image model.

Usage: art_prompts.py [bundle.zip]

Reads art/subjects.toml, writes art/prompts.json and checks it. With an argument it
also writes a zip with one text file per picture, for pasting. Needs only the
standard library (Python 3.11 or newer).
"""
import csv
import io
import json
import re
import sys
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ART = ROOT / "art"
CONTENT = ROOT / "content"
KINDS = ["location", "hero", "extra", "npc", "monster", "item"]

# Creatures that the stories mention, but that have no picture under their guide page.
DRAWN_ELSEWHERE = {
    "goblin-warrior": "Skrit", "dire-wolf": "Sedivka", "wight": "King Hareth",
    "bandit-captain": "Captain Dorrick", "priest": "Prior Sunniva", "noble": "Lady Isaura",
    "riding-horse": "a shape of Nettle", "spider": "a shape of Nettle", "rat": "a shape of Nettle",
}
# Words that must not appear in a description. The style text says what the picture is not.
FORBIDDEN = re.compile(
    r"pixel|\b3d\b|photo|anime|manga|\brender|in the style of|by the artist|transparent background"
    r"|\bgore|\bblood|corpse|--\w|\bD&D\b|dungeons|disney|ghibli|tolkien|warhammer|zelda", re.I)


# --- Building ---------------------------------------------------------------

def build(data):
    """Turn every subject into one illustration and its tokens."""
    prompts = []
    for pic in data["picture"]:
        kind, story, name = pic["kind"], pic["story"], pic["id"]
        style, palette = data["style"], data["stories"][story]["palette"]

        def add(suffix, use, title, aspect, text, negative):
            prompts.append({
                "id": f"{story}-{name}{suffix}", "story": story, "kind": kind, "use": use,
                "page": pic.get("page"), "title": title, "aspect": aspect,
                "size": data["size"][aspect], "file": f"{story}/{name}{suffix}.png",
                "later": pic.get("later", False), "prompt": text, "negative_prompt": negative,
            })

        negative = data["negative"]
        figure = negative.get(kind, negative["figure"])
        add("", "illustration", pic["title"], pic.get("aspect", data["aspect"][kind]),
            " ".join([data["lead"][kind], pic["scene"], palette, style["illustration"], style["no"]]),
            f"{negative['all']}, {figure}")

        tokens = pic.get("tokens", [])
        for number, text in enumerate(tokens, 1):
            many = len(tokens) > 1
            ground = pic.get("ground", data["ground"][kind])
            add(f"-token-{number}" if many else "-token", "token",
                f"{pic['title']}, token {number}" if many else f"{pic['title']}, token", "1:1",
                " ".join([data["lead"]["token"], text, style["framing"].format(ground=ground), style["token"], style["no"]]),
                f"{negative['all']}, {figure}, {negative['token']}")
    return prompts


# --- Checking ---------------------------------------------------------------

def story_pages():
    """Yield (page id, type, text) of every story page."""
    for path in sorted((CONTENT / "stories").rglob("*.md")):
        text = path.read_text()
        name = path.relative_to(CONTENT / "stories").with_suffix("").as_posix()
        yield "stories:" + name.removesuffix("/index"), re.search(r"^type: (\w+)", text, re.M)[1], text


def check(data, prompts):
    """Return a list of problems."""
    problems = []
    for key in "id", "file":
        values = [p[key] for p in prompts]
        problems += [f"{key} used twice: {v}" for v in sorted(set(values)) if values.count(v) > 1]

    pages = list(story_pages())
    monsters = {p.stem for p in (CONTENT / "guide/srd/monsters").glob("*.md")}
    known = {page for page, _, _ in pages} | {f"guide:{m}" for m in monsters}
    for p in prompts:
        if not re.fullmatch(r"[a-z0-9-]+", p["id"]):
            problems.append(f"{p['id']}: id is not plain ASCII")
        if p["page"] and p["page"] not in known:
            problems.append(f"{p['id']}: no such page: {p['page']}")
        words = len(p["prompt"].split())
        if not 90 <= words <= 200:
            problems.append(f"{p['id']}: {words} words")

    for pic in data["picture"]:
        if pic["kind"] not in KINDS:
            problems.append(f"{pic['id']}: unknown kind {pic['kind']}")
        for text in [pic["scene"], *pic.get("tokens", [])]:
            if found := FORBIDDEN.search(text):
                problems.append(f"{pic['id']}: forbidden word: {found[0]}")
        if (pic["kind"] not in ("location", "item")) != bool(pic.get("tokens")):
            problems.append(f"{pic['id']}: people and creatures need a token, places and things do not")

    drawn = {p["page"] for p in prompts}
    for page, kind, text in pages:
        if kind in ("npc", "character", "map", "place", "item") and page not in drawn:
            problems.append(f"no picture for {page}")
        for name in re.findall(r"\[\[guide:([\w-]+)", text):
            if name in monsters and f"guide:{name}" not in drawn and name not in DRAWN_ELSEWHERE:
                problems.append(f"no picture for guide:{name}, used by {page}")
    return problems


# --- The zip ----------------------------------------------------------------

def story_markdown(title, prompts):
    out = [f"# {title}\n"]
    for p in prompts:
        later = "  \n**Show it later:** it gives something away." if p["later"] else ""
        out.append(f"## {p['title']}\n\nSave as `{p['file']}`, {p['aspect']}, for example {p['size']}.{later}\n\n"
                   f"```text\n{p['prompt']}\n```\n\nNegative prompt, if the model takes one:\n\n"
                   f"```text\n{p['negative_prompt']}\n```\n")
    return "\n".join(out)


def write_zip(target, data, prompts):
    table = io.StringIO()
    writer = csv.DictWriter(table, prompts[0].keys(), lineterminator="\n")
    writer.writeheader()
    writer.writerows(prompts)
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as z:
        z.write(ART / "README.md", "README.md")
        z.write(ART / "prompts.json", "prompts.json")
        z.writestr("prompts.csv", "\ufeff" + table.getvalue())  # the mark makes spreadsheets read UTF-8
        for story, info in data["stories"].items():
            mine = [p for p in prompts if p["story"] == story]
            z.writestr(f"{story}.md", story_markdown(info["title"], mine))
            for p in mine:
                z.writestr(p["file"].removesuffix(".png") + ".txt", p["prompt"] + "\n")


def main():
    data = tomllib.loads((ART / "subjects.toml").read_text())
    prompts = build(data)
    if problems := check(data, prompts):
        sys.exit("\n".join(problems))
    (ART / "prompts.json").write_text(json.dumps(prompts, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(prompts)} prompts")
    if len(sys.argv) > 1:
        write_zip(sys.argv[1], data, prompts)


if __name__ == "__main__":
    main()
