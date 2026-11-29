#!/usr/bin/env bash
# Freeze or verify a SmallTide candidate without starting a server.
set -euo pipefail

fail() { printf 'Apollo preflight: %s\n' "$*" >&2; exit 1; }
[[ $# -eq 3 ]] || fail 'usage: apollo-preflight.sh {admission|shrink|verify} EVIDENCE_DIR TARGET_DIR'
mode=$1
evidence=$(realpath -m -- "$2")
target=$(realpath -m -- "$3")
root=$(git -C "$(dirname -- "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)
cd "$root"
[[ "$evidence/" != "$root/"* ]] || fail 'save evidence outside the checkout'
binary="$target/release/smalltide-cli"

check_checkout() {
    [[ -z "$(git status --porcelain)" ]] || fail 'commit candidate changes before qualifying'
    git diff --check
}

hash() {
    sha256sum < "$1" | cut -d ' ' -f 1
}

identity() {
    printf 'commit=%s\n' "$(git rev-parse HEAD)"
    printf 'cargo_lock_sha256=%s\n' "$(hash Cargo.lock)"
    printf 'binary_sha256=%s\n' "$(hash "$binary")"
}

check_checkout
case "$mode" in
    verify)
        [[ -f "$evidence/manifest" && -x "$binary" && -f Cargo.lock ]] ||
            fail 'approved manifest, executable, or Cargo.lock missing'
        candidate=$(sed -n '1s/^candidate=//p' "$evidence/manifest")
        [[ "$candidate" == admission || "$candidate" == shrink ]] || fail 'invalid manifest candidate'
        { printf 'candidate=%s\n' "$candidate"; identity; } |
            diff -u -- "$evidence/manifest" -
        exit
        ;;
    admission|shrink) ;;
    *) fail "unknown candidate kind $mode" ;;
esac

umask 077
mkdir -- "$evidence" || fail 'evidence directory must be new and its parent must exist'
exec > >(tee "$evidence/preflight.log") 2>&1
export CARGO_TARGET_DIR="$target"
export SMALLTIDE_HIP_ARCH=gfx1201
commit=$(git rev-parse HEAD)
printf 'Candidate %s at %s, %s\n' "$mode" "$commit" "$(date -u +%FT%TZ)"
rustc -Vv
cargo -V
if [[ ! -f Cargo.lock ]]; then
    cargo generate-lockfile
fi
lock_before=$(hash Cargo.lock)

run_suite() {
    local name=$1 minimum=$2 log
    shift 2
    log="$evidence/$name.log"
    cargo test --locked "$@" -- --test-threads=1 2>&1 | tee "$log"
    awk -v minimum="$minimum" '
        /^test result: ok\. / { passed += $4 }
        END { exit !(passed >= minimum) }
    ' "$log" || fail "$name ran fewer than $minimum passing tests"
}

run_suite admission 20 -p smalltide-model-inkling2 --lib admission_tests
run_suite tool-loop 4 -p smalltide-cli --bin smalltide-cli loop_detect_tests
if [[ "$mode" == shrink ]]; then
    run_suite shrink-guard 2 -p smalltide-cli --bin smalltide-cli shrink_guard_tests
fi
cargo test --locked --workspace -- --test-threads=1
cargo build --locked --release -p smalltide-cli --bin smalltide-cli
[[ -x "$binary" ]] || fail 'release executable missing'
check_checkout
[[ "$(git rev-parse HEAD)" == "$commit" && "$(hash Cargo.lock)" == "$lock_before" ]] ||
    fail 'candidate commit or lockfile changed during qualification'

cp -- Cargo.lock "$evidence/Cargo.lock"
{ printf 'candidate=%s\n' "$mode"; identity; } > "$evidence/manifest.tmp"
mv -- "$evidence/manifest.tmp" "$evidence/manifest"
cat "$evidence/manifest"
