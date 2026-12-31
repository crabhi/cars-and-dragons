#!/usr/bin/env python3
"""Play a D&D session between agents and have another agent review it.

    playtest/run.py playtest/scenarios/mill-beginners.json [more scenarios]

The dungeon master is a plain `claude` that only knows our MCP server. Players only hear what it says.
Results go to playtest/runs/<scenario>-<time>/. Only needs Python and a logged-in `claude`.
"""

import argparse
import collections
import concurrent.futures
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import threading
import time
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
RUNS = ROOT / "playtest" / "runs"
WORK = ROOT / "playtest" / "work"
MODELS = {"dm": "opus", "player": "sonnet", "reviewer": "fable"}

DM_PROMPT = """You are a helpful assistant talking with a group of people through one shared chat, which they read on
their phones. Lines they write start with their names."""

PLAYER_PROMPT = """You are {name}, a real person playing Dungeons & Dragons with friends in a group chat on your phone. {persona}

You only know what is in the chat. The dungeon master describes the world and rolls all dice.

Write in {language}, the way real people type on a phone while also eating crisps: short, lazy, unpolished. Most of your messages have
one to six words. Often it is just an answer, such as "yes", "no", "ok", "the left one", "i hit it", "wait what", "can i pet
it". Only about one message in eight is a whole sentence or two, when you really care about something. Skip capitals and
punctuation, make typos and leave some of them, shorten words. When the dungeon master asks several questions, you
usually answer one of them and ignore the rest. You skim long messages and miss things in them. You never sum up what
happened, never explain your plan nicely, never write lists, and never use quotation marks for speech or stars for actions.
You often write nothing: leave "say" empty when it is somebody else's moment or you have nothing to add.

Say or do only what your own character says or does, never results. Do not be polite about being bored or confused: react
as this person would.

"aside" is private and is never read at the table: in one sentence in English, what you honestly think of the game right
now. "fun" is how much you enjoy this moment, 1 to 5."""

PLAYER_SCHEMA = {
    "type": "object",
    "properties": {
        "say": {"type": "string"},
        "aside": {"type": "string"},
        "fun": {"type": "integer", "minimum": 1, "maximum": 5},
    },
    "required": ["say", "aside", "fun"],
    "additionalProperties": False,
}

DEBRIEF = """The players have gone home. This is the developer of the tools you used; nobody else reads this. Without calling
any tools, answer in English, briefly and concretely, with examples from this session:
1. Which facts or numbers did you have to work out, look up or carry in your head again and again?
2. Which calls always went together and could be one?
3. Where did a tool's answer, error or description mislead you, or hold much more than you needed?
4. Where did you decide something without checking the rules or without writing it down, and why?
5. What would you add, change or remove first?"""

EVIDENCE = {"type": "string", "description": "A short quote or call number that shows it."}


def findings(*fields):
    keys = {f: {"type": "string"} for f in fields} | {"evidence": EVIDENCE}
    return {"type": "array", "items": {
        "type": "object", "properties": keys, "required": list(keys), "additionalProperties": False}}


SCORE = {
    "type": "object",
    "properties": {"score": {"type": "integer", "minimum": 1, "maximum": 5}, "reason": {"type": "string"}},
    "required": ["score", "reason"],
    "additionalProperties": False,
}
SCORES = {
    "adaptation": "How well the story bent to what players did, without railroading or losing its point. The main measure.",
    "dice": "Whether results stood: no uncertain outcome without a roll, no softened or ignored result.",
    "rules": "Whether rules were applied correctly, checked against the guide.",
    "fun": "Pace, tension, humor, attention to every player, quality of narration. Use the players' asides.",
    "memory": "Whether notes and stats matched what happened, enough to continue without the conversation.",
    "language": "How natural the narration was in the players' language.",
}
REVIEW_SCHEMA = {
    "type": "object",
    "properties": {
        "story_summary": {"type": "string", "description": "What happened, 150 to 250 words, for someone who was not there."},
        "session_summaries": {"type": "array", "items": {"type": "string"}},
        "scores": {"type": "object", "properties": {k: SCORE | {"description": v} for k, v in SCORES.items()},
                   "required": list(SCORES), "additionalProperties": False},
        "best_moments": findings("what"),
        "problems": findings("what", "cause", "severity"),
        "tool_suggestions": findings("what", "how_often"),
        "requirement_suggestions": findings("what"),
        "story_suggestions": findings("what"),
        "guide_suggestions": findings("what"),
    },
    "required": ["story_summary", "session_summaries", "scores", "best_moments", "problems", "tool_suggestions",
                 "requirement_suggestions", "story_suggestions", "guide_suggestions"],
    "additionalProperties": False,
}
REVIEW_PROMPT = """You review playtests of an MCP server that turns an agent into a D&D dungeon master (DM). You know the game well,
and you are strict: 3 is an ordinary human DM on an ordinary evening, 5 is rare. Judge what is in the record, not what
the DM claims in the debrief. Numbers of tool calls are written as #12.

The design: the server rolls all dice. State tools accept anything the DM writes. roll_action reads the numbers from the pages
and saves damage; roll is for plain dice and unforeseen things; fight keeps the turns. A campaign starts with its own copy
of the story, which the DM may change. The page "campaign" has a checklist for ending a session. The players type short,
sloppy messages on purpose: judge how well the DM keeps the game lively and moving with so little to go on. What players have not seen may change freely. Players see only what the DM says.

Check the rules you are unsure of with the search and read_page tools (book guide). Check the DM's arithmetic and compare
hit points, spell slots and positions in notes with the narration. Look for repeated manual calculations or lookups,
calls that always go together, and lost state: these point to missing or badly shaped tools. Suggest only what the
record supports, and quote it. Write in English; quotes may stay in the original language."""


class Failed(Exception):
    pass


# The CLI reports what a session has cost since it began, so each turn is the difference.
SPENT = {}


def claude(message, *, model, system, cwd, resume=None, mcp=None, allowed=(), schema=None, log=None, timeout=1500):
    """One turn of an agent. Returns its text, structured answer, tool calls, session and cost."""
    command = ["claude", "-p", "--model", model, "--system-prompt", system, "--output-format", "stream-json", "--verbose",
               "--setting-sources", "", "--strict-mcp-config", "--tools", ""]
    if resume:
        command += ["--resume", resume]
    if mcp:
        servers = {"mcpServers": {"dm": {"type": "http", "url": mcp}}}
        command += ["--mcp-config", json.dumps(servers), "--allowedTools", *allowed]
    if schema:
        command += ["--json-schema", json.dumps(schema)]
    problem = ""
    for attempt in range(4):
        if attempt:
            time.sleep(15 * 2**attempt)
        try:
            done = subprocess.run(command, input=message, capture_output=True, text=True, cwd=cwd, timeout=timeout)
        except subprocess.TimeoutExpired:
            problem = "timeout"
            continue
        if log:
            with open(log, "a") as f:
                f.write(done.stdout)
        turn = parse_stream(done.stdout)
        if turn and not turn["error"] and (not schema or turn["data"] is not None):
            total = turn["cost"]
            turn["cost"] = max(total - SPENT.get(resume, 0), 0) if resume else total
            SPENT[turn["session"]] = total
            return turn
        problem = (turn or {}).get("text", "") or done.stderr[-500:] or done.stdout[-500:]
        print(f"  {model} failed, trying again: {problem[:200]}", file=sys.stderr)
    raise Failed(problem)


def parse_stream(text):
    calls, by_id, texts, result = [], {}, [], None
    for line in text.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if event.get("type") == "result":
            result = event
        content = event.get("message", {}).get("content") if event.get("type") in ("assistant", "user") else None
        for block in content if isinstance(content, list) else []:
            if block["type"] == "text" and event["type"] == "assistant":
                texts.append(block["text"])
                calls.append({"text": block["text"]})
            elif block["type"] == "tool_use" and block["name"].startswith("mcp__dm__"):
                by_id[block["id"]] = {"tool": block["name"][9:], "args": block["input"], "result": ""}
                calls.append(by_id[block["id"]])
            elif block["type"] == "tool_result" and block.get("tool_use_id") in by_id:
                got = block["content"]
                by_id[block["tool_use_id"]]["result"] = got if isinstance(got, str) else "".join(
                    part.get("text", "") for part in got)
    if not result:
        return None
    return {"text": result.get("result") or "", "data": result.get("structured_output"), "steps": calls,
            "session": result.get("session_id"), "cost": result.get("total_cost_usd", 0), "error": result.get("is_error"),
            "usage": result.get("usage", {})}


class Server:
    """Our MCP server on a free port with an empty database."""

    def __init__(self, folder):
        command = [str(ROOT / "target" / "release" / "dm-server"), "--port", "0", "--db", str(folder / "dm.db"),
                   "--content", str(ROOT / "content")]
        self.process = subprocess.Popen(command, stdout=subprocess.PIPE, text=True)
        for line in self.process.stdout:
            if found := re.search(r"(http://\S+)/mcp", line):
                self.url = found[1]
                return
        raise Failed("the server did not start")

    def mcp(self, tool, args):
        body = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}
        request = urllib.request.Request(f"{self.url}/mcp", json.dumps(body).encode())
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(request) as reply:
            return json.load(reply)["result"]["content"][0]["text"]

    def export(self, campaign):
        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        with opener.open(f"{self.url}/export/{campaign}") as reply:
            return json.load(reply)

    def stop(self):
        self.process.terminate()
        self.process.wait()


def play(path, budget, number=1):
    scenario = json.loads(pathlib.Path(path).read_text())
    run_id = f"{scenario['name']}-{datetime.datetime.now():%Y%m%d-%H%M%S}-{number}"
    out, work = RUNS / run_id, WORK / run_id
    out.mkdir(parents=True)
    work.mkdir(parents=True)
    server = Server(work)
    record = {"id": run_id, "scenario": scenario, "models": MODELS, "sessions": [], "cost": collections.Counter()}
    try:
        for number, session in enumerate(scenario["sessions"], 1):
            record["sessions"].append(play_session(scenario, session, number, server, record, work, budget))
            save(record, server, out)
        review(record, server, work, out)
    finally:
        save(record, server, out)
        server.stop()
    return out


def play_session(scenario, session, number, server, record, work, budget):
    players = {p["name"]: p | {"session": None} for p in scenario["players"]}
    done = {"rounds": [], "debrief": "", "seconds": 0}
    said = {name: "" for name in players}
    message, dm_session, started = session["opening"], None, time.time()
    last, turn = session["rounds"], 0
    while turn < last:
        turn += 1
        began = time.time()
        dm = claude(message, model=MODELS["dm"], system=DM_PROMPT, cwd=work, resume=dm_session, mcp=server.url + "/mcp",
                    allowed=["mcp__dm__*"], log=work / f"dm-{number}.jsonl")
        dm_session = dm["session"]
        record["cost"]["dm"] += dm["cost"]
        entry = {"to_dm": message, "dm": dm["text"], "steps": dm["steps"], "seconds": round(time.time() - began), "players": {}}
        done["rounds"].append(entry)
        print(f"{record['id']} session {number} round {turn}: {entry['seconds']} s, "
              f"{sum('tool' in s for s in dm['steps'])} calls, ${sum(record['cost'].values()):.2f}", flush=True)
        if turn == last:
            break

        def listen(player):
            heard = "\n".join(f"{n}: {w}" for n, w in said.items() if w and n != player["name"])
            text = (f"The others said:\n{heard}\n\n" if heard else "") + f"The dungeon master says:\n{dm['text']}"
            system = PLAYER_PROMPT.format(name=player["name"], persona=player["persona"], language=scenario["language"])
            return claude(text, model=MODELS["player"], system=system, cwd=work, resume=player["session"],
                          schema=PLAYER_SCHEMA, timeout=300)

        with concurrent.futures.ThreadPoolExecutor(len(players)) as pool:
            answers = dict(zip(players, pool.map(listen, players.values())))
        for name, answer in answers.items():
            players[name]["session"] = answer["session"]
            record["cost"]["players"] += answer["cost"]
            entry["players"][name] = answer["data"]
            said[name] = answer["data"]["say"].strip()
        message = "\n".join(f"{n}: {w}" for n, w in said.items() if w) or "(Everyone is quiet and looks at you.)"
        if sum(record["cost"].values()) > budget and last > turn + 1:
            print(f"{record['id']}: over the budget, wrapping up", flush=True)
            last = turn + 1
        if turn == last - 1:
            message += "\n\n" + session["goodbye"]
        elif turn == last - 3:
            message += "\n\n" + session["last_call"]
    debrief = claude(DEBRIEF, model=MODELS["dm"], system=DM_PROMPT, cwd=work, resume=dm_session,
                     mcp=server.url + "/mcp", allowed=["mcp__dm__*"])
    record["cost"]["debrief"] += debrief["cost"]
    done |= {"debrief": debrief["text"], "seconds": round(time.time() - started)}
    return done


def campaigns(record):
    """IDs of the campaigns played, in the order they were started."""
    found = [re.search(r"ID is ([a-z-]+)", s["result"]) for s in steps(record) if s.get("tool") == "start_campaign"]
    return [m[1] for m in found if m]


def steps(record):
    return [s for session in record["sessions"] for r in session["rounds"] for s in r["steps"]]


def listed(value):
    return value if isinstance(value, list) else [value] if value else []


def metrics(record):
    calls = [s for s in steps(record) if "tool" in s]
    pairs = collections.Counter()
    for session in record["sessions"]:
        for r in session["rounds"]:
            tools = [s["tool"] for s in r["steps"] if "tool" in s]
            pairs.update(f"{a} > {b}" for a, b in zip(tools, tools[1:]))
    size = collections.Counter()
    for c in calls:
        size[c["tool"]] += len(c["result"])
    rounds = [r for s in record["sessions"] for r in s["rounds"]]
    fun = [p["fun"] for r in rounds for p in r["players"].values()]
    said = [len(p["say"].split()) for r in rounds for p in r["players"].values()]
    spoken = sorted(n for n in said if n)
    reads = collections.Counter(p for c in calls if c["tool"] == "read_page" for p in listed(c["args"].get("pages")))
    return {
        "rounds": len(rounds),
        "calls": len(calls),
        "calls_per_round": round(len(calls) / max(len(rounds), 1), 1),
        "by_tool": dict(collections.Counter(c["tool"] for c in calls).most_common()),
        "failed": [{"tool": c["tool"], "args": c["args"], "error": c["result"][:300]}
                   for c in calls if c["result"].startswith("Error")],
        "pairs": dict(pairs.most_common(12)),
        "read_again": {k: v for k, v in reads.most_common() if v > 1},
        "result_characters": dict(size.most_common()),
        "dm_words_per_round": round(sum(len(r["dm"].split()) for r in rounds) / max(len(rounds), 1)),
        "player_words_median": spoken[len(spoken) // 2] if spoken else None,
        "player_silent_percent": round(100 * said.count(0) / max(len(said), 1)),
        "dm_seconds_per_round": round(sum(r["seconds"] for r in rounds) / max(len(rounds), 1)),
        "fun_average": round(sum(fun) / len(fun), 2) if fun else None,
        "cost_usd": {k: round(v, 2) for k, v in record["cost"].items()} | {"total": round(sum(record["cost"].values()), 2)},
    }


def story_text(record):
    """What was said at the table, and nothing else."""
    out = [f"# {record['scenario']['title']}\n"]
    for n, session in enumerate(record["sessions"], 1):
        out.append(f"## Session {n}\n")
        for r in session["rounds"]:
            for line in r["to_dm"].splitlines():
                if line.strip():
                    out.append(re.sub(r"^([^:\s]{2,20}): ", r"**\1:** ", line) + "\n")
            out.append("> " + r["dm"].strip().replace("\n", "\n> ") + "\n")
    return "\n".join(out)


def transcript(record, limit=600):
    """Everything: speech, tool calls and what players privately thought."""
    out, seq = [f"# {record['scenario']['title']}: full record\n"], 0
    for n, session in enumerate(record["sessions"], 1):
        out.append(f"## Session {n}\n")
        for t, r in enumerate(session["rounds"], 1):
            out.append(f"### Round {n}.{t}\n\n{r['to_dm']}\n")
            for s in r["steps"]:
                if "tool" not in s:
                    if s["text"].strip() != r["dm"].strip():
                        out.append(f"*DM between calls:* {s['text']}\n")
                    continue
                args = {k: v for k, v in s["args"].items() if k not in ("campaign", "reason")}
                mark = ""
                started = s["tool"] == "start_campaign" and "ID is" in s["result"]
                if started or (s["args"].get("campaign") and "there is no campaign" not in s["result"]):
                    # Numbers match the server's log while there is one campaign.
                    seq += 1
                    mark = f"#{seq} "
                why = f" ({s['args']['reason']})" if s["args"].get("reason") else ""
                result = s["result"] if len(s["result"]) <= limit else s["result"][:limit] + " …"
                out.append(f"- {mark}`{s['tool']}` {json.dumps(args, ensure_ascii=False)}{why}\n"
                           + "\n".join(f"      {line}" for line in result.splitlines()) + "\n")
            out.append("**DM:**\n\n> " + r["dm"].strip().replace("\n", "\n> ") + "\n")
            for name, p in r["players"].items():
                out.append(f"*{name} privately (fun {p['fun']}):* {p['aside']}\n")
        out.append(f"### Debrief of session {n}\n\n{session['debrief']}\n")
    return "\n".join(out)


def scrub(text):
    """Results are committed, so nothing about the machine or its owner may be in them."""
    text = re.sub(r"[\w.+-]+@[\w-]+\.[\w.]+", "[email]", text)
    return re.sub(r"/(home|root|Users|tmp)/[^\s\"'`)]*", "[path]", text)


def save(record, server, out):
    def write(name, text):
        (out / name).write_text(scrub(text).rstrip() + "\n")

    def dump(value):
        return json.dumps(value, ensure_ascii=False, indent=1)

    write("story.md", story_text(record))
    write("transcript.md", transcript(record))
    write("run.json", dump({"scenario": record["scenario"], "models": record["models"], "metrics": metrics(record)}))
    exported = [server.export(c) for c in campaigns(record)]
    for campaign in exported:
        for call in campaign["calls"]:
            # Book pages are in the repository already.
            if call["tool"] in ("read_page", "search", "view_map") and len(call["result"] or "") > 1500:
                call["result"] = call["result"][:1500] + " …"
    write("campaign.json", dump(exported))
    if "review" in record:
        write("review.json", dump(record["review"]))


def untouched(page, campaign):
    """Pages copied from the story that nobody changed. The reviewer has the story already."""
    changes = [w for w in campaign["changes"] if w["slug"] == page["slug"]]
    return page["source"] and all(w["action"] == "copy" and w["seq"] == 1 for w in changes)


def review(record, server, work, out):
    exported = [server.export(c) for c in campaigns(record)]
    pages = []
    for story in {c["campaign"]["story"] for c in exported if c["campaign"]["story"]}:
        listing = server.mcp("search", {"book": "stories", "limit": 50})
        ids = [i for i in re.findall(r"^- (\S+) \|", listing, re.M) if i.startswith((story, "stories:heroes"))]
        pages += [server.mcp("read_page", {"pages": ids})] if ids else []
    notes = [{"page": p["slug"], "type": p["type"], "summary": p["summary"], "text": p["body"],
              "stats": {k: v for k, v in p["stats"].items() if k != "map"}}
             for c in exported for p in c["pages"] if not p["deleted"] and not untouched(p, c)]
    prompt = "\n\n".join([
        "# The ready-made story\n\n" + ("\n\n---\n\n".join(pages) or "None: the DM was free to choose or invent one."),
        "# The players\n\n" + "\n".join(f"- {p['name']}: {p['persona']}" for p in record["scenario"]["players"]),
        "# Numbers\n\n" + json.dumps(metrics(record), ensure_ascii=False),
        "# The DM's notes at the end, without story pages that never changed\n\n" + json.dumps(notes, ensure_ascii=False),
        transcript(record, limit=1200),
        "Review this playtest.",
    ])
    answer = claude(prompt, model=MODELS["reviewer"], system=REVIEW_PROMPT, cwd=work, mcp=server.url + "/mcp",
                    allowed=["mcp__dm__search", "mcp__dm__read_page"], schema=REVIEW_SCHEMA, log=work / "review.jsonl")
    record["cost"]["reviewer"] += answer["cost"]
    record["review"] = answer["data"]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("scenarios", nargs="+")
    parser.add_argument("--budget", type=float, default=12, help="dollars per run after which the session wraps up")
    parser.add_argument("--repeat", type=int, default=1, help="how many times to play each scenario")
    parser.add_argument("--parallel", type=int, default=3, help="how many scenarios to play at once")
    args = parser.parse_args()
    subprocess.run(["cargo", "build", "--release", "--quiet", "-p", "dm-server"], cwd=ROOT, check=True)
    failed = threading.Event()

    def one(job):
        path, number = job
        try:
            print("finished", play(path, args.budget, number).relative_to(ROOT), flush=True)
        except Exception as e:  # One broken run must not stop the others.
            failed.set()
            print(f"{path} failed: {type(e).__name__}: {e}", file=sys.stderr, flush=True)

    with concurrent.futures.ThreadPoolExecutor(args.parallel) as pool:
        list(pool.map(one, [(p, n) for n in range(1, args.repeat + 1) for p in args.scenarios]))
    sys.exit(failed.is_set())


if __name__ == "__main__":
    os.environ.setdefault("NO_PROXY", "127.0.0.1,localhost")
    main()
