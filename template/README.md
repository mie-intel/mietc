# Problem templates

`mietc init <slug> -t <name>` downloads `template/<name>/` from this folder on
`master`. `mietc init --list` shows what is here.

Every template is a complete problem folder: `mietc gen`, `mietc verify` and
`mietc grade-alt` pass, and each file in `solutions/` gets the verdict its
folder (`ac/`, `wa/`, `tle/`, `rte/`) and `config.json` say.

## Adding a template

1. Create `template/<name>/` as a working problem folder. Write it from
   scratch: no code from real contest problems.
2. Add an entry to `index.json`:
   `{"name": "<name>", "description": "...", "min_mietc": "<version>", "files": []}`.
   `min_mietc` is the oldest mietc release that can run the template.
3. Run `python3 template/build_index.py` to fill in `files`.
4. Run `cargo test --manifest-path cli/Cargo.toml --test templates`. It checks
   that `index.json` is current and runs every template through `gen`,
   `verify` and `grade-alt`.

To try templates from a local checkout or a fork, point mietc at it:
`MIETC_TEMPLATE_URL=/path/to/mietc/template mietc init p -t <name>`
(an `https://` base URL works too).
