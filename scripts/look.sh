#!/usr/bin/env bash
# Side-by-side look check (M20, M34): Firefox screenshots of every component page, light and
# dark, 1280, 768 and 420 wide, plus the reference library's page for the same component, into
# target/look/ (or target/look/<tag>/). Needs a built demo (`cargo build -p demo`), Firefox,
# geckodriver and node 22 (scripts/look-shot.mjs takes the shots through WebDriver).
# Nothing here is a test: compare by eye, then delete the PNGs.
# Usage: scripts/look.sh [--only <name>[,<name>…]] [--tag <before|after|…>] [--no-ref]
set -eu
cd "$(dirname "$0")/.."
only="" tag="" ref=1
while [ $# -gt 0 ]; do
  case "$1" in
    --only) only="$2"; shift 2 ;;
    --tag) tag="$2"; shift 2 ;;
    --no-ref | --no-shadcn) ref=0; shift ;;
    *) echo "usage: scripts/look.sh [--only <name>] [--tag <tag>] [--no-ref]" >&2; exit 2 ;;
  esac
done
out="$PWD/target/look${tag:+/$tag}"
mkdir -p "$out"

# name | demo path | reference page (the M34 box's library; empty: no counterpart)
radix=https://www.radix-ui.com/themes/docs/components
shadcn=https://ui.shadcn.com/docs/components
origin=https://coss.com/origin
tremor=https://tremor.so/docs
pages="
index|/|
start|/start|
button|/button?loading=1|$radix/button
field|/field?email=ada|$radix/text-field
inputs|/inputs|$radix/select
form|/form|$shadcn/form
form-inline|/form?layout=inline|
form-errors|/form?errors=1|$radix/callout
combobox|/combobox?q=r&sel=Zig|$shadcn/combobox
otp|/otp?code=12|$shadcn/input-otp
upload|/upload|$origin/file-upload
calendar|/calendar?month.day=2026-09&day=2026-09-17|$shadcn/calendar
wizard|/wizard?step.signup=1|$origin/stepper
toggle-group|/toggle-group?align=center&style=bold|$radix/segmented-control
checkbox-group|/checkbox-group?topics%5B%5D=rust|$radix/checkbox-group
number|/number?qty=3|$origin/number-field
search|/search?find=rust|$radix/text-field
rating|/rating?stars=4|$origin/rating
tag-input|/tag-input?tags%5B%5D=rust&tags%5B%5D=web|$origin/tag-input
settings|/settings|$radix/switch
dialog|/dialog?dialog=confirm|$radix/dialog
popover|/popover|$radix/dropdown-menu
context-menu|/context-menu|$radix/context-menu
nav|/nav|$shadcn/sheet
toast|/toast|$shadcn/sonner
tabs|/tabs?tab.demo=1|$radix/tabs
accordion|/accordion?open.faq=0,2&open.faq-more=0|$shadcn/accordion
list|/list?page=2|$shadcn/pagination
sidebar|/sidebar|$shadcn/sidebar
nav-menu|/nav-menu|$shadcn/navigation-menu
palette|/palette?q=ta|$shadcn/command
dashboard|/dashboard|$tremor/visualizations/area-chart
chart|/chart|$tremor/visualizations/bar-chart
table|/table?q.files=a|$shadcn/data-table
table-minimal|/table/minimal|$shadcn/table
description-list|/description-list|$radix/data-list
card|/card|$radix/card
layout|/layout|$radix/flex
kanban|/kanban|https://www.diceui.com/docs/components/kanban
sortable|/sortable|https://dioxuslabs.com/components/drag_and_drop_list
marquee|/marquee|https://magicui.design/docs/components/marquee
counter|/counter|
stream|/stream|$radix/skeleton
blocks-shell|/blocks/shell|$shadcn/sidebar
blocks-auth|/blocks/auth|
blocks-record|/blocks/record|
blocks-error|/no-such-page|
blocks-pricing|/blocks/pricing|
blocks-inbox|/blocks/inbox/2|
blocks-invoice|/blocks/invoice|
blocks-list|/blocks/list|https://ui.shadcn.com/examples/tasks
blocks-onboarding|/blocks/onboarding|
blocks-billing|/blocks/billing|
blocks-schedule|/blocks/schedule|
resizable|/resizable|https://ui.shadcn.com/docs/components/resizable
table-rows|/table/rows|https://www.tremor.so/docs/ui/table
typography|/typography|$radix/heading
code-block|/code-block|https://ui.shadcn.com/docs/installation
prose|/prose|https://ui.shadcn.com/docs/components/typography
container|/container|$radix/container
scroll-area|/scroll-area|$radix/scroll-area
spinner|/spinner|$radix/spinner
banner|/banner|$origin/banner
popover-card|/popover-card|$radix/popover
carousel|/carousel|$shadcn/carousel
pagination|/pagination?page.posts=7|$shadcn/pagination
steps|/steps|$origin/stepper
timeline|/timeline|https://originui.com/timeline
tree|/tree?open.files=2|$origin/tree
collapsible|/collapsible|$shadcn/collapsible
hover-card|/hover-card|$radix/hover-card
start|/start|https://ui.shadcn.com/docs/installation
docs|/docs/theming|https://ui.shadcn.com/docs/theming
find|/find?q=sort|
changelog|/changelog|
examples|/examples|
stage-both|/button?themes=both&stage=narrow|
"
# --only takes one name or several with commas between them.
for one in $(echo "$only" | tr ',' ' '); do
  if ! echo "$pages" | grep -q "^$one|"; then
    echo "no page named $one in scripts/look.sh" >&2; exit 2
  fi
done

# A run straight after another finds the port still held for a moment: wait for it, then
# start the demo and say so when it does not come up.
for _ in $(seq 40); do curl -s -o /dev/null http://127.0.0.1:3009/ || break; sleep 0.25; done
PORT=3009 target/debug/demo >/dev/null 2>&1 &
server=$!
trap 'kill $server 2>/dev/null || true' EXIT
up=0
for _ in $(seq 40); do
  if curl -s -o /dev/null http://127.0.0.1:3009/; then up=1; break; fi
  sleep 0.25
done
if [ "$up" = 0 ] || ! kill -0 $server 2>/dev/null; then
  echo "the demo did not start on port 3009 (build it: cargo build -p demo; or the port is taken)" >&2; exit 1
fi

# One job a line for look-shot.mjs: scheme|width|height|file|url. It visits the demo's front
# page first in each browser, which teaches the server the browser's capabilities.
echo "$pages" | while IFS='|' read -r name path url; do
  [ -n "$name" ] || continue
  case ",$only," in ",," | *",$name,"*) ;; *) continue ;; esac
  for scheme in light dark; do
    for width in 1280 768 420; do
      echo "$scheme|$width|1600|$out/$name-$scheme-$width.png|http://127.0.0.1:3009$path"
    done
  done
  if [ -n "$url" ] && [ "$ref" = 1 ]; then
    echo "light|1280|2600|$out/$name-ref.png|$url"
  fi
done | node scripts/look-shot.mjs http://127.0.0.1:3009/ || echo "some shots are missing (above)" >&2
ls "$out"/*.png | wc -l | xargs -I{} echo "{} PNGs under ${out#$PWD/}/"
