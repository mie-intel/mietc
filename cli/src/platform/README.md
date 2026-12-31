# Platforms

Everything mietc does differently per operating system lives in this folder.
The rest of the code calls `Current::…` (the `Platform` trait in `mod.rs`) and
never checks the OS itself.

| File | OS |
|---|---|
| `unix.rs` | Shared by Linux and macOS: `setrlimit` + `wait4`, signals |
| `linux.rs` | Linux (glibc), x86_64 |
| `macos.rs` | macOS, Apple Silicon: no `RLIMIT_AS`, `ru_maxrss` in bytes, Homebrew GCC |
| `windows.rs` | Windows: Job Objects |

## Adding an OS (FreeBSD as the example)

1. **Rust.** Create `freebsd.rs` with `pub struct FreeBsd;` and
   `impl Platform for FreeBsd`. Select it in `mod.rs`:

   ```rust
   #[cfg(target_os = "freebsd")]
   mod freebsd;
   #[cfg(target_os = "freebsd")]
   pub type Current = freebsd::FreeBsd;
   ```

   and add `target_os = "freebsd"` to the `compile_error!` guard. The compiler
   lists every trait item still missing. A Unix can reuse `unix.rs` the way
   `macos.rs` does, passing its own `RunnerOs` differences.
2. **tcframe (C++).** The generator's OS layer is
   `cpp/include/tcframe/runner/os/OperatingSystem.hpp` (`#ifdef _WIN32` for
   Windows, POSIX otherwise). Check it builds and runs there; also
   `DiffScorer.hpp` and `Communicator.hpp` have `_WIN32` branches.
3. **CI.** Add the OS to the `test` matrix in `.github/workflows/mietc.yml`.
   The `templates` test then proves every template generates and grades there.
4. **Release.** Add a target and build step in `.github/workflows/platform.yml` that produces
   `mietc-<RELEASE_TARGET><EXE_SUFFIX>` (and an archive). `publish` adds it to
   `SHA256SUMS`, and `mietc update` finds it by that name.
5. **Docs.** Install steps in `web/src/content/docs/getting-started.md`, and a
   line on the Updates page of the release that adds it.
