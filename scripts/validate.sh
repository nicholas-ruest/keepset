#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p evidence/runtime
out=evidence/runtime
sha=$(git rev-parse HEAD)
status=$(git status --porcelain=v1)
printf '{"sha":"%s","clean":%s}\n' "$sha" "$(if [[ -z "$status" ]]; then printf true; else printf false; fi)" > "$out/revision.json"
if [[ -n "$status" ]]; then
  printf '%s\n' "$status" >&2
  exit 1
fi

step() {
  local name=$1
  shift
  printf '%s\n' "$name"
  if "$@" > "$out/$name.log" 2>&1; then
    tail -n 3 "$out/$name.log" | cut -c 1-400
  else
    tail -n 70 "$out/$name.log" | cut -c 1-1000 >&2
    return 1
  fi
}

step fmt cargo fmt --all -- --check
step clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
step rust-tests cargo test --locked --workspace --all-features
step release cargo build --locked --workspace --all-features --release
step rust-docs env RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps
step package-layout cargo package --locked --workspace --list
git archive --format=tar.gz --prefix=keepset/ "$sha" -o "$out/keepset-source.tar.gz"
archive_root=$(mktemp -d)
trap 'rm -rf "$archive_root"' EXIT
tar -xzf "$out/keepset-source.tar.gz" -C "$archive_root"
step workspace-package env CARGO_TARGET_DIR="$PWD/target" cargo check --workspace --all-features --locked --offline --manifest-path "$archive_root/keepset/Cargo.toml"
test -f "$archive_root/keepset/crates/ranking/vendor/ruview/LICENSE"
if rg -n '\bunsafe\s*(\{|fn|impl|extern)' crates -g '*.rs'; then
  echo 'first-party or integrated source used unsafe Rust' >&2
  exit 1
fi
step rustsec cargo audit --deny warnings
step benchmark cargo run --quiet --locked -p keepset-bench
cp "$out/benchmark.log" "$out/benchmark.json"
cmp "$out/benchmark.json" evidence/benchmark.json
step frozen-install npm ci --prefix frontend --no-audit
step wasm wasm-pack build crates/wasm --target web --release --out-dir ../../frontend/src/wasm --no-opt --locked
step types npm run typecheck --prefix frontend
step lint npm run lint --prefix frontend
step frontend-tests npm run test --prefix frontend
step build npm run build --prefix frontend
step npm-audit npm audit --omit=dev --prefix frontend
cargo run --quiet --locked -p keepset-contract --bin contract > "$out/contract.ts"
diff -u frontend/src/generated/contract.ts "$out/contract.ts"
cargo run --quiet --locked -p keepset-sample --bin example > "$out/sample.json"
cmp docs/sample.json "$out/sample.json"
step inventories python3 scripts/inventory.py
for svg in docs/assets/*.svg; do xmllint --noout "$svg"; done
python3 scripts/inventory.py language > "$out/language.json"
cp "$out/revision.json" dist/revision.json
touch dist/.nojekyll
step browser npm run e2e --prefix frontend
shasum -a 256 "$out/"*.png "$out/"*.json "$out/"keepset-source.tar.gz dist/index.html dist/assets/* > "$out/sha256.txt"
git diff --check HEAD
test -z "$(git status --porcelain=v1)"
