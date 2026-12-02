#!/bin/sh
set -eu

release_dir=$1
desktop_entry=$2
bin_dir=$HOME/.local/bin

case ${XDG_DATA_HOME:-} in
    /*) data_dir=$XDG_DATA_HOME ;;
    *) data_dir=$HOME/.local/share ;;
esac

desktop_executable=$bin_dir/amd-driver-desktop
case "$desktop_executable" in
    /*=*) printf '%s\n' 'The desktop executable path cannot contain an equal sign.' >&2; exit 1 ;;
    /*) ;;
    *) printf '%s\n' 'HOME must be an absolute path.' >&2; exit 1 ;;
esac

applications_dir=$data_dir/applications
install -d -- "$bin_dir" "$applications_dir"
launcher_stage=$(mktemp "$applications_dir/.amd-driver-ubuntu.XXXXXX")
trap 'rm -f -- "$launcher_stage"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

escaped_executable=$(printf '%s' "$desktop_executable" |
    sed -e 's/\\/\\\\\\\\/g' -e 's/["$`]/\\\\&/g' -e 's/%/%%/g')
AMD_DRIVER_DESKTOP_EXEC="$escaped_executable" awk '
    /^Exec=/ { printf "Exec=\"%s\"\n", ENVIRON["AMD_DRIVER_DESKTOP_EXEC"]; next }
    { print }
' "$desktop_entry" >"$launcher_stage"

install -m 0755 -- "$release_dir/amd-driver-desktop" "$release_dir/amd-driverctl" "$bin_dir/"
chmod 0644 "$launcher_stage"
mv -T -- "$launcher_stage" "$applications_dir/$(basename -- "$desktop_entry")"
