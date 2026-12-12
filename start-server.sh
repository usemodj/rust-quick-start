#!/usr/bin/env bash
set -euo pipefail

source "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/server-common.sh"

if server_is_running; then
    echo "서버가 이미 실행 중입니다 (PID: $pid)."
    exit 0
fi

rm -f -- "$PID_FILE"
cd "$PROJECT_DIR"
cargo build --bin rust-quick-start --target-dir "$PROJECT_DIR/target"

"$PROJECT_DIR/target/debug/rust-quick-start" > "$LOG_FILE" 2>&1 9>&- &
pid=$!
if [[ ! -r "/proc/$pid/stat" ]]; then
    wait "$pid" || true
    echo "서버 실행에 실패했습니다. 로그: $LOG_FILE" >&2
    exit 1
fi
stat="$(< "/proc/$pid/stat")"
stat="${stat##*) }"
read -r -a fields <<< "$stat"
if [[ ! "${fields[19]:-}" =~ ^[0-9]+$ ]]; then
    wait "$pid" || true
    echo "서버 실행에 실패했습니다. 로그: $LOG_FILE" >&2
    exit 1
fi
printf '%s %s %s\n' "$pid" "$(< /proc/sys/kernel/random/boot_id)" "${fields[19]}" > "$PID_FILE"

for ((i = 0; i < 100; i++)); do
    if ! server_process_matches; then
        wait "$pid" || true
        rm -f -- "$PID_FILE"
        echo "서버 실행에 실패했습니다. 로그: $LOG_FILE" >&2
        exit 1
    fi
    if server_is_running && grep -q '^Rust Quick Start: http://' "$LOG_FILE"; then
        echo "서버가 시작되었습니다 (PID: $pid)."
        head -n 1 "$LOG_FILE"
        echo "로그: $LOG_FILE"
        exit 0
    fi
    sleep 0.1
done

if server_is_running; then
    kill "$pid"
fi
echo "서버 시작 시간이 초과되었습니다. 로그: $LOG_FILE" >&2
exit 1
