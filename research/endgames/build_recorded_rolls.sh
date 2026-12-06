#!/usr/bin/env bash
# Use an isolated pinned engine to replay explicit integer paths from Showdown.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
stage="$root/.cache/endgames/recorded-rolls-verification"
ref="$root/.cache/reference/ninjask"
pin=8a59175f3915771285cd16fce5d7f788610ff242
patch="$root/research/endgames/raw/batch-005/recorded-integer-rolls.patch"
mkdir -p "$stage/examples"
if [[ ! -e "$stage/ninjask/.git" ]]; then
  git -C "$ref" worktree add --detach "$stage/ninjask" "$pin"
fi
test "$(git -C "$stage/ninjask" rev-parse HEAD)" = "$pin"
if ! git -C "$stage/ninjask" apply --unidiff-zero --reverse --check "$patch" 2>/dev/null; then
  git -C "$stage/ninjask" apply --unidiff-zero "$patch"
fi
cmp <(git -C "$stage/ninjask" diff --unified=0) "$patch"
for dir in src data api; do
  if [[ ! -e "$stage/$dir" ]]; then
    ln -s "$root/$dir" "$stage/$dir"
  fi
done
cp "$root/research/endgames/verify_interrupt_the_coil_native.rs" "$stage/examples/verify_interrupt_the_coil_native.rs"
cp "$root/Cargo.lock" "$stage/Cargo.lock"
sed 's|^ninjask = .*|ninjask = { path = "ninjask" }|' "$root/Cargo.toml" > "$stage/Cargo.toml"
CARGO_TARGET_DIR="$root/.cache/endgames/discarded-draw-equivalence/target" \
  CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 \
  cargo build --offline --release --manifest-path "$stage/Cargo.toml" --example verify_interrupt_the_coil_native
