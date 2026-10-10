#!/usr/bin/env bash
set -euo pipefail
for i in $(seq 1 520); do
  if (( i % 50 == 0 )); then
    printf '\033[33m[WARN] step %03d: cache miss on seed-pack-%02d (retrying)\033[0m\n' "$i" "$((i % 14 + 1))"
  elif (( i == 487 )) && [[ "${SIMULATE_FAIL:-0}" == "1" ]]; then
    printf '\033[31m[FAIL] test engine::planner::checks_checksum_boundary FAILED (expected 0x4f, got 0x00)\033[0m\n'
  else
    printf '\033[32m[INFO] step %03d: verified fixture blob sha256=%016x\033[0m\n' "$i" "$((i * 2654435761))"
  fi
done
if [[ "${SIMULATE_FAIL:-0}" == "1" ]]; then
  exit 1
fi
