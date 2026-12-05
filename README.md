<p align="center">
  <img src="web/public/logo.svg" width="88" alt="mietc logo">
</p>

<h1 align="center">mietc</h1>

<p align="center">
  Prepare ICPC-style problems for DOMjudge on Linux and Windows.<br>
  <a href="https://mietc.mieintel.dev"><b>Documentation</b></a> ·
  <a href="https://mietc.mieintel.dev/getting-started/">Getting started</a> ·
  <a href="https://github.com/mie-intel/mietc/releases">Download</a>
</p>

mietc builds your test case generator, writes and verifies the test data, and
grades every solution against the verdict it should get.

```bash
mietc init my-problem && cd my-problem
mietc gen        # build the generator, write tc/, check the samples
mietc verify     # run verifier.py on every input
mietc grade-alt  # grade every solution, exit 1 on any unexpected verdict
```

```text
solution          expected  got           max time  max mem  status
solution.cpp      AC        AC            0.09s     22MB     ok
ac/naive.cpp      AC        AC            0.36s     100MB    ok
tle/overflow.cpp  TLE       WA on tc_1_7  0.12s     12MB     MISMATCH
```

## Repository

| Folder               | What it is                                                     |
| -------------------- | -------------------------------------------------------------- |
| [`cli/`](cli/)       | The `mietc` command-line tool (Rust).                          |
| [`cpp/`](cpp/)       | The C++ generator library (tcframe API), with Windows support. |
| [`python/`](python/) | The same generator API in Python.                              |
| [`web/`](web/)       | The documentation website (Astro Starlight).                   |

## Credits

mietc started as a fork of [tcframe](https://github.com/ia-toki/tcframe) by
ia-toki, written by Ashar Fuadi, and keeps its generator API. tcframe was
inspired by [testlib](https://github.com/MikeMirzayanov/testlib).

## License

MIT, see [LICENSE.txt](LICENSE.txt). The original tcframe copyright notice is
kept there.
