#!/bin/sh
# Installs reqmd, the latest release or the version named:
#
#   curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sh
#   curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sh -s -- v1.2.3
#
# REQMD_INSTALL_DIR is where reqmd goes (default ~/.local/bin).
# REQMD_RELEASES points at other releases, for the tests.
set -eu

fail() {
    echo "install.sh: $1" >&2
    exit 1
}

# Called in the last line, so a script cut off while downloading runs nothing.
main() {
    version=${1:-latest}
    releases=${REQMD_RELEASES:-https://github.com/elnebuloso/reqmd/releases}
    name=reqmd-linux-x86_64

    system="$(uname -s) $(uname -m)"
    [ "$system" = "Linux x86_64" ] || fail "reqmd is built for Linux x86_64 only, not for $system"

    if [ "$version" = latest ]; then
        url=$releases/latest/download/$name
    else
        version=${version#v}
        echo "$version" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+' ||
            fail "the version must look like v1.2.3 or latest, not $1"
        url=$releases/download/v$version/$name
    fi

    dir=${REQMD_INSTALL_DIR:-$HOME/.local/bin}
    mkdir -p "$dir"

    expected=$(curl -fsSL "$url.sha256") || fail "could not download $url.sha256, is the version right?"
    # Beside the old binary and renamed over it once it is checked, so a failure never touches the old one.
    new=$dir/.reqmd.new
    curl -fsSL -o "$new" "$url" || fail "could not download $url"
    actual=$(sha256sum <"$new")
    [ "${actual%% *}" = "${expected%% *}" ] ||
        fail "the download does not match its checksum, nothing was installed"
    chmod 755 "$new"
    mv -f "$new" "$dir/reqmd"
    echo "installed $("$dir/reqmd" --version) as $dir/reqmd"

    found=$(command -v reqmd || true)
    if [ -z "$found" ]; then
        echo "note: $dir is not in your PATH" >&2
    elif [ "$found" != "$dir/reqmd" ]; then
        echo "note: \`reqmd\` still runs $found, which comes first in your PATH" >&2
    fi
}

main "$@"
