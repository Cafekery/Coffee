#!/bin/bash
# macOS bash 3.2. All data arrives as arguments, never as executable text.
set -u
export LC_ALL=C
mode=$1
pid=$2
started=$3
app=$4
backup=$5
status=$6
failed=$7
build=$8
fifo=$9
identity=${10}
timeout=${11}
opener=${12}
record=${13}
executable_name=${14}
before=''

mark() {
    printf '%s\n' "$1" > "$status.watcher"
    /bin/mv -f "$status.watcher" "$status"
}
quiet() {
    case "$1" in
        healthy|failed|quit) exit 0 ;;
    esac
}
bundle_processes() {
    /bin/ps -axww -o pid=,comm= 2>/dev/null | while read -r candidate executable; do
        [ "$executable" = "$app/Contents/MacOS/$executable_name" ] || continue
        when=$(/bin/ps -p "$candidate" -o lstart= 2>/dev/null) || continue
        printf '%s %s\n' "$candidate" "$when"
    done
}
resolve_process() {
    fallback=no
    can_kill=yes
    if [ "$mode" != restart ]; then return; fi
    pid=0
    started=''
    if { IFS= read -r pid && IFS= read -r started; } 2>/dev/null < "$identity" && [ -n "$started" ]; then
        case "$pid" in ''|*[!0-9]*|0|1) ;; *) return ;; esac
    fi
    pid=0
    started=''
    can_kill=no
    while IFS= read -r line; do
        [ -n "$line" ] || continue
        when=${line#* }
        candidate=${line%% *}
        if [ "$pid" = 0 ]; then pid=$candidate; started=$when; fallback=yes; fi
        already=no
        while IFS= read -r prior; do
            if [ "$prior" = "$line" ]; then already=yes; break; fi
        done <<< "$before"
        if [ "$already" = no ]; then pid=$candidate; started=$when; fallback=yes; can_kill=yes; return; fi
    done <<< "$(bundle_processes)"
}
process_alive() {
    case "$pid" in ''|*[!0-9]*|0|1) return 1 ;; esac
    now=$(/bin/ps -p "$pid" -o lstart= 2>/dev/null) || return 1
    if [ -z "$now" ] || [ "$now" != "$started" ]; then return 1; fi
    if [ "$fallback" = yes ]; then
        executable=$(/bin/ps -ww -p "$pid" -o comm= 2>/dev/null) || return 1
        case "$executable" in "$app"/Contents/MacOS/*) ;; *) return 1 ;; esac
    fi
    return 0
}
message=''
if IFS= read -r message; then
    quiet "$message"
    if [ "$message" != arm ]; then exit 1; fi
else
    message=crash
fi
if [ "$message" = arm ] && [ "$mode" = restart ]; then
    message=''
    if IFS= read -r message; then quiet "$message"; fi
    exec 3<> "$fifo"
    before=$(bundle_processes)
    "$opener" -n --env "COFFEE_UPDATE_PENDING=$record" "$app" >/dev/null 2>&1
    exec 0<&3
fi
if [ "$message" = arm ] || [ "$mode" = restart ]; then
    while :; do
        message=''
        if IFS= read -r -t "$timeout" message; then
            quiet "$message"
            if [ "$message" = hold ]; then
                while :; do
                    message=''
                    if [ "$mode" = restart ]; then IFS= read -r -t "$timeout" message
                    else IFS= read -r message; fi
                    read_status=$?
                    if [ "$read_status" -eq 0 ]; then
                        quiet "$message"
                        if [ "$message" != hold ]; then break; fi
                    else
                        if [ "$mode" != restart ]; then break 2; fi
                        resolve_process
                        if ! process_alive; then break 2; fi
                    fi
                done
            fi
        else
            break
        fi
    done
fi
if [ -f "$status" ]; then
    message=''
    IFS= read -r message < "$status" || :
    quiet "$message"
    if [ "$message" = prepared ]; then exit 0; fi
fi
resolve_process
if [ "$can_kill" = yes ] && process_alive; then /bin/kill -KILL "$pid" 2>/dev/null || :; fi
printf '%s\n' "$build" >> "$failed"
mark rolled-back
if [ "$mode" != hot ] && [ -d "$backup" ]; then
    "$opener" -n --env "COFFEE_UPDATE_RECOVERY=$record" "$backup" >/dev/null 2>&1
else
    "$opener" -n "$app" >/dev/null 2>&1
fi
