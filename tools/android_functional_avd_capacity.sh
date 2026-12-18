#!/usr/bin/env bash
# Only the two API 35 UI smoke jobs use this; keep performance profiles fixed.
set -euo pipefail
cores=$(nproc)
available_kib=$(awk '$1=="MemAvailable:" && $3=="kB" { print $2 }' /proc/meminfo)
printf 'Functional AVD host: nproc=%s MemAvailable=%s KiB\n' "$cores" "${available_kib:-unknown}"
if [[ $cores =~ ^[0-9]+$ && $available_kib =~ ^[0-9]+$ ]] &&
    (( cores >= 4 && available_kib >= 8 * 1024 * 1024 )); then
    # Reserve at least half of the available RAM for the host and renderer.
    printf 'cores=4\nram=4096M\n' >> "${GITHUB_OUTPUT:?missing Actions output file}"
    echo 'API 35 functional AVD requested: 4 cores, 4096M RAM'
else
    echo 'API 35 functional AVD: keep default 2 cores and image RAM'
fi
