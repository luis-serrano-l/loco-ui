#!/usr/bin/env sh
# Build the two images docs/deploy.md describes, start each and wait until Docker reports
# its health check as healthy; then ask /healthz from outside and remove the containers.
# Nothing is pushed anywhere. CI's `images` job runs this; needs docker with BuildKit.
# Usage: scripts/images.sh
set -eu
cd "$(dirname "$0")/.."

# name, Dockerfile, port inside, port outside, extra `docker run` arguments
check() {
  name=$1 file=$2 inside=$3 outside=$4
  shift 4
  echo "== $name: build"
  docker build -q -f "$file" -t "$name:check" . >/dev/null
  docker rm -f "$name-check" >/dev/null 2>&1 || true
  docker run -d --name "$name-check" -p "127.0.0.1:$outside:$inside" "$@" "$name:check" >/dev/null
  echo "== $name: health"
  i=0
  until [ "$(docker inspect -f '{{.State.Health.Status}}' "$name-check")" = healthy ]; do
    i=$((i + 1))
    if [ "$i" -gt 60 ]; then
      docker logs "$name-check" | tail -40
      docker rm -f "$name-check" >/dev/null
      echo "$name: not healthy after 120s" >&2
      exit 1
    fi
    sleep 2
  done
  body=$(curl -fsS "http://127.0.0.1:$outside/healthz")
  user=$(docker inspect -f '{{.Config.User}}' "$name-check")
  docker rm -f "$name-check" >/dev/null
  [ "$body" = ok ] || { echo "$name: /healthz answered '$body'" >&2; exit 1; }
  [ "$user" = app ] || { echo "$name: runs as '$user', not app" >&2; exit 1; }
  echo "$name: healthy, /healthz ok, user $user, $(docker images "$name:check" --format '{{.Size}}')"
  # The image was only built to be checked: leave nothing behind on a developer's disk.
  docker rmi "$name:check" >/dev/null 2>&1 || true
}

check loco-ui-demo demo/Dockerfile 3000 3901
# Letters and digits only: Loco reads the secret as base64.
check loco-ui-notes examples/loco-app/Dockerfile 5150 3902 \
  -e JWT_SECRET=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef \
  -e DEMO_RESET_MINUTES=60
# The layers of the two builds: several GB a run, kept only while they are a day old or less.
docker builder prune -f --filter until=24h >/dev/null 2>&1 || true
echo "images OK"
