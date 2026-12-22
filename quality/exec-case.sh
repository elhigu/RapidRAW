#!/usr/bin/env bash
set -u
case_dir=$1
shift
profile=$case_dir/profile
export HOME=$profile XDG_CONFIG_HOME=$profile/config XDG_DATA_HOME=$profile/data XDG_CACHE_HOME=$profile/cache
unset WAYLAND_DISPLAY DISPLAY
read -r load_before _ < /proc/loadavg
start=$(date +%s.%N)
xvfb-run -a "$@" > "$case_dir/console.log" 2>&1
rc=$?
end=$(date +%s.%N)
read -r load_after _ < /proc/loadavg
printf 'start %s\nend %s\nexit %s\nload_before %s\nload_after %s\n' "$start" "$end" "$rc" "$load_before" "$load_after" > "$case_dir/timing"
