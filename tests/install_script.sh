#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

mkdir -p "$TMP/pkg/airlang-test/bin" "$TMP/pkg/airlang-test/stdlib" "$TMP/fakebin" "$TMP/home"
printf '#!/bin/sh\necho "air test"\n' > "$TMP/pkg/airlang-test/bin/air"
printf '#!/bin/sh\necho "wind test"\n' > "$TMP/pkg/airlang-test/bin/wind"
chmod +x "$TMP/pkg/airlang-test/bin/air" "$TMP/pkg/airlang-test/bin/wind"
printf 'io test\n' > "$TMP/pkg/airlang-test/stdlib/io.air"
tar -czf "$TMP/complete.tar.gz" -C "$TMP/pkg" airlang-test

cat > "$TMP/fakebin/curl" <<'EOF'
#!/bin/sh
out=
while [ "$#" -gt 0 ]; do
    if [ "$1" = "-o" ]; then
        out=$2
        shift 2
    else
        shift
    fi
done
cp "$FAKE_ARCHIVE" "$out"
EOF
chmod +x "$TMP/fakebin/curl"

run_installer() {
    PATH="$TMP/fakebin:/usr/bin:/bin" \
    FAKE_ARCHIVE="$1" \
    HOME="$TMP/home" \
    AIRLANG_HOME="$TMP/sdk" \
        sh "$ROOT/install.sh"
}

run_installer "$TMP/complete.tar.gz"
test -x "$TMP/sdk/bin/air"
test -x "$TMP/sdk/bin/wind"
test -f "$TMP/sdk/stdlib/io.air"
test "$("$TMP/sdk/bin/air" version)" = "air test"
test "$("$TMP/sdk/bin/wind" version)" = "wind test"

rm "$TMP/pkg/airlang-test/bin/wind"
tar -czf "$TMP/incomplete.tar.gz" -C "$TMP/pkg" airlang-test
rm -rf "$TMP/sdk"
if run_installer "$TMP/incomplete.tar.gz"; then
    echo "archive incomplète acceptée" >&2
    exit 1
fi
test ! -e "$TMP/sdk/bin/air"
