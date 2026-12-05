# mietc CLI

The `mietc` command-line tool, written in Rust.

Documentation: https://mietc.mieintel.dev

## Building from source

```sh
cargo build --release --manifest-path cli/Cargo.toml
```

The binary is `cli/target/release/mietc`. It embeds the generator headers from
`cpp/`, so build it from a full checkout of this repository.

## Tests

```sh
cargo test --manifest-path cli/Cargo.toml
```

The tests need `g++`, `gcc` and `python3` on `PATH`. To also run the
end-to-end test on a folder of real problems:

```sh
MIETC_E2E_PROBLEMS=/path/to/problems cargo test --manifest-path cli/Cargo.toml -- --ignored
```
