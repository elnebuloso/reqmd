#!/bin/sh
# Runs scripts/install.sh against made-up releases in target/, read through file:// URLs.
set -eu
cd "$(dirname "$0")/.."

scratch=$PWD/target/test-install
name=reqmd-linux-x86_64
bin=$scratch/bin

release() {
    mkdir -p "$scratch/releases/$1"
    printf '#!/bin/sh\necho "reqmd %s"\n' "$2" >"$scratch/releases/$1/$name"
    (cd "$scratch/releases/$1" && sha256sum "$name" >"$name.sha256")
}
release latest/download 1.3.0
release download/v1.2.3 1.2.3
release download/v9.9.9 9.9.9
echo "# tampered" >>"$scratch/releases/download/v9.9.9/$name"

fake() {
    mkdir -p "$scratch/$1"
    printf '#!/bin/sh\n%s\n' "$3" >"$scratch/$1/$2"
    chmod 755 "$scratch/$1/$2"
}
# The system is pinned, so the tests give the same result everywhere.
# shellcheck disable=SC2016
fake linux uname '[ "$1" = -s ] && echo Linux || echo x86_64'
# shellcheck disable=SC2016
fake mac uname '[ "$1" = -s ] && echo Darwin || echo arm64'
fake old reqmd 'echo "reqmd 0.1.0"'

failed=0
# expect <exit code> <part of the output> <first PATH entries> [arguments for install.sh]
expect() {
    code=$1 text=$2 path=$3
    shift 3
    status=0
    out=$(PATH="$path:/usr/bin:/bin" REQMD_RELEASES="file://$scratch/releases" \
        REQMD_INSTALL_DIR="$bin" sh scripts/install.sh "$@" 2>&1) || status=$?
    case $out in *"$text"*) found=yes ;; *) found=no ;; esac
    if [ "$status" != "$code" ] || [ "$found" = no ]; then
        echo "FAILED: install.sh $* gave $status, expected $code and '$text':"
        echo "$out"
        failed=1
    fi
}

expect 0 "installed reqmd 1.3.0 as $bin/reqmd" "$scratch/linux:$bin"
expect 0 "installed reqmd 1.3.0" "$scratch/linux:$bin" latest
expect 0 "installed reqmd 1.2.3" "$scratch/linux:$bin" 1.2.3
expect 0 "installed reqmd 1.2.3" "$scratch/linux:$bin" v1.2.3
expect 0 "note: $bin is not in your PATH" "$scratch/linux" v1.2.3
expect 0 "still runs $scratch/old/reqmd" "$scratch/linux:$scratch/old:$bin" v1.2.3

expect 1 "is the version right?" "$scratch/linux:$bin" v2.0.0
expect 1 "does not match its checksum" "$scratch/linux:$bin" v9.9.9
expect 1 "must look like v1.2.3 or latest, not banana" "$scratch/linux:$bin" banana
expect 1 "Linux x86_64 only, not for Darwin arm64" "$scratch/mac:$bin"
if [ "$("$bin/reqmd")" != "reqmd 1.2.3" ]; then
    echo "FAILED: a failed installation replaced the installed reqmd"
    failed=1
fi

[ "$failed" = 0 ] && echo "install.sh: all cases passed"
exit "$failed"
