"""Checks of the harness that need no agent and cost nothing."""

import collections
import json
import pathlib
import sys
import tempfile
import time
import unittest
import unittest.mock

import run

STREAM = "\n".join(json.dumps(e) for e in [
    {"type": "assistant", "message": {"content": [
        {"type": "text", "text": "Checking."},
        {"type": "tool_use", "id": "a", "name": "mcp__dm__roll",
         "input": {"campaign": "amber-fox-key", "dice": "1d20", "reason": "Attack"}}]}},
    {"type": "user", "message": {"content": [
        {"type": "tool_result", "tool_use_id": "a", "content": [{"type": "text", "text": "1d20 = 7 (dice: 7)."}]}]}},
    {"type": "assistant", "message": {"content": [{"type": "text", "text": "You miss."}]}},
    {"type": "result", "result": "You miss.", "session_id": "s", "total_cost_usd": 0.5, "is_error": False},
])


def record():
    turn = run.parse_stream(STREAM)
    return {
        "scenario": {"title": "T", "players": []}, "models": {}, "cost": collections.Counter(dm=turn["cost"]),
        "sessions": [{"debrief": "Fine.", "rounds": [{
            "to_dm": "Nora: I hit it!", "dm": turn["text"], "steps": turn["steps"], "seconds": 3, "first_words": 2,
            "players": {"Nora": {"say": "Oh.", "aside": "Tense.", "fun": 4}}}]}],
    }


FAKE_DM = r"""
import json, sys
def out(**e): print(json.dumps(e), flush=True)
def text(t, **e): out(type="assistant", message={"content": [{"type": "text", "text": t}]}, session_id="s", **e)
for line in sys.stdin:
    said = json.loads(line)["message"]["content"]
    if said == "go":
        out(type="user", message={"content": said}, isReplay=True)
        text("Hm.")
        out(type="assistant", message={"content": [{"type": "tool_use", "id": "h", "name": "Agent", "input": {"description": "Notes", "prompt": "Save."}}]})
        out(type="system", subtype="task_started", task_id="t", tool_use_id="h")
        text("Off you go.")
        out(type="result", total_cost_usd=1)
        out(type="assistant", parent_tool_use_id="h", message={"content": [{"type": "tool_use", "id": "x", "name": "mcp__dm__write_page", "input": {"page": "odo"}}]})
        out(type="system", subtype="task_notification", task_id="t", status="completed", summary="Saved.")
        text("By the way, it rains.")
        out(type="result", total_cost_usd=3)
    else:
        out(type="user", message={"content": said}, isReplay=True)
        text("Yes.")
        out(type="result", total_cost_usd=4)
"""


class Harness(unittest.TestCase):
    def test_background_agents(self):
        with tempfile.TemporaryDirectory() as folder:
            real = run.Dm.start

            def start(dm):
                dm.command = [sys.executable, "-c", FAKE_DM]
                real(dm)

            with unittest.mock.patch.object(run.Dm, "start", start):
                dm = run.Dm("", "http://x", folder, pathlib.Path(folder) / "log")
            first = dm.say("go", 10)
            self.assertEqual((first["text"], first["before"], first["cost"]), ("Hm.\n\nOff you go.", "", 1))
            time.sleep(0.5)
            second = dm.say("ok?", 10)
            self.assertEqual((second["text"], second["before"], second["cost"]), ("Yes.", "By the way, it rains.", 3))
            [helper] = dm.report()
            self.assertEqual((helper["job"], helper["status"], helper["report"]), ("Notes", "completed", "Saved."))
            self.assertEqual(helper["steps"][0]["tool"], "write_page")
            self.assertEqual(dm.finish(5)["text"], "")
            dm.stop()

    def test_numbers_and_clashes(self):
        r = record()
        r["sessions"][0]["helpers"] = [run.new_helper() | {"job": "Notes", "cost": 0.1, "steps": [
            {"tool": "write_page", "args": {"page": "odo", "reason": "b", "campaign": "c"}, "result": "Changed odo."}]}]
        r["sessions"][0]["rounds"][0]["steps"] = [
            {"tool": "write_page", "args": {"page": "odo", "stats": '{"hp": 1}', "reason": "a", "campaign": "c"}, "result": ""}]
        calls = [{"tool": "write_page", "reason": "b", "args": {"page": "odo"}, "seq": 1},
                 {"tool": "write_page", "reason": "a", "args": {"page": "odo", "stats": {"hp": 1}}, "seq": 2}]
        changes = [{"slug": "odo", "seq": n, "at": f"2026-01-01T00:00:0{n}Z"} for n in (1, 2)]
        exported = [{"calls": calls, "changes": changes}]
        run.number_calls(r, exported)
        [clash] = run.metrics(r, exported)["changed_by_two_agents"]
        self.assertEqual((clash["page"], clash["agents"]), ("odo", ["Notes", "main"]))
        self.assertIn("Background agent: Notes", run.transcript(r))

    def test_stream(self):
        turn = run.parse_stream(STREAM + "\nnot json")
        self.assertEqual([s.get("tool") for s in turn["steps"]], [None, "roll", None])
        self.assertEqual(turn["steps"][1]["result"], "1d20 = 7 (dice: 7).")
        self.assertIsNone(run.parse_stream("broken"))

    def test_story_hides_what_players_do_not_see(self):
        story = run.story_text(record())
        self.assertIn("**Nora:** I hit it!", story)
        self.assertNotIn("1d20", story)
        self.assertNotIn("Tense", story)
        full = run.transcript(record())
        for part in ("`roll`", "(Attack)", "Tense", "You miss.", "Fine."):
            self.assertIn(part, full)

    def test_metrics(self):
        m = run.metrics(record())
        self.assertEqual((m["calls"], m["fun_average"], m["cost_usd"]["total"]), (1, 4, 0.5))

    def test_shorten(self):
        sheet = {"hp": 9, "abilities": {"str": 3}}
        change = {"stats": {"from": sheet, "to": {**sheet, "hp": 4, "prone": True}}, "now": {"from": "", "to": "Hurt."}}
        self.assertEqual(run.shorten(change), {
            "stats": {"from": {"hp": 9}, "to": {"hp": 4, "prone": True}}, "now": {"from": "", "to": "Hurt."}})

    def test_scrub(self):
        self.assertEqual(run.scrub("me@example.com in /home/me/x.txt"), "[email] in [path]")

    def test_scenarios_are_complete(self):
        for path in (pathlib.Path(__file__).parent / "scenarios").glob("*.json"):
            s = json.loads(path.read_text())
            self.assertTrue(s["name"] and s["title"] and s["language"] and s["players"], path)
            for session in s["sessions"]:
                self.assertLessEqual({"rounds", "opening", "last_call", "goodbye"}, set(session), path)

    def test_silence_is_what_speech_does_not_cover(self):
        self.assertEqual(run.silence([]), 0)
        self.assertEqual(run.silence([[5, 100], [9, 20]]), 5)
        self.assertEqual(run.silence([[2, 10], [9, 50]]), 5)


if __name__ == "__main__":
    unittest.main()
