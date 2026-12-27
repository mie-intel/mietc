# mietc CLI

The `mietc` command-line tool, written in Rust. Usage is documented at
https://mietc.mieintel.dev.

## Build and test

```bash
cargo build --release --manifest-path cli/Cargo.toml   # -> cli/target/release/mietc
cargo test --manifest-path cli/Cargo.toml
```

The binary embeds the generator headers from `cpp/`, so build it from a full
checkout. Tests need `rustc` (also used to compile Rust solutions), `g++`, `gcc` and `python3` on `PATH` (on macOS, Homebrew's
`gcc`: `brew install gcc`). The Java tests also need a JDK (`javac` on `PATH` or
under `JAVA_HOME`) and are skipped without one; with `pypy3` on `PATH`, the
CPython fallback test is skipped. To also run the
end-to-end test on a folder of real problems:

```bash
MIETC_E2E_PROBLEMS=/path/to/problems cargo test --manifest-path cli/Cargo.toml -- --ignored
```

## Source layout

| Folder | What is in it |
|---|---|
| `src/main.rs` | Argument parsing; dispatches to the commands |
| `src/commands/` | The subcommands: `init`, `gen`, `grade`, `verify`, `sync`, `update` |
| `src/lang/` | Languages: detection, portability check, compiling, Java, finding tools |
| `src/judge/` | Running programs under limits (`runner/`), interactive runs, scoring, verdicts |
| `src/project/` | Problem folders, `mietc.yaml`, templates, files built into the binary |
| `src/platform/` | Everything OS-specific, behind one trait (see its README) |
| `src/util/` | Terminal output, HTTP, versions |
