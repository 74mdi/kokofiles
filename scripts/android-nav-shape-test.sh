#!/usr/bin/env bash
# The nav-shape check's own test, before a run trusts it with a wide frame.
#
# The rail is drawn at 600dp and wider, and every frame this harness had ever taken was a
# phone frame, so the shape that matters on a tablet had never been checked at all. A check
# for it has to be able to say "rail" and to say "not a rail", and it has to refuse a dump it
# cannot read rather than pass it. Three dumps whose answer is known, and both directions
# asked of each.
set -u
CHECK="$(dirname "$0")/android-nav-shape.py"
DIR=$(mktemp -d)
pass=0; fail=0

expect() {
  local want=$1 name=$2 file=$3 shape=$4
  local out rc
  out=$(python3 "$CHECK" "$file" 1280 800 "$shape" 2>&1); rc=$?
  if [ "$want" = ok ] && [ "$rc" = 0 ]; then
    echo "nav shape test ok: $name is a $shape"
    pass=$((pass + 1))
  elif [ "$want" = fail ] && [ "$rc" != 0 ]; then
    echo "nav shape test ok: $name is not a $shape - $(echo "$out" | head -1)"
    pass=$((pass + 1))
  else
    echo "nav shape test FAILED: $name was expected to be $( [ "$want" = ok ] && echo a || echo no ) $shape (exit $rc)"
    echo "$out" | sed 's/^/    /' | head -3
    fail=$((fail + 1))
  fi
}

# A wide window: six labels down the left edge, and the same six words as headings and rows
# in the content, which is what a real dump looks like.
cat > "$DIR/rail.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1280,800]" package="com.kokofiles.app.debug">
    <node text="Files" bounds="[60,40][200,90]" package="com.kokofiles.app.debug" />
    <node class="android.widget.LinearLayout" bounds="[0,0][180,800]" package="com.kokofiles.app.debug">
      <node text="Files" bounds="[20,40][160,100]" package="com.kokofiles.app.debug" />
      <node text="Shares" bounds="[20,120][160,180]" package="com.kokofiles.app.debug" />
      <node text="Webhooks" bounds="[20,200][160,260]" package="com.kokofiles.app.debug" />
      <node text="Connect" bounds="[20,280][160,340]" package="com.kokofiles.app.debug" />
      <node text="Trash" bounds="[20,360][160,420]" package="com.kokofiles.app.debug" />
      <node text="Settings" bounds="[20,440][160,500]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect ok "the wide window's rail" "$DIR/rail.xml" rail

# The rail packed at the top, as the app really draws it, and the same column with two
# destinations swapped: the order is half of what the two bars promise, so a rail out of
# order is a failure even though every label is present and in a column.
sed 's/text="Shares" bounds="\[20,120\]\[160,180\]"/text="Shares" bounds="[20,200][160,260]"/; s/text="Webhooks" bounds="\[20,200\]\[160,260\]"/text="Webhooks" bounds="[20,120][160,180]"/' "$DIR/rail.xml" > "$DIR/rail-swapped.xml"
expect fail "a rail with two destinations swapped" "$DIR/rail-swapped.xml" rail
expect fail "the wide window's rail" "$DIR/rail.xml" bar

# A phone window: the same six words in a row along the bottom.
cat > "$DIR/bar.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1280,800]" package="com.kokofiles.app.debug">
    <node text="Files" bounds="[60,40][200,90]" package="com.kokofiles.app.debug" />
    <node class="android.widget.LinearLayout" bounds="[0,720][1280,800]" package="com.kokofiles.app.debug">
      <node text="Files" bounds="[60,730][140,790]" package="com.kokofiles.app.debug" />
      <node text="Shares" bounds="[260,730][340,790]" package="com.kokofiles.app.debug" />
      <node text="Webhooks" bounds="[460,730][540,790]" package="com.kokofiles.app.debug" />
      <node text="Connect" bounds="[660,730][740,790]" package="com.kokofiles.app.debug" />
      <node text="Trash" bounds="[860,730][940,790]" package="com.kokofiles.app.debug" />
      <node text="Settings" bounds="[1060,730][1180,790]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect ok "the phone window's bar" "$DIR/bar.xml" bar
expect fail "the phone window's bar" "$DIR/bar.xml" rail

# Five labels: the dump cannot say where the bar is, and that must not read as a pass.
cat > "$DIR/five.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1280,800]" package="com.kokofiles.app.debug">
    <node class="android.widget.LinearLayout" bounds="[0,720][1280,800]" package="com.kokofiles.app.debug">
      <node text="Files" bounds="[60,730][140,790]" package="com.kokofiles.app.debug" />
      <node text="Shares" bounds="[260,730][340,790]" package="com.kokofiles.app.debug" />
      <node text="Connect" bounds="[460,730][540,790]" package="com.kokofiles.app.debug" />
      <node text="Trash" bounds="[660,730][740,790]" package="com.kokofiles.app.debug" />
      <node text="Settings" bounds="[860,730][940,790]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect fail "a dump with five labels" "$DIR/five.xml" bar
expect fail "a dump with five labels" "$DIR/five.xml" rail

rm -rf "$DIR"
echo "nav shape test passed: $pass of $((pass + fail))"
[ "$fail" = 0 ]
