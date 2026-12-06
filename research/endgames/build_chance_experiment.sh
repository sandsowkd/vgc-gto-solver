#!/usr/bin/env bash
# Build the research-only predicate experiment with the pinned simulator checkout.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
stage="$root/.cache/endgames/chance-equivalence"
ninjask="$stage/ninjask"
ref="$root/.cache/reference/ninjask"
pin=8a59175f3915771285cd16fce5d7f788610ff242
patch="$root/research/endgames/raw/batch-001/predicate-rng.patch"

mkdir -p "$stage"
if [[ ! -e "$ninjask/.git" ]]; then
  git -C "$ref" worktree add --detach "$ninjask" "$pin"
fi
test "$(git -C "$ninjask" rev-parse HEAD)" = "$pin"
if ! git -C "$ninjask" apply --reverse --check "$patch" 2>/dev/null; then
  git -C "$ninjask" apply "$patch"
fi
git -C "$ninjask" diff --exit-code -- src/rng.rs
cmp <(git -C "$ninjask" diff --unified=1) "$patch"

for source_dir in src examples tests data api; do
  if [[ ! -e "$stage/$source_dir" ]]; then
    ln -s "$root/$source_dir" "$stage/$source_dir"
  fi
done
cp "$root/Cargo.lock" "$stage/Cargo.lock"
sed 's|^ninjask = .*|ninjask = { path = "ninjask" }|' "$root/Cargo.toml" > "$stage/Cargo.toml"

CARGO_TARGET_DIR="$stage/target" CARGO_PROFILE_RELEASE_LTO=false   CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8   cargo build --offline --release --manifest-path "$stage/Cargo.toml" --example check_meta_endgame
