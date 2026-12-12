#!/usr/bin/env bash
set -euo pipefail

source "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/server-common.sh"

if ! server_is_running; then
    rm -f -- "$PID_FILE"
    echo "실행 중인 관리 대상 서버가 없습니다."
    exit 0
fi

kill "$pid"
for ((i = 0; i < 100; i++)); do
    if ! server_is_running; then
        rm -f -- "$PID_FILE"
        echo "서버가 정지되었습니다 (PID: $pid)."
        exit 0
    fi
    sleep 0.1
done

echo "서버가 정지되지 않았습니다 (PID: $pid)." >&2
exit 1
