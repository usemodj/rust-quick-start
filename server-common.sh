#!/usr/bin/env bash

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
SERVER_DIR="$PROJECT_DIR/target/server"
PID_FILE="$SERVER_DIR/server.pid"
LOG_FILE="$SERVER_DIR/server.log"

mkdir -p "$SERVER_DIR"
exec 9>"$SERVER_DIR/server.lock"
flock -x 9

server_process_matches() {
    local boot_id start_time stat
    local -a fields

    [[ -f "$PID_FILE" ]] || return 1
    read -r pid boot_id start_time < "$PID_FILE" || return 1
    [[ "$pid" =~ ^[1-9][0-9]*$ && "$start_time" =~ ^[0-9]+$ ]] || return 1
    [[ "$boot_id" == "$(< /proc/sys/kernel/random/boot_id)" ]] || return 1
    [[ -r "/proc/$pid/stat" ]] || return 1
    stat="$(cat "/proc/$pid/stat" 2>/dev/null)" || return 1
    stat="${stat##*) }"
    read -r -a fields <<< "$stat"
    [[ "${fields[0]:-}" != Z && "${fields[19]:-}" == "$start_time" ]]
}

server_is_running() {
    local exe
    server_process_matches || return 1
    exe="$(readlink "/proc/$pid/exe")" || return 1
    [[ "$exe" == "$PROJECT_DIR/target/debug/rust-quick-start" || "$exe" == "$PROJECT_DIR/target/debug/rust-quick-start (deleted)" ]]
}
