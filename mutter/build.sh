#!/bin/sh
set -eu

mode=$1
descriptor=$2
screenveil=$3
project=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
stock_version=42.9-0ubuntu9

if [ ! -f "$descriptor" ]; then
    printf '%s\n' 'Set MUTTER_DSC to the Ubuntu mutter_42.9-0ubuntu9.dsc source descriptor.' >&2
    exit 2
fi
descriptor=$(realpath -- "$descriptor")

prepare_source() {
    dpkg-source -x "$descriptor" "$1"
    actual=$(dpkg-parsechangelog -l "$1/debian/changelog" -S Version)
    if [ "$actual" != "$stock_version" ]; then
        printf 'Expected Mutter source version %s, got %s.\n' "$stock_version" "$actual" >&2
        return 1
    fi
    if [ -n "$screenveil" ]; then
        sh "$screenveil/mutter/apply.sh" "$1"
    fi
    for change in "$project"/mutter/patches/*.patch; do
        patch --directory "$1" --strip 1 --batch --forward --fuzz 0 --input "$change"
    done
}

if [ "$mode" = compile ]; then
    mkdir -p -- "$project/target"
    work=$(mktemp -d "$project/target/mutter.XXXXXX")
    printf 'Mutter build directory: %s\n' "$work"
    prepare_source "$work/source"
    meson setup "$work/build" "$work/source" -Dtests=false -Dintrospection=false
    meson compile -C "$work/build"
    exit 0
fi

if [ "$mode" != package ]; then
    printf 'Unknown Mutter build mode: %s\n' "$mode" >&2
    exit 2
fi

suffix=amdcolor1
source_hash=$(sha256sum <"$descriptor")
amd_inputs=$(cd -- "$project" && sha256sum mutter/build.sh mutter/patches/*.patch)
screenveil_inputs=
if [ -n "$screenveil" ]; then
    suffix=screenveil+$suffix
    screenveil_inputs=$(
        cd -- "$screenveil/mutter" &&
        sha256sum apply.sh patches/*.patch native/meta-screenveil.c native/meta-screenveil.h \
            native/screenveil-bridge.cpp native/screenveil-bridge.h native/screenveil-rules.hpp
    )
fi
fingerprint=$(printf '%s\n' "$source_hash" "$amd_inputs" "$screenveil_inputs" | sha256sum)
version=$stock_version+$suffix.$(printf '%.12s' "$fingerprint")
architecture=$(dpkg --print-architecture)
destination=$project/target/mutter-packages
output=$destination/${version}_$architecture
runtime_packages='mutter mutter-common libmutter-10-0 gir1.2-mutter-10'

archive_name() {
    if [ "$1" = mutter-common ]; then
        printf '%s_%s_all.deb' "$1" "$version"
    else
        printf '%s_%s_%s.deb' "$1" "$version" "$architecture"
    fi
}

verify_packages() {
    for package in $runtime_packages; do
        archive=$1/$(archive_name "$package")
        [ -f "$archive" ] || return 1
        actual=$(dpkg-deb --show '--showformat=${Package}\n${Version}\n${Architecture}' "$archive") || return 1
        case "$package" in
            mutter-common) expected_architecture=all ;;
            *) expected_architecture=$architecture ;;
        esac
        expected=$(printf '%s\n' "$package" "$version" "$expected_architecture")
        [ "$actual" = "$expected" ] || return 1
    done
}

if verify_packages "$output"; then
    printf 'Verified Mutter packages already exist in %s.\n' "$output"
    exit 0
fi

mkdir -p -- "$destination"
work=$(mktemp -d "$destination/.build.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
prepare_source "$work/source"

(
    cd -- "$work/source"
    {
        printf 'mutter (%s) jammy; urgency=medium\n\n' "$version"
        printf '  * Apply the AMD Driver Ubuntu display color patches.\n'
        if [ -n "$screenveil" ]; then
            printf '  * Include the ScreenVeil monitor capture patches.\n'
        fi
        printf '\n -- AMD Driver Ubuntu <amd-driver-ubuntu@localhost>  %s\n\n' "$(date -R)"
        cat debian/changelog
    } >debian/changelog.amd-color
    mv -- debian/changelog.amd-color debian/changelog

    if [ -n "$screenveil" ]; then
        grep -q '^ clutter_stage_set_key_focus@Base ' debian/libmutter-10-0.symbols
        sed -i "/^ clutter_stage_set_key_focus@Base /i\\ clutter_stage_set_capture_actor_filter@Base $version" \
            debian/libmutter-10-0.symbols
    fi

    DEB_BUILD_OPTIONS="${DEB_BUILD_OPTIONS:+$DEB_BUILD_OPTIONS }nocheck" dpkg-buildpackage -b -us -uc
)

if ! verify_packages "$work"; then
    printf 'Mutter packaging did not produce the expected matched set for %s (%s).\n' \
        "$version" "$architecture" >&2
    exit 1
fi

mkdir -- "$work/runtime"
for package in $runtime_packages; do
    archive=$(archive_name "$package")
    mv -- "$work/$archive" "$work/runtime/$archive"
done
if ! mv -T -- "$work/runtime" "$output"; then
    verify_packages "$output" || exit 1
fi
printf 'Verified Mutter packages in %s.\n' "$output"
