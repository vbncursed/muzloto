#!/bin/bash
# Exercise the release switch in a temporary directory, without Docker or SSH.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cd "$(dirname "$0")"
sed -e "s|^base=.*|base=$tmp|" -e "s|^export PATH=|export PATH=$tmp:|" deploy.sh > "$tmp/deploy"
cd "$tmp"
export tip=1111111111111111111111111111111111111111
mkdir -p "releases/$tip" media
echo POSTGRES_PASSWORD=test > .env
echo '[]' > media/playlist.json
echo 08c6412 > REVISION
printf '#!/bin/sh\nexit 0\n' > flock
printf '#!/bin/sh\necho "$tip refs/heads/main"\n' > git
cat > docker <<'DOCKER'
#!/bin/sh
echo "$*" >> calls
case "$*" in
  *production.yaml*up*) exit "${fail_up:-0}" ;;
esac
DOCKER
cat > curl <<'CURL'
#!/bin/sh
echo '{"ready":true}'
CURL
chmod +x flock git docker curl

result=0
bash deploy <<< invalid || result=$?
test "$result" = 64
result=0
bash deploy <<< 0000000000000000000000000000000000000000 2> rejection || result=$?
test "$result" = 1
grep -q 'main has moved' rejection
test ! -e calls
if fail_up=1 bash deploy <<< "$tip"; then exit 1; fi
grep -q 'compose.override.yaml up' calls
test "$(cat REVISION)" = 08c6412
bash deploy <<< "$tip"
test "$(cat REVISION)" = "$tip"
bash deploy <<< "$tip"
test "$(grep -c ' build$' calls)" -eq 2
echo "Invalid input, stale revision, rollback, deployment and retry passed"
