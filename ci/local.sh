#!/usr/bin/env bash
# Run the CI jobs on this machine, for the OS it runs on. See `ci/local.sh help`.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
IMAGE="mietc-ci"

usage() {
    cat <<'EOF'
ci/local.sh: run mietc's CI jobs on this machine, without pushing to GitHub.

Usage:
  ci/local.sh [--native] [JOB...]
  ci/local.sh help

It detects the OS and runs the jobs GitHub runs on that OS; with no JOB, all of them.

Jobs:
  test     The mietc CLI's tests: cargo test on cli/, with warnings as errors
           (RUSTFLAGS=-D warnings), as the "test" job in mietc.yml does. Covers
           compiling, generating, grading, the portability check, init, update
           and the rest of the CLI. On Windows it also runs the tcframe smoke test
           (cpp/test/windows/smoke.sh).
  tcframe  tcframe's own test suite (cpp/): builds it with CMake and runs the
           unit, integration and end-to-end tests, as the "tcframe" job does.
           Checks that the tcframe bundled in mietc still behaves like upstream.
           Linux only, as in CI.
  web      Builds the documentation website (web/) with pnpm, as web.yml does:
           broken links and bad pages fail the build. Linux only, as in CI.

Per OS:
  Linux (also WSL)   test, tcframe, web: in Docker (ci/Dockerfile, an Ubuntu
                     image with every tool, including pypy3 and a JDK, so no test
                     is skipped). It tests your working tree as it is, including
                     uncommitted and new files, and writes nothing into it.
                     --native runs them here instead, with the tools you have.
  macOS              test, natively. Needs Rust and Homebrew's gcc.
  Windows (Git Bash) test, natively. Needs Rust and a MinGW g++ (w64devkit) on PATH.
                     From WSL you are on Linux: use Git Bash to test Windows.
  macOS and Windows jobs can't run in Docker: containers use the host's kernel.

Options:
  --native   Linux: run without Docker (faster when the tools are installed).
  -h, help   Show this help.

Examples:
  ci/local.sh               every job for this OS
  ci/local.sh test          only the CLI tests
  ci/local.sh --native web  build the website without Docker

It keeps going after a failed job, prints a PASS/FAIL summary, and exits 1 if
any job failed.
EOF
}

die() { echo "ci/local.sh: $*" >&2; exit 2; }

detect_os() {
    case "$(uname -s)" in
        Linux) echo linux ;;
        Darwin) echo macos ;;
        MINGW* | MSYS* | CYGWIN*) echo windows ;;
        *) die "unsupported OS: $(uname -s)" ;;
    esac
}

jobs_for() {
    case "$1" in
        linux) echo "test tcframe web" ;;
        macos | windows) echo "test" ;;
    esac
}

need() {
    local missing=()
    for tool in "$@"; do command -v "$tool" >/dev/null || missing+=("$tool"); done
    [ ${#missing[@]} -eq 0 ] || { echo "missing: ${missing[*]}" >&2; return 1; }
}

# --- the jobs, run natively (also inside the container) -----------------------

job_test() {
    local os="$1"
    case "$os" in
        macos)
            need cargo || return 1
            ls "$(brew --prefix 2>/dev/null)"/bin/g++-* >/dev/null 2>&1 \
                || { echo "missing: Homebrew gcc (brew install gcc)" >&2; return 1; } ;;
        windows) need cargo g++ || return 1 ;;
        *) need cargo g++ gcc python3 || return 1 ;;
    esac
    RUSTFLAGS="-D warnings" cargo test --manifest-path "$ROOT/cli/Cargo.toml" || return 1
    if [ "$os" = windows ]; then
        "$ROOT/cpp/test/windows/smoke.sh" || return 1
    fi
}

job_tcframe() {
    need cmake git g++ || return 1
    (
        cd "$ROOT/cpp" &&
        cmake -S . -B build &&
        cmake --build build -j4 &&
        cd build && ./test_unit && ./test_integration && ./test_ete
    )
}

job_web() {
    need node || return 1
    command -v pnpm >/dev/null || need corepack || return 1
    (
        cd "$ROOT/web" &&
        pnpm install --frozen-lockfile &&
        pnpm build
    )
}

run_jobs() {
    local os="$1"; shift
    local failed=0 summary=()
    for job in "$@"; do
        echo
        echo "=== $job ($os) ==="
        local start=$SECONDS
        if "job_$job" "$os"; then
            summary+=("PASS  $job  $((SECONDS - start))s")
        else
            summary+=("FAIL  $job  $((SECONDS - start))s")
            failed=1
        fi
    done
    echo
    echo "=== summary ==="
    printf '%s\n' "${summary[@]}"
    return $failed
}

# --- Linux in Docker -----------------------------------------------------------

run_in_docker() {
    need docker git >/dev/null || die "Docker is needed (or use --native): $(need docker git 2>&1)"
    git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1 || die "$ROOT is not a git checkout"
    echo "building the $IMAGE image (cached after the first time)..."
    docker build -q -t "$IMAGE" "$ROOT/ci" >/dev/null || die "docker build failed"
    # The working tree as git sees it: tracked and new files, nothing ignored
    # (no target/, node_modules/ or build/ from this machine).
    (cd "$ROOT" && git ls-files -z -co --exclude-standard | tar --null -T - --ignore-failed-read -cf - 2>/dev/null) |
        docker run --rm -i \
            -v mietc-ci-cargo:/usr/local/cargo/registry \
            -v mietc-ci-target:/work/cli/target \
            -v mietc-ci-cpp-build:/work/cpp/build \
            -v mietc-ci-pnpm:/pnpm-store \
            -e npm_config_store_dir=/pnpm-store \
            "$IMAGE" bash -c '
                tar -xf - -C /work &&
                chown -R ci:ci /work /usr/local/cargo/registry /pnpm-store &&
                exec runuser -u ci -- env HOME=/home/ci PATH="$PATH" bash /work/ci/local.sh --in-container "$@"' _ "$@"
}

# --- main ----------------------------------------------------------------------

native=0
in_container=0
requested=()
for arg in "$@"; do
    case "$arg" in
        -h | --help | help) usage; exit 0 ;;
        --native) native=1 ;;
        --in-container) in_container=1; native=1 ;;
        test | tcframe | web) requested+=("$arg") ;;
        *) echo "ci/local.sh: unknown argument '$arg'" >&2; echo >&2; usage >&2; exit 2 ;;
    esac
done

os="$(detect_os)"
read -r -a available <<<"$(jobs_for "$os")"
if [ ${#requested[@]} -eq 0 ]; then
    requested=("${available[@]}")
fi
for job in "${requested[@]}"; do
    [[ " ${available[*]} " == *" $job "* ]] ||
        die "the $job job runs only on Linux in CI; run it from Linux or WSL (ci/local.sh help)"
done

if [ "$os" = linux ] && [ $native -eq 0 ]; then
    run_in_docker "${requested[@]}"
else
    [ $in_container -eq 1 ] && echo "(in Docker: $(. /etc/os-release && echo "$PRETTY_NAME"))"
    run_jobs "$os" "${requested[@]}"
fi
