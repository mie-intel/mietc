# Troubleshooting

Find the message, then the likely cause. Rerun the failing command after each fix;
`mietc gen` and builds are cached, so reruns are cheap.

## Folder and setup

| Message | Cause and fix |
|---|---|
| `not a problem folder: ... (missing config.json or spec.cpp)` | Run inside the problem folder (not `solutions/`), or pass it as the last argument (`--path` for `compile`, `grade`). |
| `<tool> not found — needed to ...; set <key> in mietc.yaml or add <tool> to PATH` | Install the compiler or interpreter, or point the key at it. `mietc config` lists what it found. |
| `warning: pypy3 not found, running Python with python3 ...` | Times of Python solutions are CPython's, often several times slower than the judge's PyPy. Install `pypy3`, or set `python.command` to accept CPython. |
| `memory_limit_mb N is too small for Java` | DOMjudge reserves 128 MB for the JVM; Java needs a larger memory limit. |
| `<file>: unknown field ...` in mietc.yaml | A typo or an unsupported key; see the key list in configuration.md. |

## Generation (`mietc gen`)

| Message | Cause and fix |
|---|---|
| `compile error: spec.cpp` | C++ error in the generator; the compiler log follows. Spec flags are `cpp.spec.flags`. |
| `<case> FAILED` with `Does not satisfy constraints, on: ...` | The case breaks the listed constraint. Fix the `CASE` (or the data-building method), not the constraint, unless the constraint itself is wrong. |
| `<case> FAILED` mentioning the input/output format | The variables don't fit the format (vector size differs from `SIZE`, unset variable). Check `BeforeTestCase()` clears vectors: values carry over between cases. |
| output doesn't match the output format | The model solution printed something the `OutputFormat()` can't parse. |
| `samples/sample_<i>.out does not match model solution output` | The model solution or the sample is wrong; compare `.mietc/` output with the sample. Count of samples comes from `sample_cases`. |
| `samples/sample_<i>.in is missing` | `sample_cases` in config.json is larger than the files in `samples/`. |
| `generation failed: tcframe runner crashed (signal N)` | The generator itself crashed: an out-of-range index or infinite recursion in a helper method. |

## Grading (`mietc grade`, `grade-alt`)

| What you see | Cause and fix |
|---|---|
| `MISMATCH` | The verdict differs from the expected one. Decide which side is wrong: the solution, its folder/name/config entry, the limits, or the tests (a wrong solution that passes means a missing test case). |
| model `solution.*` not AC | Fix the model first; every expected output comes from it. |
| `CE (portability)` | `mietc check` lists the line; fix it or end the line with `// mietc: allow`. |
| `warning: <sol> uses N% of the time limit` | An accepted solution is close to the limit: it may TLE on the judge. Raise the limit or speed it up. |
| `warning: <sol> is expected TLE but its slowest test is close to the limit` | The TLE solution might pass on a faster judge: add a bigger test or lower the limit. |
| `scorer failed on <case>: expected AC or WA, got ...` | The scorer must print `AC` or `WA` as its first stdout line, and exit normally. |
| `communicator failed on <case>: expected AC or WA on stderr, got ...` | Same for the communicator, on stderr. |
| `MLE` for a small Java program | JVM overhead counts (~40 MB); fine unless the limit is tight. |
| noisy times between runs | Grade with `--jobs 1` when choosing a time limit. |

## Verifier (`mietc verify`)

| Message | Cause and fix |
|---|---|
| `verifier.py not found` | Write one: read stdin, `assert` every constraint, exit quietly when valid. |
| a case reported invalid | Either the generator produced data the statement forbids (fix spec.cpp and its constraints) or the verifier is stricter than the statement. |
