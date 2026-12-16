---
title: Working with AI agents
description: Teach Claude Code, Codex and other AI agents to use mietc, with the mietc skill.
sidebar:
  order: 7
---

mietc comes with an agent skill: a short guide, in the [Agent Skills](https://agentskills.io) format, that tells an AI agent how a problem folder is laid out, which command to run when, what grade-alt's table means, and how to write a tcframe generator. With it, an agent such as Claude Code or Codex can set up a problem, write test cases and fix a mismatch on its own, instead of guessing from the file names.

The skill is built into mietc, so the one you install always matches the mietc you run.

## Install it

Run this in your contest folder, or in any problem folder:

```bash
mietc skill install
```

mietc asks where to put it, and for which agents:

```text
Where should the mietc skill go?
  1) /home/me/contest  the contest: every problem below it  (default)
  2) /home/me/contest/a  this folder only
  3) /home/me  global: every folder on this machine
Choice [1]:
Which agents should get it?
  1) Claude Code     claude-code     .claude/skills  (detected)
  2) Codex           codex           .agents/skills  (detected)
  3) Cursor          cursor          .agents/skills
  ...
Agents, comma-separated [1,2]:
```

The contest folder is the nearest one above with a `mietc.yaml`, or the folder that holds your problem folders. Installing there once covers every problem in it, and you can commit it so everyone on the team, and their agents, gets the same skill. When there's no contest around, the suggestion is the current folder. Agents look for skills in the folder they're opened in, so open your agent in the contest folder, or install globally if you often open it inside a single problem.

The suggested agents are the ones installed on your machine. Each agent reads skills from its own folder; mietc uses the same agent names and folders as the [`skills` CLI](https://skills.sh), so the two never disagree:

| Agent | `--agent` | In a project | Global (`-g`) |
|---|---|---|---|
| Claude Code | `claude-code` | `.claude/skills/` | `~/.claude/skills/` |
| Codex | `codex` | `.agents/skills/` | `~/.agents/skills/` |
| Cursor | `cursor` | `.agents/skills/` | `~/.cursor/skills/` |
| Gemini CLI | `gemini-cli` | `.agents/skills/` | `~/.gemini/skills/` |
| GitHub Copilot | `github-copilot` | `.agents/skills/` | `~/.copilot/skills/` |
| OpenCode | `opencode` | `.agents/skills/` | `~/.config/opencode/skills/` |
| Other agents | `universal` | `.agents/skills/` | `~/.agents/skills/` |

In a project, most agents share `.agents/skills/`, so one copy serves them all.

To skip the questions:

| Flag | What it does |
|---|---|
| `--contest` | The contest folder; fails if there isn't one |
| `--here` | The current folder only |
| `-g`, `--global` | Your home folder, for every folder on this machine |
| `--path DIR` | Any folder |
| `-a`, `--agent <id>` | An agent from the table; repeat it for several, or `'*'` for all |
| `-y`, `--yes` | Take the suggestions |

For example, `mietc skill install --contest -a claude-code -a codex`. Without a terminal (in a script, or run by an agent) mietc takes the suggestions without asking. Running it again replaces the old copy, so after `mietc update`, run `mietc skill install` again to update the skill too.

## Other ways to get it

The skill lives in the mietc repository under [`skills/mietc`](https://github.com/mie-intel/mietc/tree/master/skills/mietc), so tools that install skills from GitHub can fetch it, for example:

```bash
npx skills add mie-intel/mietc
```

For an agent that can't read skill folders, such as a chat window, print the whole skill and paste it in:

```bash
mietc skill print
```

## What's in it

| File | What it covers |
|---|---|
| `SKILL.md` | The folder layout, the workflow (`init`, `gen`, `verify`, `grade-alt`, `sync`), the rules that save time, and how to read the results |
| `references/commands.md` | Every command, option and exit status |
| `references/problem-folder.md` | config.json, expected verdicts, scorer, communicator and verifier |
| `references/generator.md` | Writing spec.cpp: formats, constraints, subtasks, test groups, multi-case files |
| `references/configuration.md` | mietc.yaml keys and how each language is compiled and run |
| `references/troubleshooting.md` | What common errors mean and how to fix them |

The agent reads `SKILL.md` when a task involves a problem folder, and a reference only when it needs one, so the skill costs little of its context.
