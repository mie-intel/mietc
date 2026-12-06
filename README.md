<p align="center">
  <img src="web/public/logo.svg" width="88" alt="mietc logo">
</p>

<h1 align="center">mietc</h1>

<p align="center">
  An all-in-one problem preparation tool for ICPC/IOI-style contests.<br>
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

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/demo-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/demo-light.svg">
    <img src=".github/assets/demo-light.svg" alt="mietc in a terminal: init, gen, verify and grade-alt, with one solution getting an unexpected verdict" width="760">
  </picture>
</p>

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
