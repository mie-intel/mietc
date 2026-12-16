# mietc commands

Each command works on the current folder, or on the problem folder given as its
last argument. `compile` and `grade` take the folder as `--path <folder>`, because
their first argument is something else. Every command exits 0 on success and
non-zero on failure, with the reason on stderr.

| Command | What it does |
|---|---|
| `mietc init <slug>` | Create an empty problem folder, and a `mietc.yaml` in the current folder if there is none here or above. |
| `mietc init <slug> -t <name>` | Create the folder from a complete template (`aplusb`, `best-pair`, `mst`, `interactive`). Needs internet. |
| `mietc init --list` | List the templates. |
| `mietc compile [target]` | Compile `all` (default), `spec`, `solution`, `scorer`, `communicator` or `solutions`. Builds are cached in `.mietc/build`. Exit 1 if anything fails to compile. |
| `mietc gen` | Build the generator, write `tc/`, and check `samples/` against the model solution. Does nothing when nothing changed. |
| `mietc verify` | Run `verifier.py` on every sample and every generated input. |
| `mietc grade [file]` | Grade one solution (the model if none is named) and show each test's verdict, time and memory. |
| `mietc grade-alt` | Grade the model and every file in `solutions/`, print one table. Exit 1 if any verdict differs from the expected one. |
| `mietc sync` | Add solution files to the solutions list of `config.json` with the verdict their folder or name implies; report conflicts and missing files. |
| `mietc check` | Run the portability check on every source file. Exit 1 on any error. |
| `mietc config` | Show the settings in effect, the `mietc.yaml` files they came from, and the tools with their versions. |
| `mietc config --init` | Write a default, commented `mietc.yaml` into the current folder. |
| `mietc update [version]` | Install the latest release, or the one named. `--check` only shows installed and latest. |
| `mietc skill install` | Install this skill for AI agents (see below). |
| `mietc skill print` | Print this skill, all files, to paste into an agent that can't read skill folders. |

## Options

| Option | What it does |
|---|---|
| `--color auto\|always\|never` | When to use colors; `NO_COLOR` is respected. Use `never` when parsing output. |
| `--jobs N` | Solutions graded at once (default: half the CPU cores, at most 4). `--jobs 1` gives the most precise timings. |
| `grade-alt --full` | Run every test of every solution instead of stopping at the first failure, and list each test after the table. |

## mietc skill install

Writes the skill into each chosen agent's skills folder, replacing an older copy.
Where:

| Flag | Where |
|---|---|
| `--contest` | The contest folder: the nearest `mietc.yaml` above, or the parent of the problem folder when it holds other problems. |
| `--here` | The current folder only. |
| `-g`, `--global` | The user's home folder, for every folder on the machine. |
| `--path DIR` | Any folder. |

For which agents, `-a`, `--agent <id>` (repeatable, `'*'` for all), with the ids
and folders of the `skills` CLI (skills.sh):

| Agent | id | In a project | Global |
|---|---|---|---|
| Claude Code | `claude-code` | `.claude/skills/` | `~/.claude/skills/` |
| Codex | `codex` | `.agents/skills/` | `~/.agents/skills/` |
| Cursor | `cursor` | `.agents/skills/` | `~/.cursor/skills/` |
| Gemini CLI | `gemini-cli` | `.agents/skills/` | `~/.gemini/skills/` |
| GitHub Copilot | `github-copilot` | `.agents/skills/` | `~/.copilot/skills/` |
| OpenCode | `opencode` | `.agents/skills/` | `~/.config/opencode/skills/` |
| Other agents | `universal` | `.agents/skills/` | `~/.agents/skills/` |

Without flags it suggests the contest folder (else the current one) and the agents
installed on the machine (else `universal`), and asks. `-y`, `--yes`, or running
without a terminal, takes the suggestions. An agent running it should pass
`--here`/`--contest` and `-a <its own id>`.

## What each command writes

Only `init` and `sync` (and `config --init`, `skill install`) change files you
commit. `gen` writes `tc/`; everything else writes only into `.mietc/`, which has
its own `.gitignore`.
