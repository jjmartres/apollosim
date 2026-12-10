#!/bin/sh
# Renders a flat "coverage NN.N%" SVG badge on stdout (no external service).
# Colour: green above 90 (constitution X), yellow above 75, red otherwise.
#
# Usage: scripts/coverage-badge.sh <percent>   e.g. scripts/coverage-badge.sh 93.42 > coverage.svg
set -eu

[ $# -eq 1 ] || { echo "usage: $0 <percent>" >&2; exit 2; }
value=$(awk -v p="$1" 'BEGIN { printf "%.1f%%", p }')
colour=$(awk -v p="$1" 'BEGIN {
  if (p > 90) print "#4c1"; else if (p > 75) print "#dfb317"; else print "#e05d44" }')

lw=61                                   # width of the "coverage" label
vw=$(( ${#value} * 7 + 10 ))            # value width: ~7 px per character + padding
w=$(( lw + vw ))
lx=$(( lw * 5 ))                        # text x positions, scaled by 10
vx=$(( (lw * 2 + vw) * 5 ))

cat <<SVG
<svg xmlns="http://www.w3.org/2000/svg" width="$w" height="20" role="img" aria-label="coverage: $value">
  <title>coverage: $value</title>
  <linearGradient id="s" x2="0" y2="100%"><stop offset="0" stop-color="#bbb" stop-opacity=".1"/><stop offset="1" stop-opacity=".1"/></linearGradient>
  <clipPath id="r"><rect width="$w" height="20" rx="3" fill="#fff"/></clipPath>
  <g clip-path="url(#r)">
    <rect width="$lw" height="20" fill="#555"/>
    <rect x="$lw" width="$vw" height="20" fill="$colour"/>
    <rect width="$w" height="20" fill="url(#s)"/>
  </g>
  <g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="110">
    <text x="$lx" y="150" fill="#010101" fill-opacity=".3" transform="scale(.1)">coverage</text>
    <text x="$lx" y="140" transform="scale(.1)">coverage</text>
    <text x="$vx" y="150" fill="#010101" fill-opacity=".3" transform="scale(.1)">$value</text>
    <text x="$vx" y="140" transform="scale(.1)">$value</text>
  </g>
</svg>
SVG
