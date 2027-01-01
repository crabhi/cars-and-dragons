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
import queue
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

DM_VOICE_PROMPT = """You are a helpful assistant talking with a group of people by voice. What they say reaches you through speech
recognition, and everything you write is read aloud to them. {lines}"""

VOICE_LINES = {
    False: "Lines they say start with their names.",
    True: "They share one microphone, so you cannot see who is speaking.",
}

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

# Replaces how people type with how they talk.
PLAYER_VOICE = """You do not type: you talk, and speech recognition turns it into text. Write exactly what comes out of it, in {language}: no
punctuation, no capitals, sometimes a filler word or a false start. In about one message in four, one word is wrong because
it was misheard as another real word that sounds similar, most often a name or a game word. Never correct or mention it.

"""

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

HELPERS = "If you used background agents: what did they save the players, and where did they cause trouble or come too late?"

DEBRIEF = """The players have gone home. This is the developer of the tools you used; nobody else reads this. Without calling
any tools, answer in English, briefly and concretely, with examples from this session:
1. Which facts or numbers did you have to work out, look up or carry in your head again and again?
2. Which calls always went together and could be one?
3. Where did a tool's answer, error or description mislead you, or hold much more than you needed?
4. Where did you decide something without checking the rules or without writing it down, and why?
5. What would you add, change or remove first?
6. """ + HELPERS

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
        "acted_for_players": findings("what"),
        "background_agents": findings("what", "effect"),
        "tool_suggestions": findings("what", "how_often"),
        "requirement_suggestions": findings("what"),
        "story_suggestions": findings("what"),
        "guide_suggestions": findings("what"),
    },
    "required": ["story_summary", "session_summaries", "scores", "best_moments", "problems", "acted_for_players", "background_agents", "tool_suggestions",
                 "requirement_suggestions", "story_suggestions", "guide_suggestions"],
    "additionalProperties": False,
}
REVIEW_PROMPT = """You review playtests of an MCP server that turns an agent into a D&D dungeon master (DM). You know the game well,
and you are strict: 3 is an ordinary human DM on an ordinary evening, 5 is rare. Judge what is in the record, not what
the DM claims in the debrief. Numbers of tool calls are written as #12.

The design: the server rolls all dice. State tools accept anything the DM writes. roll_action reads the numbers from the pages
and saves damage; roll is for plain dice and unforeseen things; fight keeps the turns. A campaign starts with its own copy
of the story, which the DM may change. What happened is saved once with save_event and shows on the pages of everyone
involved; the "now" of a page says how things are and is replaced; numbers belong in stats and never in summaries. Story
maps are for reference; creatures stand only on live maps. The DM is told to answer in about 80 plain words, longer for
openings and reveals, with one question at the end, and never to act for a player who has not said so. It is also told to speak before
it calls tools and to save its notes after speaking, or after a roll only in a later turn. That is right; say if a note got
lost that way, if players missed part of what happened, or if it told the same thing twice. The DM may start background
agents, whose calls are marked with their name: say in "background_agents" what they were good for, and quote every place
where the DM relied on a note that was not saved yet, or two of them changed the same page. The page "campaign" has a checklist for ending a session. The players type short,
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


class Dm:
    """The dungeon master for one session: a `claude` that keeps running, so that its background agents can work
    while players talk. Everything it writes is said at the table."""

    def __init__(self, system, url, cwd, log):
        servers = {"mcpServers": {"dm": {"type": "http", "url": url}}}
        self.command = ["claude", "-p", "--model", MODELS["dm"], "--system-prompt", system, "--input-format", "stream-json",
                        "--output-format", "stream-json", "--verbose", "--replay-user-messages", "--setting-sources", "",
                        "--strict-mcp-config", "--tools", "Agent", "--mcp-config", json.dumps(servers),
                        "--allowedTools", "mcp__dm__*", "Agent"]
        self.cwd, self.log = cwd, log
        self.session, self.spent = None, 0
        self.helpers = {}  # by the ID of the call that started them
        self.running = {}  # task ID to that ID
        self.weights = collections.Counter()
        self.start()

    def start(self):
        command = self.command + (["--resume", self.session] if self.session else [])
        self.process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                        text=True, cwd=self.cwd)
        self.events = queue.Queue()
        self.cost_before = self.spent
        self.running.clear()
        threading.Thread(target=self.read, args=(self.process, self.events), daemon=True).start()

    def read(self, process, events):
        with open(self.log, "a") as f:
            for line in process.stdout:
                f.write(line)
                try:
                    events.put((time.time(), json.loads(line)))
                except ValueError:
                    pass
        events.put((time.time(), None))

    def say(self, message, timeout=1200):
        """Send a message and wait for the answer to it. What was said before without being asked comes in "before"."""
        for attempt in range(4):
            if attempt:
                time.sleep(15 * 2**attempt)
                self.stop()
                self.start()
            turn = self.once(message, timeout)
            if turn:
                return turn
            print("  the dungeon master failed, trying again", file=sys.stderr)
        raise Failed("the dungeon master does not answer")

    def once(self, message, timeout):
        turn = {"steps": [], "before": "", "first_words": None, "spoken": [], "cost": 0}
        texts, sent, heard = [], time.time(), False
        # What came in while the players were talking.
        while not self.events.empty():
            self.take(self.events.get(), turn, texts)
        try:
            self.process.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": message}}) + "\n")
            self.process.stdin.flush()
            while True:
                at, event = self.events.get(timeout=max(sent + timeout - time.time(), 1))
                if event is None:
                    return None
                if event.get("type") == "user" and event.get("isReplay") and event["message"]["content"] == message:
                    heard, turn["before"], texts = True, "\n\n".join(texts), []
                    continue
                said = len(texts)
                done = self.take((at, event), turn, texts)
                if heard and len(texts) > said and turn["first_words"] is None:
                    turn["first_words"] = round(at - sent, 1)
                if heard and len(texts) > said:
                    turn["spoken"] += [[round(at - sent, 1), len(t.split())] for t in texts[said:]]
                if done and heard:
                    if event.get("is_error"):
                        return None
                    turn |= {"text": "\n\n".join(texts), "seconds": round(at - sent, 1)}
                    return turn
        except (queue.Empty, OSError):
            return None

    def take(self, item, turn, texts):
        """Sort one event. True if it ends a turn."""
        at, event = item
        if event is None:
            return False
        kind, parent = event.get("type"), event.get("parent_tool_use_id")
        self.session = event.get("session_id") or self.session
        if kind == "result":
            total = self.cost_before + event.get("total_cost_usd", 0)
            turn["cost"] += max(total - self.spent, 0)
            self.spent = max(total, self.spent)
            return True
        if kind == "system":
            self.follow(at, event)
        if kind not in ("assistant", "user"):
            return False
        usage = event["message"].get("usage") or {}
        self.weights[parent or ""] += (usage.get("input_tokens", 0) + 2 * usage.get("cache_creation_input_tokens", 0)
                                       + usage.get("cache_read_input_tokens", 0) / 10 + 5 * usage.get("output_tokens", 0))
        content = event["message"].get("content")
        steps = self.helpers.setdefault(parent, new_helper())["steps"] if parent else turn["steps"]
        for block in content if isinstance(content, list) else []:
            if block["type"] == "text" and kind == "assistant":
                steps.append({"text": block["text"]})
                if not parent and block["text"].strip():
                    texts.append(block["text"].strip())
            elif block["type"] == "tool_use":
                name = block["name"].removeprefix("mcp__dm__")
                steps.append({"tool": name, "args": block["input"], "result": "", "id": block["id"], "at": at})
                if name == "Agent":
                    self.helpers.setdefault(block["id"], new_helper()).update(
                        job=block["input"].get("description", ""), prompt=block["input"].get("prompt", ""))
            elif block["type"] == "tool_result":
                got = block["content"]
                got = got if isinstance(got, str) else "".join(part.get("text", "") for part in got)
                for step in reversed(steps):
                    if step.get("id") == block["tool_use_id"]:
                        step["result"] = "Started." if step["tool"] == "Agent" else got
        return False

    def follow(self, at, event):
        helper = event.get("tool_use_id")
        if event.get("subtype") == "task_started" and helper:
            self.helpers.setdefault(helper, new_helper())["started"] = at
            self.running[event["task_id"]] = helper
        elif event.get("subtype") == "task_notification":
            helper = self.helpers.get(self.running.pop(event.get("task_id"), helper), {})
            helper |= {"seconds": round(at - helper.get("started", at), 1), "status": event.get("status"),
                       "tokens": (event.get("usage") or {}).get("total_tokens"), "report": event.get("summary", "")}

    def finish(self, timeout=600):
        """Wait until the background agents are done. Returns what happened meanwhile, like a turn."""
        turn, texts, end = {"steps": [], "cost": 0}, [], time.time() + timeout
        busy = bool(self.running)
        while busy or not self.events.empty():
            try:
                done = self.take(self.events.get(timeout=max(end - time.time(), 1)), turn, texts)
            except queue.Empty:
                break
            # After the last report the dungeon master still reacts to it.
            busy = bool(self.running) or (busy and not done)
        return turn | {"text": "\n\n".join(texts)}

    def stop(self):
        self.process.stdin.close()
        try:
            self.process.wait(20)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.process.stdout.close()

    def report(self):
        """What each background agent did. The CLI gives one cost for all, so theirs is a share by tokens."""
        whole = sum(self.weights.values()) or 1
        return [h | {"cost": round(self.spent * self.weights[key] / whole, 3)} for key, h in self.helpers.items()]


def new_helper():
    return {"job": "", "prompt": "", "steps": [], "started": None, "seconds": None, "status": "running", "report": ""}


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
    voice, shared = scenario.get("voice", False), session.get("shared_microphone", False)
    players = {p["name"]: p | {"session": None} for p in scenario["players"]}
    done = {"rounds": [], "helpers": [], "after": None, "debrief": "", "seconds": 0}
    said = {name: "" for name in players}
    message, started = session["opening"], time.time()
    system = DM_VOICE_PROMPT.format(lines=VOICE_LINES[shared]) if voice else DM_PROMPT
    dm = Dm(system, server.url + "/mcp", work, work / f"dm-{number}.jsonl")
    last, number_of = session["rounds"], 0

    def at_the_table(text):
        return re.sub(r"(?m)^[^:\n]{2,20}: ", "", text) if shared else text

    while number_of < last:
        number_of += 1
        turn = dm.say(at_the_table(message))
        record["cost"]["dm"] += turn["cost"]
        entry = {"to_dm": message, "before": turn["before"], "dm": turn["text"], "steps": turn["steps"],
                 "seconds": turn["seconds"], "first_words": turn["first_words"], "silence": silence(turn["spoken"]),
                 "players": {}}
        done["rounds"].append(entry)
        done["helpers"] = dm.report()
        print(f"{record['id']} session {number} round {number_of}: {entry['first_words']} s to the first words, {entry['silence']} s of silence, done after {entry['seconds']} s, "
              f"{sum('tool' in s for s in turn['steps'])} calls, {len(dm.helpers)} helpers, "
              f"${sum(record['cost'].values()):.2f}", flush=True)
        if number_of == last:
            break

        def listen(player):
            heard = "\n".join(f"{n}: {w}" for n, w in said.items() if w and n != player["name"])
            spoken = "\n\n".join(t for t in (entry["before"], entry["dm"]) if t)
            text = (f"The others said:\n{heard}\n\n" if heard else "") + f"The dungeon master says:\n{spoken}"
            prompt = PLAYER_PROMPT.format(name=player["name"], persona=player["persona"], language=scenario["language"])
            if voice:
                prompt += "\n\n" + PLAYER_VOICE.format(language=scenario["language"]).strip()
            return claude(text, model=MODELS["player"], system=prompt, cwd=work, resume=player["session"],
                          schema=PLAYER_SCHEMA, timeout=300)

        with concurrent.futures.ThreadPoolExecutor(len(players)) as pool:
            answers = dict(zip(players, pool.map(listen, players.values())))
        for name, answer in answers.items():
            players[name]["session"] = answer["session"]
            record["cost"]["players"] += answer["cost"]
            entry["players"][name] = answer["data"]
            said[name] = answer["data"]["say"].strip()
        message = "\n".join(f"{n}: {w}" for n, w in said.items() if w) or "(Everyone is quiet and looks at you.)"
        if sum(record["cost"].values()) > budget and last > number_of + 1:
            print(f"{record['id']}: over the budget, wrapping up", flush=True)
            last = number_of + 1
        if number_of == last - 1:
            message += "\n" + session["goodbye"]
        elif number_of == last - 3:
            message += "\n" + session["last_call"]
    done["after"] = dm.finish()
    record["cost"]["dm"] += done["after"]["cost"]
    debrief = dm.say(DEBRIEF)
    record["cost"]["debrief"] += debrief["cost"]
    dm.stop()
    done |= {"debrief": debrief["text"], "helpers": dm.report(), "seconds": round(time.time() - started)}
    return done


def campaigns(record):
    """IDs of the campaigns played, in the order they were started."""
    found = [re.search(r"ID is ([a-z-]+)", s["result"]) for s in steps(record) if s.get("tool") == "start_campaign"]
    return [m[1] for m in found if m]


def steps(record):
    """What the dungeon master did itself, without its background agents."""
    turns = [r for s in record["sessions"] for r in s["rounds"] + ([s["after"]] if s.get("after") else [])]
    return [s for r in turns for s in r["steps"]]


def helpers(record):
    return [h | {"session": n} for n, s in enumerate(record["sessions"], 1) for h in s.get("helpers", [])]


def number_calls(record, exported):
    """Give each step the number the server gave its call. Background agents call at the same time as the main one."""
    logged = collections.defaultdict(list)
    for campaign in exported:
        for c in campaign["calls"]:
            logged[c["tool"], c["reason"] or "", shape(c["args"])].append(c["seq"])
    for actor, step in [("", s) for s in steps(record)] + [(h["job"], s) for h in helpers(record) for s in h["steps"]]:
        if "tool" in step:
            args = {k: v for k, v in step["args"].items() if k not in ("campaign", "reason")}
            found = logged[step["tool"], step["args"].get("reason") or "", shape(args)]
            step |= {"actor": actor, "seq": found.pop(0) if found else None}


def shape(args):
    """Arguments compared without regard to nested values sent as text."""
    def plain(v):
        if isinstance(v, str) and v[:1] in "[{":
            try:
                return json.loads(v)
            except ValueError:
                return v
        return v
    return json.dumps({k: plain(v) for k, v in args.items()}, sort_keys=True, ensure_ascii=False)


def clashes(record, exported, seconds=120):
    """Pages changed by two different agents within a short time."""
    who = {s["seq"]: s["actor"] or "main" for s in
           steps(record) + [s for h in helpers(record) for s in h["steps"]] if s.get("seq")}
    found = []
    for campaign in exported:
        last = {}
        for c in campaign["changes"]:
            at = datetime.datetime.fromisoformat(c["at"].replace("Z", "+00:00"))
            before = last.get(c["slug"])
            actor = who.get(c["seq"], "?")
            if before and before[0] != actor and (at - before[1]).total_seconds() < seconds:
                found.append({"page": c["slug"], "calls": [before[2], c["seq"]], "agents": [before[0], actor]})
            last[c["slug"]] = (actor, at, c["seq"])
    return found


MARKS = re.compile(r"\*\*|^#+ |^\s*[-*•] |^\s*\d+[.)] |[\U0001F300-\U0001FAFF☀-➿]", re.M)


def middle(values):
    return sorted(values)[len(values) // 2] if values else None


def listed(value):
    return value if isinstance(value, list) else [value] if value else []


def silence(spoken, pace=2.5):
    """Seconds in which players who listen hear nothing, at so many spoken words per second."""
    quiet = end = 0
    for at, words in spoken:
        quiet += max(at - end, 0)
        end = max(at, end) + words / pace
    return round(quiet, 1)


def metrics(record, exported=()):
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
    words = [len(r["dm"].split()) for r in rounds]
    waits = [r.get("silence") or r["seconds"] for r in rounds]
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
        "dm_words_per_round": round(sum(words) / max(len(rounds), 1)),
        "dm_words_median": middle(words),
        "dm_answers_over_120_words": sum(w > 120 for w in words),
        "dm_answers_with_formatting": sum(bool(MARKS.search(r["dm"])) for r in rounds),
        "dm_answers_ending_with_a_question": sum(r["dm"].rstrip(' "“”*').endswith("?") for r in rounds),
        "player_words_median": spoken[len(spoken) // 2] if spoken else None,
        "player_silent_percent": round(100 * said.count(0) / max(len(said), 1)),
        "dm_seconds_per_round": round(sum(r["seconds"] for r in rounds) / max(len(rounds), 1)),
        "wait_seconds": {"median": middle(waits), "longest": max(waits, default=None)},
        "done_seconds_median": middle([r["seconds"] for r in rounds]),
        "first_words_seconds_median": middle([r["first_words"] for r in rounds if r.get("first_words")]),
        "background_agents": [
            {"session": h["session"], "job": h["job"], "seconds": h["seconds"], "status": h["status"], "cost_usd": h["cost"],
             "calls": sum("tool" in s for s in h["steps"])} for h in helpers(record)],
        "changed_by_two_agents": clashes(record, exported),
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
            if r.get("before"):
                out.append("> " + r["before"].strip().replace("\n", "\n> ") + "\n")
            out.append("> " + r["dm"].strip().replace("\n", "\n> ") + "\n")
    return "\n".join(out)


def written(step, limit):
    args = {k: v for k, v in step["args"].items() if k not in ("campaign", "reason")}
    mark = f"#{step['seq']} " if step.get("seq") else ""
    why = f" ({step['args']['reason']})" if step["args"].get("reason") else ""
    result = step["result"] if len(step["result"]) <= limit else step["result"][:limit] + " …"
    return (f"- {mark}`{step['tool']}` {json.dumps(args, ensure_ascii=False)}{why}\n"
            + "\n".join(f"      {line}" for line in result.splitlines()) + "\n")


def transcript(record, limit=600):
    """Everything: speech, tool calls and what players privately thought."""
    out = [f"# {record['scenario']['title']}: full record\n"]
    for n, session in enumerate(record["sessions"], 1):
        out.append(f"## Session {n}\n")
        for t, r in enumerate(session["rounds"], 1):
            out.append(f"### Round {n}.{t}\n\n{r['to_dm']}\n")
            if r.get("before"):
                out.append("**DM, before hearing this:**\n\n> " + r["before"].replace("\n", "\n> ") + "\n")
            out += [written(s, limit) for s in r["steps"] if "tool" in s]
            out.append(f"**DM** (after {r['seconds']} s):\n\n> " + r["dm"].strip().replace("\n", "\n> ") + "\n")
            for name, p in r["players"].items():
                out.append(f"*{name} privately (fun {p['fun']}):* {p['aside']}\n")
        after = session.get("after") or {"steps": [], "text": ""}
        if after["steps"] or after["text"]:
            out.append("### After the goodbye\n")
            out += [written(s, limit) for s in after["steps"] if "tool" in s] + [after["text"] + "\n"]
        for h in session.get("helpers", []):
            out.append(f"### Background agent: {h['job']} ({h['seconds']} s)\n\nAsked: {h['prompt']}\n")
            out += [written(s, limit) for s in h["steps"] if "tool" in s]
            out.append(f"Reported: {h['report'][:limit]}\n")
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

    exported = [server.export(c) for c in campaigns(record)]
    number_calls(record, exported)
    write("story.md", story_text(record))
    write("transcript.md", transcript(record))
    write("run.json", dump({"scenario": record["scenario"], "models": record["models"],
                            "metrics": metrics(record, exported)}))
    for campaign in exported:
        for call in campaign["calls"]:
            # Book pages are in the repository already.
            if call["tool"] in ("read_page", "search", "view_map") and len(call["result"] or "") > 1500:
                call["result"] = call["result"][:1500] + " …"
        for change in campaign["changes"]:
            change["change"] = shorten(change["change"])
    write("campaign.json", dump(exported))
    if "review" in record:
        write("review.json", dump(record["review"]))


def differences(old, new):
    """The parts of two versions that differ, so that one lost hit point does not repeat the whole sheet twice."""
    if not (isinstance(old, dict) and isinstance(new, dict)):
        return old, new
    left, right = {}, {}
    for key in old.keys() | new.keys():
        if key not in new:
            left[key] = old[key]
        elif key not in old:
            right[key] = new[key]
        elif old[key] != new[key]:
            left[key], right[key] = differences(old[key], new[key])
    return dict(sorted(left.items())), dict(sorted(right.items()))


def shorten(change):
    """A change to a page as {field: {from, to}}, sometimes kept as JSON text."""
    fields = json.loads(change) if isinstance(change, str) else change
    if not isinstance(fields, dict):
        return change
    for name, field in fields.items():
        if isinstance(field, dict) and {"from", "to"} <= field.keys():
            old, new = differences(field["from"], field["to"])
            fields[name] = {**field, "from": old, "to": new}
    return fields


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
    notes = [{"page": p["slug"], "type": p["type"], "summary": p["summary"], "now": p["now"], "text": p["body"],
              "stats": {k: v for k, v in p["stats"].items() if k != "map"}}
             for c in exported for p in c["pages"] if not p["deleted"] and not untouched(p, c)]
    prompt = "\n\n".join([
        "# The ready-made story\n\n" + ("\n\n---\n\n".join(pages) or "None: the DM was free to choose or invent one."),
        "# The players\n\n" + "\n".join(f"- {p['name']}: {p['persona']}" for p in record["scenario"]["players"]),
        "# Numbers\n\n" + json.dumps(metrics(record, exported), ensure_ascii=False),
        "# The DM's notes at the end, without story pages that never changed\n\n" + json.dumps(notes, ensure_ascii=False),
        transcript(record, limit=1200 if len(record["sessions"]) < 3 else 400),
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
