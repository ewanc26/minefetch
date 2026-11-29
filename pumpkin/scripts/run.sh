#!/bin/sh
# Runtime launcher for the Pumpkin implementation of Minefetch.
# Keeps the shared core's host.json snapshot fresh while Pumpkin runs.
set -eu

cd "$(dirname "$0")"

DATA_DIR=${MINEFETCH_SNAPSHOT_DIR:-plugins/data/pumpkin_fastfetch}
COLLECTOR=${MINEFETCH_COLLECTOR:-../core/update-sysinfo.sh}
WATCHER=${MINEFETCH_WATCHER:-../core/sysinfo-watcher.sh}
PUMPKIN_BIN=${PUMPKIN_BIN:-../Pumpkin/target/release/pumpkin}

mkdir -p "$DATA_DIR"

# Initial snapshot, then a periodic refresh. The watcher also handles an
# external .refresh trigger using the same core collector.
"$COLLECTOR" "$DATA_DIR" >/dev/null 2>&1 || true
(
    while :; do
        sleep 60
        "$COLLECTOR" "$DATA_DIR" >/dev/null 2>&1 || true
    done
) &
UPDATER_PID=$!
"$WATCHER" "$DATA_DIR" >/dev/null 2>&1 || true &
WATCHER_PID=$!

"$PUMPKIN_BIN" "$@" &
PUMPKIN_PID=$!

cleanup() {
    kill "$UPDATER_PID" 2>/dev/null || true
    kill "$WATCHER_PID" 2>/dev/null || true
    kill "$PUMPKIN_PID" 2>/dev/null || true
    wait "$UPDATER_PID" 2>/dev/null || true
    wait "$WATCHER_PID" 2>/dev/null || true
    wait "$PUMPKIN_PID" 2>/dev/null || true
}
trap cleanup INT TERM

set +e
wait "$PUMPKIN_PID"
status=$?
set -e

cleanup
trap - INT TERM
exit "$status"
