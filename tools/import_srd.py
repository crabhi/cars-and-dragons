#!/usr/bin/env python3
"""Convert the SRD 5.2.1 PDF into structured guide pages.

Usage: import_srd.py SRD_CC_v5.2.1.pdf content/guide/srd

The PDF is https://media.dndbeyond.com/compendium-images/srd/5.2/SRD_CC_v5.2.1.pdf
(CC-BY-4.0, see NOTICE.md). Needs pdfplumber and PyYAML. Output is deterministic,
so a change to this script shows up as a reviewable diff of the content.
"""
import re
import shutil
import sys
from multiprocessing import Pool
from pathlib import Path

import pdfplumber
import yaml

GUTTER = 303
ORIGINS = ("Acolyte Criminal Sage Soldier Dragonborn Dwarf Elf Gnome Goliath Halfling Human Orc "
           "Tiefling").split()
ABILITIES = ["str", "dex", "con", "int", "wis", "cha"]


# --- PDF to lines -----------------------------------------------------------

def page_lines(page):
    """Yield lines in reading order, grouping characters by text baseline."""
    rows = {}
    for ch in page.chars:
        base = page.height - ch["matrix"][5]
        if base > 740:  # footer
            continue
        key = next((k for k in rows if abs(k - base) < 2.0), base)
        rows.setdefault(key, []).append(ch)
    wide = sum(
        any(299 < c["x0"] and c["x1"] < 309 and c["text"].strip() for c in cs)
        for cs in rows.values()
    )
    full = wide > 0.2 * len(rows)
    columns = [(0, 9999)] if full else [(0, GUTTER), (GUTTER, 9999)]
    for lo, hi in columns:
        for key in sorted(rows):
            chars = [c for c in rows[key] if lo <= (c["x0"] + c["x1"]) / 2 < hi]
            line = make_line(sorted(chars, key=lambda c: c["x0"]), key)
            if line:
                yield line


_open = {}


def read_page(job):
    path, number = job
    if path not in _open:
        _open[path] = pdfplumber.open(path)
    page = _open[path].pages[number - 1]
    lines = list(page_lines(page))
    page.close()
    return number, lines


def make_line(chars, base):
    text, last, spans = "", None, []
    for ch in chars:
        if ch["text"].isspace():
            continue
        font = ch["fontname"].split("+")[-1]
        gap = ch["x0"] - last["x1"] if last else 0
        sep = ""
        if last and gap > 9 and "Gill" in font:
            sep = " | "
        elif last and gap > 0.13 * ch["size"]:
            sep = " "
        style = "b" if "Bold" in font else "i" if "Italic" in font else ""
        if spans and spans[-1][0] == style:
            spans[-1][1] += sep + ch["text"]
        else:
            if spans:
                spans[-1][1] += sep
                sep = ""
            spans.append([style, sep + ch["text"]])
        text += sep + ch["text"]
        last = ch
    if not text:
        return None
    text = "".join(s[1] for s in spans)
    first = next(c for c in chars if not c["text"].isspace())
    return {
        "text": text.strip(),
        "font": first["fontname"].split("+")[-1],
        "size": round(max(c["size"] for c in chars), 1),
        "x": first["x0"],
        "y": base,
        "spans": spans,
    }


def is_heading(line):
    return "GillSans" in line["font"] and line["size"] >= 11.5


# --- lines to text ----------------------------------------------------------

def join(lines):
    """Re-flow lines into paragraphs, keeping table rows and list items apart."""
    out, prev = [], None
    for ln in lines:
        text = render(ln)
        table = "Gill" in ln["font"] and ln["size"] < 11.5
        if is_heading(ln):
            out.append("\n### " + ln["text"])
            prev = None
            continue
        gap = ln["y"] - prev["y"] if prev else 0
        new = (
            prev is None
            or table
            or ("Gill" in prev["font"] and prev["size"] < 11.5)
            or text.startswith(("**", "•"))
            or gap > 14
            or (gap > 0 and ln["x"] - prev["x"] > 5 and "Gill" not in ln["font"]
                and not out[-1].startswith(("**", "•")))
        )
        if new or not out:
            out.append(text)
        elif out[-1].endswith("-") and text[:1].islower():
            out[-1] = out[-1][:-1] + text
        else:
            out[-1] += " " + text
        prev = ln
    text = "\n".join(out)
    text = text.replace("**\n**", "\n").replace("** **", " ")
    return re.sub(r"\n{3,}", "\n\n", text).strip()


def render(line):
    if "Gill" in line["font"]:
        return line["text"]
    if line["spans"] and line["spans"][0][0] == "b" and len(line["spans"]) > 1:
        head = line["spans"][0][1].strip()
        return f"**{head}** " + "".join(s[1] for s in line["spans"][1:]).strip()
    return line["text"]


def slug(text):
    text = text.lower().replace("’", "").replace("'", "")
    return re.sub(r"[^a-z0-9]+", "-", text).strip("-")


def first_sentences(text, limit=220):
    plain = re.sub(r"\*\*|^### .*$|^.*\|.*$", "", text, flags=re.M)
    plain = " ".join(plain.split())
    cut = ""
    for sent in re.split(r"(?<=[.!?:]) ", plain):
        if cut and len(cut) + len(sent) > limit:
            break
        cut += (" " if cut else "") + sent
    return cut if len(cut) <= limit + 80 else cut[:limit].rsplit(" ", 1)[0] + "…"


def split(lines, size, tolerance=0.6):
    """Split at headings of `size`; returns [(title, lines)] after the first."""
    parts = []
    for ln in lines:
        if is_heading(ln) and abs(ln["size"] - size) <= tolerance:
            if parts and not parts[-1][1]:  # heading wrapped over two lines
                parts[-1][0] += " " + ln["text"]
            else:
                parts.append([ln["text"], []])
        elif is_heading(ln) and ln["size"] > size + tolerance:
            parts.append(["", []])
        elif parts:
            parts[-1][1].append(ln)
    return [(t, ls) for t, ls in parts if t and ls]


# --- monsters ---------------------------------------------------------------

def num(text):
    return int(text.replace(" ", "").replace("−", "-").replace("–", "-").replace("+", "").replace(",", ""))


def parse_damage(text):
    found = []
    for m in re.finditer(r"(\d+)(?: \((\d+d\d+(?: ?[+−-] ?\d+)?)\))? ([A-Z][a-z]+) damage", text):
        dice = (m[2] or m[1]).replace(" ", "").replace("−", "-")
        tail = text[m.end():].split(".")[0]
        entry = {"dice": dice, "type": m[3].lower()}
        if re.match(r",? if\b", tail):
            entry["when"] = tail.strip(" ,")
        found.append(entry)
    return found


def monster(title, lines):
    data = {"abilities": {}}
    kind = lines[0]["text"]
    head, body, in_body, table = [], [], False, []
    for ln in lines[1:]:
        if is_heading(ln):
            in_body = True
        if in_body:
            body.append(ln)
        elif re.match(r"(Str|Int)\b", ln["text"], re.I) and "Gill" in ln["font"]:
            table.append(" ".join(ln["text"].replace("|", " ").split()))
        elif "MOD" not in ln["text"]:
            label = ln["spans"][0][0] == "b"
            if label or not head:
                head.append(ln["text"])
            else:
                head[-1] += " " + ln["text"]
    for row in table:
        for m in re.finditer(r"([A-Za-z]{3}) ?(\d+) ([+−-]?\d+) ([+−-]?\d+)", row):
            data["abilities"][m[1].lower()] = {
                "score": int(m[2]), "mod": num(m[3]), "save": num(m[4])}
    flat = "\n".join(head)
    m = re.search(r"^AC (\d+)", flat, re.M)
    if not m or len(data["abilities"]) != 6:
        if m or table:
            print("incomplete stat block:", title, table, file=sys.stderr)
        return None
    data["ac"] = int(m[1])
    m = re.search(r"Initiative ([+−-]\d+)", flat)
    data["initiative"] = num(m[1]) if m else data["abilities"]["dex"]["mod"]
    m = re.search(r"^HP (\d+)(?: \(([^)]+)\))?", flat, re.M)
    data["hp"] = data["max_hp"] = int(m[1])
    if m[2]:
        data["hp_dice"] = m[2].replace(" ", "").replace("−", "-")
    for key in ("Speed", "Skills", "Vulnerabilities", "Resistances", "Immunities",
                "Gear", "Senses", "Languages"):
        m = re.search(rf"^{key} (.+)$", flat, re.M)
        if m:
            data[key.lower()] = m[1]
    m = re.search(r"^CR ([\d/]+) \(XP ([\d,]+).*?PB ([+]\d+)", flat, re.M)
    if m:
        data["cr"] = eval_cr(m[1])
        data["xp"] = num(m[2])
        data["proficiency"] = num(m[3])
    text = join(body)
    attacks = []
    one = re.sub(r"\n(?!\*\*|###)", " ", text)
    for m in re.finditer(
            r"\*\*([^*]+?)\.\*\* (Melee or Ranged|Melee|Ranged) Attack Roll: ([+−-] ?\d+)(.*)", one):
        rest = m[4]
        attack = {"name": m[1], "kind": m[2].lower(), "bonus": num(m[3]),
                  "damage": parse_damage(rest.split("Hit:")[-1])}
        r = re.search(r"reach (\d+)", rest)
        if r:
            attack["reach"] = int(r[1])
        r = re.search(r"range (\d+)(?:/(\d+))?", rest)
        if r:
            attack["range"] = [int(r[1]), int(r[2] or r[1])]
        attacks.append(attack)
    data["attacks"] = attacks
    saves = []
    for m in re.finditer(r"\*\*([^*]+?)\.\*\* ([A-Z][a-z]+) Saving Throw: DC (\d+)(.*)", one):
        fail = re.split(r"Failure[^:]*:", m[4])
        saves.append({"name": m[1], "ability": m[2][:3].lower(), "dc": int(m[3]),
                      "damage": parse_damage(fail[1].split("Success:")[0]) if len(fail) > 1 else [],
                      "half_on_save": "Half damage" in m[4]})
    if saves:
        data["save_actions"] = saves
    data["kind"] = kind
    cr = {0.125: "1/8", 0.25: "1/4", 0.5: "1/2"}.get(data.get("cr"), data.get("cr"))
    hits = ", ".join(f"{a['name']} {a['bonus']:+d}" for a in attacks[:3])
    summary = f"{kind}. CR {cr}, AC {data['ac']}, HP {data['hp']}." + (f" Attacks: {hits}." if hits else "")
    return page(title, "monster", summary, text, data)


def eval_cr(text):
    a, _, b = text.partition("/")
    return int(a) / int(b) if b else int(a)


# --- spells, items, rules ---------------------------------------------------

def spell(title, lines):
    raw = [ln for ln in lines if ln["text"]]
    kind = raw[0]["text"]
    rest = raw[1:]
    while rest and not rest[0]["text"].startswith("Casting Time"):
        kind += " " + rest.pop(0)["text"]
    if not rest:
        return None
    data = {"kind": kind}
    m = re.match(r"Level (\d) (\w+)|(\w+) Cantrip", kind)
    data["level"] = int(m[1]) if m and m[1] else 0
    data["school"] = (m[2] or m[3]).lower() if m else ""
    m = re.search(r"\((.+)\)", kind)
    data["classes"] = [c.strip() for c in m[1].split(",")] if m else []
    fields, body, current = {}, [], None
    for ln in rest:
        m = re.match(r"(Casting Time|Range|Components?|Duration): ?(.*)", ln["text"])
        if m and not body:
            current = m[1].lower().replace(" ", "_")
            fields[current] = m[2]
        elif not body and "Gill" in ln["font"] and current:
            fields[current] += " " + ln["text"]
        else:
            body.append(ln)
    data.update(fields)
    text = join(body)
    flat = " ".join(text.split())
    m = re.search(r"(Strength|Dexterity|Constitution|Intelligence|Wisdom|Charisma) saving throw", flat)
    if m:
        data["save"] = m[1][:3].lower()
    if re.search(r"spell attack", flat):
        data["attack"] = "ranged" if "ranged spell attack" in flat else "melee"
    dmg = [{"dice": d.replace(" ", ""), "type": t.lower()} for d, t in
           re.findall(r"(\d+d\d+(?: ?\+ ?\d+)?) ([A-Z][a-z]+) damage", flat.split("Using a Higher")[0])]
    if dmg:
        data["damage"] = dmg[:1] if " or " in flat[:0] else dmg
        if re.search(r"half as much damage", flat):
            data["half_on_save"] = True
    m = re.search(r"(?:regains?|restore)[^.]*?equal to (\d+d\d+) plus your spellcasting ability modifier", flat)
    if m:
        data["heal"] = m[1]
    m = re.search(r"The (?:healing|damage) increases by (\d+d\d+) for each spell slot level above \d\.", flat)
    if m:
        data["higher"] = m[1]
    if title == "Sleep":
        data["condition"] = "incapacitated"
    head = "\n".join(f"{k.replace('_', ' ').title()}: {v}" for k, v in fields.items())
    level = f"Level {data['level']}" if data["level"] else "Cantrip"
    return page(title, "spell", f"{level} {data['school']} spell. " + first_sentences(text, 160),
                f"{kind}\n{head}\n\n{text}", data)


def weapons(lines):
    out = []
    for row in table_rows("\n".join(ln["text"] for ln in lines)):
        m = re.fullmatch(r"(\d+(?:d\d+)?) (Bludgeoning|Piercing|Slashing)", row[1]) if len(row) > 3 else None
        if not m:
            continue
        cells = " | ".join(row[2:])
        t = re.fullmatch(r"(.*?) ?\|? ?(Cleave|Graze|Nick|Push|Sap|Slow|Topple|Vex) \| (.*?) \| (.*)", cells)
        props = t[1].strip(" |,") if t else cells
        r = re.search(r"Range (\d+)/(\d+)", props)
        data = {"damage": [{"dice": m[1], "type": m[2].lower()}], "properties": props,
                "mastery": t[2] if t else "", "weight": t[3] if t else "", "cost": t[4] if t else ""}
        if r:
            data["range"] = [int(r[1]), int(r[2])]
        text = f"Damage: {row[1]}\nProperties: {props}\nMastery: {data['mastery']}\nCost: {data['cost']}, {data['weight']}"
        out.append(page(row[0], "weapon", f"Weapon, {row[1]}. {props}. Mastery: {data['mastery']}.", text, data))
    return out


def magic_item(title, lines):
    kind = []
    body = list(lines)
    while body and "Italic" in body[0]["font"]:
        kind.append(body.pop(0)["text"])
    if not kind or not body:
        return None
    kind = " ".join(kind)
    m = re.search(r"(Common|Uncommon|Rare|Very Rare|Legendary|Artifact|Rarity Varies)", kind)
    data = {"kind": kind, "rarity": m[1].lower() if m else "", "attunement": "Attunement" in kind}
    text = join(body)
    return page(title, "magic-item", f"{kind}. " + first_sentences(text, 160), text, data)


def rule(title, lines, kind="rule"):
    text = join(lines)
    return page(title, kind, first_sentences(text), text, {})


def page(title, kind, summary, text, data):
    title = " ".join(title.replace("’", "'").replace("|", " ").replace(" …", "").split())
    return {"slug": slug(title), "title": title, "type": kind,
            "summary": summary.strip() or title, "text": text, "data": data}


def table_rows(text):
    return [[c.strip() for c in r.split("|")] for r in text.split("\n") if "|" in r]


# --- main -------------------------------------------------------------------

def main():
    with pdfplumber.open(sys.argv[1]) as pdf:
        count = len(pdf.pages)
    with Pool() as pool:
        jobs = [(sys.argv[1], n) for n in range(5, count + 1)]
        pages = dict(pool.imap_unordered(read_page, jobs, chunksize=24))
    pages = dict(sorted(pages.items()))
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)

    chapters, current = {}, None
    for lines in pages.values():
        for ln in lines:
            if is_heading(ln) and ln["size"] > 22:
                current = ln["text"].lower()
                chapters.setdefault(current, [])
            if current:
                chapters[current].append(ln)
    if "--chapters" in sys.argv:
        print({k: len(v) for k, v in chapters.items()})
        return
    chapters["character creation"] = chapters.pop("character") + chapters.pop("creation")

    def chapter(name):
        return chapters[name]

    result = {}
    result["monsters"] = [monster(t, ls) for name in ("monsters a–z", "animals")
                          for t, ls in split(chapter(name), 15)]
    result["spells"] = [spell(t, ls) for t, ls in split(chapter("spells"), 12)]
    result["magic-items"] = [magic_item(t, ls) for t, ls in split(chapter("magic items"), 12)]
    result["glossary"] = [rule(t, ls) for t, ls in split(chapter("rules glossary"), 12)]
    rules = []
    for name in ("playing the game", "character creation", "equipment", "gameplay toolbox",
                 "monsters"):
        rules += [rule(t, ls) for t, ls in sections(chapter(name))]
    for name in ("spells", "magic items"):
        rules += [rule(t, ls) for t, ls in sections(chapter(name))
                  if not t.startswith(("Spell Descriptions", "Magic Items A–Z"))]
    result["rules"] = rules
    classes = [rule(t, ls, "class") for t, ls in sections(chapter("classes"))]
    result["classes"] = classes
    result["weapons"] = weapons(chapter("equipment"))
    result["origins"] = ([rule(t, ls, "origin") for t, ls in split(chapter("character origins"), 12)
                          if t.strip() in ORIGINS]
                         + [rule(t, ls, "feat") for t, ls in split(chapter("feats"), 12)])

    # Page IDs are file names, so they must differ across folders. Monsters and spells come first and keep
    # the plain name; the shield that is not a spell becomes shield-weapon or the like.
    order = ["monsters", "spells", "weapons", "magic-items", "rules", "classes", "origins", "glossary"]
    seen = set()
    for name in order:
        items = result[name]
        dropped = sum(i is None for i in items)
        items = [i for i in items if i]
        for i in items:
            base = i["slug"]
            if base in seen:
                i["slug"] = f"{base}-{i['type']}"
            n = 2
            while i["slug"] in seen:
                i["slug"] = f"{base}-{i['type']}-{n}"
                n += 1
            seen.add(i["slug"])
        shutil.rmtree(out / name, ignore_errors=True)
        (out / name).mkdir(parents=True)
        for i in items:
            (out / name / f"{i['slug']}.md").write_text(markdown(i))
        print(f"{name}: {len(items)} pages, {dropped} fragments skipped")


def markdown(item):
    """A page as crates/core/src/content.rs reads it."""
    def dump(value, flow):
        return yaml.safe_dump(value, sort_keys=False, allow_unicode=True, width=1000, default_flow_style=flow)
    head = dump({k: item[k] for k in ("title", "type", "summary")}, False)
    text = f"---\n{head}---\n{item['text'].strip()}\n"
    # None writes simple values line by line and the innermost groups inline.
    return text + (f"\n```yaml stats\n{dump(item['data'], None)}```\n" if item["data"] else "")


def sections(lines):
    """Split a chapter at its 18pt headings, and long parts again at 14–15pt."""
    out = []
    for title, part in split_keep(lines, 17, 19):
        size = sum(len(ln["text"]) for ln in part)
        if size < 5000 or title.startswith("Parts of"):
            out.append((title, part))
            continue
        subs = split_keep(part, 13.4, 15.6)
        if len(subs) == 1:
            subs = split_keep(part, 11.5, 12.6)
        for sub, ls in subs:
            if sum(len(ln["text"]) for ln in ls) > 8000 and title in ("Traps", "Adventuring Gear"):
                out += split_keep(ls, 11.5, 12.6)
            else:
                out.append((f"{title}: {sub}" if sub != title else title, ls))
    return [(t, ls) for t, ls in out if t != "Overview" and sum(len(ln["text"]) for ln in ls) > 40]


def split_keep(lines, lo, hi):
    parts = [["", []]]
    for ln in lines:
        if is_heading(ln) and ln["size"] > 22:
            continue
        elif is_heading(ln) and lo <= ln["size"] <= hi:
            if parts[-1][1] or not parts[-1][0]:
                parts.append([ln["text"], []])
            else:
                parts[-1][0] += " " + ln["text"]
        else:
            parts[-1][1].append(ln)
    parts = [p for p in parts if p[1]]
    if parts and not parts[0][0]:
        parts[0][0] = "Overview"
    return [tuple(p) for p in parts]


if __name__ == "__main__":
    main()
