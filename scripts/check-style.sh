#!/usr/bin/env bash
# Mechanical style checks for the Haiku Craft workspace.
#
# Enforces the code rules from the user's agent guidelines:
#   - lines of at most 77 characters in .rs and .toml files
#   - two-space indentation, no tab characters in .rs files
#   - no em dashes anywhere in source, config, or scripts
#   - the five section banners, in order, in every .rs file
#   - no todo!, unimplemented!, or dbg! anywhere (no silent stubs)
#
# Exits with status 1 when any fatal check fails.

set -u
export LC_ALL=C

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 2

EM_DASH="$(printf '\342\200\224')"
DASH_LINE="// $(printf -- '-%.0s' $(seq 1 74))"
FAILED=0

report() {
  echo "FAIL: $1"
  FAILED=1
}

SOURCES=$(find crates -name '*.rs' -not -path '*/target/*' 2>/dev/null | sort)
CONFIGS=$(find . -name 'Cargo.toml' -not -path './target/*' \
  -not -path './tmp/*' 2>/dev/null | sort)
SCRIPTS=$(find scripts -name '*.sh' 2>/dev/null | sort)

# 1. Line length, 77 characters maximum.
LONG=$(for f in $SOURCES $CONFIGS; do
  awk -v f="$f" 'length($0) > 77 {
    printf "%s:%d (%d chars)\n", f, FNR, length($0) }' "$f"
done)
if [ -n "$LONG" ]; then
  report "lines longer than 77 characters:"
  echo "$LONG"
fi

# 2. No tab characters in Rust sources.
TABS=$(for f in $SOURCES; do
  grep -nP '\t' "$f" | sed "s|^|$f:|"
done)
if [ -n "$TABS" ]; then
  report "tab characters found (use two spaces):"
  echo "$TABS"
fi

# 3. No em dashes in any tracked source, config, or script.
EMS=$(grep -rnF "$EM_DASH" $SOURCES $CONFIGS $SCRIPTS \
  README.md docs 2>/dev/null)
if [ -n "$EMS" ]; then
  report "em dashes found:"
  echo "$EMS"
fi

# 4. Section banners: Imports, Constants, Types, Implementation, Tests,
#    in that order, each framed by dash lines of 77 characters.
for f in $SOURCES; do
  awk -v f="$f" -v dash="$DASH_LINE" '
    BEGIN {
      n = split("Imports Constants Types Implementation Tests", want, " ")
      k = 1
      pending = 0
      bad = 0
    }
    {
      line = $0
      if (pending) {
        if (line == dash) {
          k++
        } else {
          printf "%s:%d: banner for %s is not framed\n", f, FNR, title
          bad = 1
        }
        pending = 0
        next
      }
      if (line ~ /^\/\/ [A-Za-z]+$/ && prev == dash) {
        title = substr(line, 4)
        if (k > n) {
          printf "%s:%d: extra banner %s\n", f, FNR, title
          bad = 1
        } else if (title != want[k]) {
          printf "%s:%d: banner %s found, %s expected\n",
            f, FNR, title, want[k]
          bad = 1
        } else {
          pending = 1
        }
      }
      prev = line
    }
    END {
      if (k <= n && !bad) {
        printf "%s: missing banner %s\n", f, want[k]
        bad = 1
      }
      exit bad
    }
  ' "$f" || FAILED=1
done

# 5. Forbidden placeholders: stubs and debugging leftovers.
#    grep must never run without file operands, or it searches the
#    whole working tree, so each grep below is guarded.
if [ -n "$SOURCES" ]; then
  STUBS=$(grep -nE 'todo!\(|unimplemented!\(|dbg!\(' $SOURCES \
    2>/dev/null)
  if [ -n "$STUBS" ]; then
    report "stubs or debug macros found:"
    echo "$STUBS"
  fi
fi

# 6. Warnings that need a human look (not fatal): silent fallbacks.
if [ -n "$SOURCES" ]; then
  FALLBACKS=$(grep -nE 'unwrap_or_default\(|unwrap_or\(|let _ =' \
    $SOURCES 2>/dev/null)
  if [ -n "$FALLBACKS" ]; then
    echo "WARN: possible silent fallbacks, review each one:"
    echo "$FALLBACKS"
  fi
fi

if [ "$FAILED" -eq 0 ]; then
  COUNT=$(printf '%s\n' "$SOURCES" | grep -c '\.rs$')
  echo "style: all checks passed ($COUNT source files)"
  exit 0
fi
exit 1
