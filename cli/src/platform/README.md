# Platforms

Everything mietc does differently per operating system lives in this folder.
The rest of the code calls `Current::…` (the `Platform` trait in `mod.rs`) and
never checks the OS itself.

| File | OS |
|---|---|
| `linux.rs` | Linux (glibc): `setrlimit` + `wait4` |
| `windows.rs` | Windows: Job Objects |

## Adding an OS (macOS as the example)

1. **Rust.** Create `macos.rs` with `pub struct MacOs;` and
   `impl Platform for MacOs`. Select it in `mod.rs`:

   ```rust
   #[cfg(target_os = "macos")]
   mod macos;
   #[cfg(target_os = "macos")]
   pub type Current = macos::MacOs;
   ```

   and add `target_os = "macos"` to the `compile_error!` guard. The compiler
   lists every trait item still missing. Things that differ on macOS:
   `ru_maxrss` is in bytes (Linux: KB), `RLIMIT_AS` is not enforced, and
   `libc::__rlimit_resource_t` does not exist (use `libc::c_int`).
2. **tcframe (C++).** The generator's OS layer is
   `cpp/include/tcframe/runner/os/OperatingSystem.hpp` (`#ifdef _WIN32` for
   Windows, POSIX otherwise). Check it builds and runs there; also
   `DiffScorer.hpp` and `Communicator.hpp` have `_WIN32` branches.
3. **CI.** Add the OS to the `test` matrix in `.github/workflows/mietc.yml`.
   The `templates` test then proves every template generates and grades there.
4. **Release.** Add a `build` matrix entry that produces
   `mietc-<RELEASE_TARGET><EXE_SUFFIX>` (and an archive). `publish` adds it to
   `SHA256SUMS`, and `mietc update` finds it by that name.
5. **Docs.** Install steps in `web/src/content/docs/getting-started.md`, and a
   line on the Updates page of the release that adds it.
