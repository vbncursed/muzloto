#!/bin/bash
# Installed by an administrator. The forced SSH command only accepts a commit ID.
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
export GIT_TERMINAL_PROMPT=0
base=/opt/muzloto
repo=https://github.com/vbncursed/muzloto.git
health=https://muzloto.vbncursed.site/api/v1/game/health

read -rt 10 sha
[[ $sha =~ ^[0-9a-f]{40}$ ]] || exit 64
exec </dev/null
cd "$base"
exec 9>.deploy.lock
flock -w 60 9
[[ -s .env && -s media/playlist.json ]]
grep -Eq '^POSTGRES_PASSWORD=.+$' .env
previous=$(cat REVISION)
[[ $previous =~ ^[0-9a-f]{7,40}$ ]]

check_tip() {
  local tip
  tip=$(git ls-remote --exit-code "$repo" refs/heads/main)
  if [[ ${tip%%[[:space:]]*} != "$sha" ]]; then
    echo "Refusing deployment: main has moved" >&2
    exit 1
  fi
}

compose() {
  local version=$1
  shift
  if [[ $version == 08c6412 ]]; then
    # The initial installation predates versioned releases.
    docker compose -p muzloto -f compose.yaml -f compose.override.yaml "$@"
  else
    local dir="$base/releases/$version"
    RELEASE="$version" docker compose -p muzloto --env-file "$base/.env" \
      -f "$dir/compose.yaml" -f "$dir/compose.production.yaml" "$@"
  fi
}

activate() {
  compose "$1" up -d --no-build --pull never --wait --wait-timeout 120 || return 1
  curl -fsS --max-time 10 --retry 5 --retry-all-errors --retry-delay 3 "$health" |
    grep -q '"ready":true'
}

check_tip
if [[ $previous == "$sha" ]]; then
  activate "$sha"
  exit 0
fi
mkdir -p releases
if [[ ! -d releases/$sha ]]; then
  stage=$(mktemp -d "$base/releases/.build.XXXXXXXX")
  trap 'rm -rf -- "$stage"' EXIT
  git clone --quiet --depth 1 --branch main --single-branch "$repo" "$stage/repo"
  [[ $(git -C "$stage/repo" rev-parse HEAD) == "$sha" ]]
  mkdir "$stage/app"
  git -C "$stage/repo" archive HEAD backend frontend compose.yaml compose.production.yaml |
    tar -xf - -C "$stage/app"
  ln -s "$base/media" "$stage/app/media"
  mv "$stage/app" "releases/$sha"
fi
compose "$sha" config --quiet
compose "$sha" build
check_tip
if activate "$sha"; then
  echo "$sha" > REVISION.new
  mv REVISION.new REVISION
  echo "Deployed $sha"
else
  echo "Deployment failed, restoring $previous" >&2
  activate "$previous"
  exit 1
fi
