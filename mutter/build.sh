#!/bin/sh
set -eu

mode=$1
project=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
fork_version=42.9-0ubuntu9-base
checkout=$project/mutter/subprojects/mutter
wrap=$project/mutter/subprojects/mutter.wrap
revision=$(sed -n 's/^revision = //p' "$wrap")
url=$(sed -n 's/^url = //p' "$wrap")

case "$revision" in
    *[!0-9a-f]*) revision= ;;
esac
if [ "${#revision}" -ne 40 ] || [ -z "$url" ]; then
    printf '%s\n' 'The Mutter wrap must specify a repository URL and a full commit SHA.' >&2
    exit 2
fi

prepare_source() {
    mkdir -- "$1"
    (
        exec 9>>"$project/target/.mutter-fetch.lock"
        flock 9
        if [ ! -e "$checkout" ] && [ ! -L "$checkout" ]; then
            meson subprojects download --sourcedir "$project/mutter" mutter
        fi
        if [ -L "$checkout" ] || [ -L "$checkout/.git" ] || [ ! -d "$checkout/.git" ] ||
            [ "$(git -C "$checkout" config --local --get remote.origin.url)" != "$url" ]; then
            printf 'Expected the Meson Mutter checkout of %s at %s.\n' "$url" "$checkout" >&2
            exit 1
        fi
        if ! git -C "$checkout" cat-file -e "$revision^{commit}" 2>/dev/null; then
            git -C "$checkout" fetch --depth=1 --no-tags origin "$revision"
        fi
        if [ "$(git -C "$checkout" rev-parse --verify "$revision^{commit}")" != "$revision" ]; then
            printf 'Expected Mutter commit %s.\n' "$revision" >&2
            exit 1
        fi
        git -C "$checkout" archive --format=tar --output="$work/fork.tar" "$revision"
    )
    tar -xf "$work/fork.tar" -C "$1"
    rm -- "$work/fork.tar"

    actual=$(dpkg-parsechangelog -l "$1/debian/changelog" -S Version)
    if [ "$actual" != "$fork_version" ]; then
        printf 'Expected Mutter fork version %s, got %s at %s.\n' \
            "$fork_version" "$actual" "$revision" >&2
        return 1
    fi
    printf 'Preparing Mutter %s from commit %s.\n' "$fork_version" "$revision"
    dpkg-source --before-build "$1"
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

case "$mode" in
    package|install) ;;
    *)
        printf 'Unknown Mutter build mode: %s\n' "$mode" >&2
        exit 2
        ;;
esac

build_inputs=$(
    cd -- "$project" &&
    sha256sum mutter/build.sh mutter/meson.build mutter/subprojects/mutter.wrap
)
fingerprint=$(printf '%s\n' "$revision" "$build_inputs" | sha256sum)
version=$fork_version+amdcolor1.$(printf '%.12s' "$fingerprint")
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

install_packages() {
    if [ "$mode" = install ]; then
        set --
        for package in $runtime_packages; do
            set -- "$@" "$output/$(archive_name "$package")"
        done
        sudo apt-get --no-remove install "$@"
    fi
}

if verify_packages "$output"; then
    printf 'Verified Mutter packages already exist in %s.\n' "$output"
    install_packages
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
        printf '  * Package the shared Mutter fork with Display Color and ScreenVeil.\n'
        printf '\n -- AMD Driver Ubuntu <amd-driver-ubuntu@localhost>  %s\n\n' "$(date -R)"
        cat debian/changelog
    } >debian/changelog.amd-color
    mv -- debian/changelog.amd-color debian/changelog

    DEB_BUILD_OPTIONS="${DEB_BUILD_OPTIONS:+$DEB_BUILD_OPTIONS }nocheck" \
        dpkg-buildpackage -b -us -uc --source-option=--no-unapply-patches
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
install_packages
