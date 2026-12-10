#!/bin/sh
# Measures workspace line coverage with cargo-llvm-cov and enforces constitution principle X:
# line coverage MUST stay strictly above THRESHOLD percent. Used by CI and locally.
#
# Usage: scripts/coverage.sh [--html]
#   writes target/coverage/lcov.info (and target/coverage/html/ with --html),
#   prints the per-file summary, exits 1 unless coverage > THRESHOLD.
set -eu

THRESHOLD=90

# Files excluded from the measurement. Keep this minimal: only code that needs a real
# terminal and holds no logic. Each excluded file explains why in its header comment.
#   - crates/apollosim/src/main.rs: terminal set-up/restore around app::run.
IGNORE='apollosim/src/main\.rs$'

out=target/coverage
mkdir -p "$out"

cargo llvm-cov --workspace --all-targets --ignore-filename-regex "$IGNORE" \
  --lcov --output-path "$out/lcov.info"
summary=$(cargo llvm-cov report --summary-only --ignore-filename-regex "$IGNORE")
if [ "${1:-}" = "--html" ]; then
  cargo llvm-cov report --html --output-dir "$out" --ignore-filename-regex "$IGNORE"
  echo "HTML report: $out/html/index.html"
fi

# Total line coverage from the lcov report (sum of hit lines / sum of instrumented lines).
percent=$(awk -F: '/^LF:/ { found += $2 } /^LH:/ { hit += $2 }
  END { if (found == 0) print "0.00"; else printf "%.2f", hit * 100 / found }' "$out/lcov.info")
if awk -v p="$percent" -v t="$THRESHOLD" 'BEGIN { exit !(p > t) }'; then
  verdict=pass
else
  verdict=fail
fi

printf '%s\n\ncoverage: %s%% (threshold > %s%%) — %s\n' "$summary" "$percent" "$THRESHOLD" "$verdict"

if [ -n "${GITHUB_OUTPUT:-}" ]; then
  echo "percent=$percent" >> "$GITHUB_OUTPUT"
fi
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  {
    echo "## Coverage: $percent% (threshold > $THRESHOLD%) — $verdict"
    echo
    echo '```text'
    echo "$summary"
    echo '```'
  } >> "$GITHUB_STEP_SUMMARY"
fi

[ "$verdict" = pass ]
