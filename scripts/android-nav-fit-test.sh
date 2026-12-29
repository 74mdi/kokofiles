#!/usr/bin/env bash
# The label-fit check's own test, before a run trusts it with a rail frame.
#
# At 200% text a fixed 88dp rail drew "Webh...", "Conne..." and "Settin...", and every gate in
# the run stayed green: the labels were in a column, in order, in the right place, and the dump
# carried the whole word. The width is the only thing that says a name was clipped, so this
# check has to fail on a rail that clips and pass on one that does not - and refuse a dump it
# cannot read rather than pass it. Four dumps whose answer is known.
set -u
CHECK="$(dirname "$0")/android-nav-fit.py"
DIR=$(mktemp -d)
pass=0; fail=0

# A dump is a hierarchy of nodes; a destination's name is a TextView inside a clickable row.
dump() {
  local path=$1 pad=$2; shift 2
  {
    echo '<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>'
    echo '<hierarchy rotation="0">'
    echo '  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]">'
    local i=0
    for spec in "$@"; do
      local name=${spec%%:*} width=${spec##*:}
      local top=$((100 + i * 120))
      local left=$((23 + (120 - width) / 2))
      echo "    <node class=\"android.view.View\" clickable=\"true\" bounds=\"[23,$top][$((23 + 120)),$((top + 100))]\">"
      echo "      <node class=\"android.widget.TextView\" text=\"$name\" bounds=\"[$left,$((top + 20))][$((left + width)),$((top + 60))]\"/>"
      echo '    </node>'
      i=$((i + 1))
    done
    echo '  </node>'
    echo '</hierarchy>'
  } > "$path"
}

expect() {
  local want=$1 name=$2 file=$3 pad=${4:-12}
  local out rc
  out=$(python3 "$CHECK" "$file" "$pad" 2>&1); rc=$?
  if [ "$want" = ok ] && [ "$rc" = 0 ]; then
    echo "nav fit test ok: $name fits its column"
    pass=$((pass + 1))
  elif [ "$want" = fail ] && [ "$rc" != 0 ]; then
    echo "nav fit test ok: $name is refused - $(echo "$out" | head -1 | cut -c1-140)"
    pass=$((pass + 1))
  else
    echo "nav fit test FAILED: $name was expected to $( [ "$want" = ok ] && echo pass || echo fail ) (exit $rc)"
    echo "$out" | sed 's/^/    /' | head -3
    fail=$((fail + 1))
  fi
}

# The rail at its normal size: every name well inside the 120px of room an 88dp column gives.
dump "$DIR/healthy.xml" 12 "Files:36" "Shares:53" "Webhooks:78" "Connect:65" "Trash:43" "Settings:65"
expect ok "the rail at normal text" "$DIR/healthy.xml"

# The rail at 200% text with the width it had before this batch: three names fill their room
# exactly, which is what a label drawn with an ellipsis measures. These are the widths the
# real dump carried in run 52541345191.
dump "$DIR/clipped.xml" 12 "Files:68" "Shares:103" "Webhooks:120" "Connect:120" "Trash:82" "Settings:120"
expect fail "the rail at 200% text with a fixed width" "$DIR/clipped.xml"

# One name missing: the check must not pass a dump it cannot answer for.
dump "$DIR/missing.xml" 12 "Files:36" "Shares:53" "Webhooks:78" "Connect:65" "Trash:43"
expect fail "a dump with five destinations" "$DIR/missing.xml"

# The names are all there but none of them is inside a destination - the screen heading says
# "Files" too, and a heading is not a rail row.
{
  echo '<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>'
  echo '<hierarchy rotation="0"><node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]">'
  i=0
  for name in Files Shares Webhooks Connect Trash Settings; do
    top=$((100 + i * 120))
    echo "  <node class=\"android.widget.TextView\" text=\"$name\" bounds=\"[40,$top][118,$((top + 40))]\"/>"
    i=$((i + 1))
  done
  echo '</node></hierarchy>'
} > "$DIR/noitems.xml"
expect fail "six names with no destination around them" "$DIR/noitems.xml"

echo "nav fit test: $pass passed, $fail failed"
[ "$fail" = 0 ]
