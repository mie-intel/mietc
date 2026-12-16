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

Writes the skill into `.claude/skills/mietc/` and `.agents/skills/mietc/` of one
folder, replacing an older copy there:

| Flag | Where |
|---|---|
| `--contest` | The contest folder: the nearest `mietc.yaml` above, or the parent of the problem folder when it holds other problems. |
| `--here` | The current folder only. |
| `-g`, `--global` | The user's home (`~/.claude/skills/`, `~/.agents/skills/`), for every folder. |
| `--path DIR` | Any folder. |
| `-y`, `--yes` | Take the suggested location without asking (also the case without a terminal). |

Without a flag it suggests the contest folder when there is one, else the current
folder, and asks.

## What each command writes

Only `init` and `sync` (and `config --init`, `skill install`) change files you
commit. `gen` writes `tc/`; everything else writes only into `.mietc/`, which has
its own `.gitignore`.
