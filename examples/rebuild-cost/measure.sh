#!/usr/bin/env bash
# For each shape in OUT_DIR (from generate.py): build, edit one private
# function in the engine, rebuild, and count which workspace crates cargo
# recompiled. Also shows whether testing one feature compiles the engine.
set -euo pipefail
out=${1:?usage: measure.sh OUT_DIR}

rebuilt() { # crates cargo did not consider fresh
  cargo build -q --message-format=json 2>/dev/null \
    | jq -r 'select(.reason=="compiler-artifact" and .fresh==false) | .target.name' | sort -u
}

for shape in facade services; do
  cd "$out/$shape"
  cargo build -q 2>/dev/null
  engine_src=$(ls -d engine/src/lib.rs transport-engine/src/lib.rs 2>/dev/null | head -1 || true)
  sed -i 's/wrapping_mul(\([0-9]*\))/wrapping_mul(\1 + 1)/' "$engine_src"
  list=$(rebuilt)
  total=$(cargo metadata --no-deps --format-version 1 | jq '.packages | length')
  engine_in_feat_test=$(cargo tree -q -p feat1 -e normal,dev --prefix none | grep -cE '^(engine|transport-engine) ' || true)
  echo "== $shape: $(echo "$list" | grep -c .) of $total workspace crates rebuilt after a private edit in the engine"
  echo "   rebuilt: $(echo $list | tr '\n' ' ')"
  echo "   \`cargo test -p feat1\` compiles the engine: $([ "$engine_in_feat_test" -gt 0 ] && echo yes || echo no)"
done
