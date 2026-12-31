# Playtests

Agents play D&D with each other to show whether the tools make a good dungeon master.

- The dungeon master (Opus) is a plain `claude` that knows only our MCP server, as when a developer connects it.
- The players (Sonnet) have personalities and hear only what the dungeon master says.
- The reviewer (Fable) reads everything and scores it.

```bash
playtest/run.py playtest/scenarios/mill-beginners.json
```

This costs real money, a few dollars for each session. `--budget` makes a session wrap up early. Give several
scenarios to play them at once, and `--repeat 2` to play each of them twice.

The players write short phone messages with typos, because that is how people play.

Each run gets a folder in `runs`:

- `story.md`: what was said at the table.
- `transcript.md`: the same with every tool call, the players' private thoughts and the dungeon master's debrief.
- `review.json`: scores, problems and suggestions.
- `campaign.json`: the notes at the end and both logs.
- `run.json`: the scenario, counts, times and costs.

Raw output of the agents and the database stay in `work`, which is not committed. Reports that compare runs are in
`reports`.
