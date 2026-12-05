#!/usr/bin/env bash
# Windows smoke test for the tcframe OS layer, run from WSL (or Git Bash) with
# a Windows g++ on PATH. Builds the tcframe runner for the aplusb fixture in a
# directory whose path contains a space, generates tc/, and checks the files.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
if command -v wslpath >/dev/null; then
    winpath() { wslpath -w "$1"; }
    WIN_TMP="${WIN_TMP:-/mnt/c/Users/$(cmd.exe /c echo %USERNAME% 2>/dev/null | tr -d '\r')/AppData/Local/Temp}"
else  # Git Bash / MSYS (GitHub Actions windows runners)
    winpath() { cygpath -w "$1"; }
    WIN_TMP="${WIN_TMP:-$(cygpath -u "${RUNNER_TEMP:-$TEMP}")}"
fi
BASE="$WIN_TMP/mietc smoke $$"
WORK="$BASE/aplusb"
GXX="${GXX:-g++.exe}"

mkdir -p "$WORK"
trap 'cd / && rm -rf "$BASE"' EXIT
cp -r "$ROOT/cli/tests/fixtures/aplusb/." "$WORK/"
cp -r "$ROOT/cpp/include" "$ROOT/cpp/src" "$WORK/../"
cd "$WORK"

SPEC="$(winpath "$WORK/spec.cpp" | sed 's/\\/\\\\/g')"

"$GXX" -std=c++17 -O2 "-D__TCFRAME_SPEC_FILE__=\"$SPEC\"" -I ../include -o runner.exe ../src/tcframe/runner.cpp
"$GXX" -O2 -o solution.exe solution.cpp
"$GXX" -O2 -o scorer.exe scorer.cpp

./runner.exe "--solution=\"$(winpath "$WORK/solution.exe")\"" "--scorer=\"$(winpath "$WORK/scorer.exe")\""

# .in files are written by tcframe and must be LF. .out files hold the
# solution's own output (CRLF on Windows); mietc gen normalizes those.
for f in tc/aplusb_sample_1.in tc/aplusb_1_1.in tc/aplusb_1_2.in; do
    [ -f "$f" ] || { echo "FAIL: missing $f"; exit 1; }
    if grep -q $'\r' "$f"; then echo "FAIL: CRLF in $f"; exit 1; fi
done
[ "$(tr -d '\r' < tc/aplusb_1_2.out)" = "2000000000" ] || { echo "FAIL: wrong output"; exit 1; }
# Spec without CustomScorer(): tcframe's DiffScorer checks the sample output.
rm -rf tc
sed -i 's/void StyleConfig() { CustomScorer(); }//' spec.cpp
SPEC="$(winpath "$WORK/spec.cpp" | sed 's/\\/\\\\/g')"
"$GXX" -std=c++17 -O2 "-D__TCFRAME_SPEC_FILE__=\"$SPEC\"" -I ../include -o runner.exe ../src/tcframe/runner.cpp
./runner.exe "--solution=\"$(winpath "$WORK/solution.exe")\""
[ -f tc/aplusb_1_1.out ] || { echo "FAIL: diff scorer generation"; exit 1; }

# ...and it must reject a wrong sample output, not pass it silently.
rm -rf tc
sed -i 's/Output({"10"});/Output({"11"});/' spec.cpp
"$GXX" -std=c++17 -O2 "-D__TCFRAME_SPEC_FILE__=\"$SPEC\"" -I ../include -o runner.exe ../src/tcframe/runner.cpp
if ./runner.exe "--solution=\"$(winpath "$WORK/solution.exe")\"" > wrong.log 2>&1; then
    echo "FAIL: diff scorer accepted a wrong sample output"; exit 1
fi

echo "windows smoke: OK"
