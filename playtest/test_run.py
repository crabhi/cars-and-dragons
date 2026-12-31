"""Checks of the harness that need no agent and cost nothing."""

import collections
import json
import pathlib
import unittest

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
            "to_dm": "Nora: I hit it!", "dm": turn["text"], "steps": turn["steps"], "seconds": 3,
            "players": {"Nora": {"say": "Oh.", "aside": "Tense.", "fun": 4}}}]}],
    }


class Harness(unittest.TestCase):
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
        for part in ("#1 `roll`", "(Attack)", "Tense", "Checking.", "Fine."):
            self.assertIn(part, full)

    def test_metrics(self):
        m = run.metrics(record())
        self.assertEqual((m["calls"], m["fun_average"], m["cost_usd"]["total"]), (1, 4, 0.5))

    def test_scrub(self):
        self.assertEqual(run.scrub("me@example.com in /home/me/x.txt"), "[email] in [path]")

    def test_scenarios_are_complete(self):
        for path in (pathlib.Path(__file__).parent / "scenarios").glob("*.json"):
            s = json.loads(path.read_text())
            self.assertTrue(s["name"] and s["title"] and s["language"] and s["players"], path)
            for session in s["sessions"]:
                self.assertLessEqual({"rounds", "opening", "last_call", "goodbye"}, set(session), path)


if __name__ == "__main__":
    unittest.main()
