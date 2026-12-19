#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p coverage
eval "$(cargo llvm-cov show-env --sh)"
test -n "${LLVM_PROFILE_FILE:?}"
cargo llvm-cov clean --workspace
cargo test --workspace --locked
cargo build --locked -p installapps
export INSTALLAPPS_BIN="${CARGO_TARGET_DIR:-$PWD/target}/debug/installapps"
./scripts/test-e2e.sh
INSTALLAPPS_GUI_V03=1 ./scripts/test-e2e.sh
cargo llvm-cov report --lcov --output-path coverage/workspace.lcov
cargo llvm-cov report | tee coverage/report.txt
awk '
/^SF:/ {part = /\/core\/src\//?"core":/\/infra\/src\//?"infra":/\/desktop\/src\//?"desktop":"other"}
/^LF:/ {lines[part]+=substr($0,4);lines["workspace"]+=substr($0,4)}
/^LH:/ {hit[part]+=substr($0,4);hit["workspace"]+=substr($0,4)}
END {
  goal["core"]=95;goal["infra"]=90;goal["workspace"]=85;goal["desktop"]=0
  for(k in goal){
    if (!lines[k] || !hit[k]) {print k, "sem evidência de execução";bad=1;continue}
    pct=100*hit[k]/lines[k]
    printf "%s %d/%d %.2f%%\n",k,hit[k],lines[k],pct
    if(pct<goal[k])bad=1
  }
  exit bad
}' coverage/workspace.lcov | tee coverage/summary.txt
