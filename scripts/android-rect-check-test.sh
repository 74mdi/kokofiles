#!/usr/bin/env bash
# The rectangle check's own test, before any run trusts it with a screen.
#
# It went wrong in both directions and both were invisible. The harness piped the checker
# into `tee`, so the pipeline's status was tee's and every finding it printed was thrown
# away: run 52449788983 recorded seven findings and reported "failed=0". And the overlap
# rule compared every text node with every other one, so a panel drawn over the list made
# the panel's title "overlap" the row behind it - six of those seven findings were that.
# A check that cannot fail, and a check that fails on the dump's shape, are both worthless,
# so each rule is proven here with a dump built for it.
set -u
CHECK="$(dirname "$0")/android-rect-check.py"
DIR=$(mktemp -d)
pass=0; fail=0
LBL="Files,Shares,Connect,Trash,Settings,Webhooks,Backups,Design,Storage,New link,Upload,Folder,Zip,Name,Share,Move to,Continue,Dismiss"

# usage: expect <fail|ok> <name> <file> [extra args...]
expect() {
  local want=$1 name=$2 file=$3
  shift 3
  local out rc
  out=$(python3 "$CHECK" "$file" 1080 2400 "$name" "--expect=$LBL" "$@" 2>&1); rc=$?
  if [ "$want" = ok ] && [ "$rc" = 0 ]; then
    echo "rect check test ok: $name passes"
    pass=$((pass + 1))
  elif [ "$want" = fail ] && [ "$rc" != 0 ]; then
    echo "rect check test ok: $name fails - $(echo "$out" | head -1)"
    pass=$((pass + 1))
  else
    echo "rect check test FAILED: $name was expected to $want (exit $rc)"
    echo "$out" | sed 's/^/    /' | head -4
    fail=$((fail + 1))
  fi
}

# Two labels in one container, on top of each other: the rule this test exists for.
cat > "$DIR/overlap.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node class="android.widget.LinearLayout" bounds="[0,300][1080,420]">
      <node text="Archive" bounds="[243,321][475,405]" package="com.kokofiles.app.debug" />
      <node text="Share" bounds="[175,343][354,427]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect fail "two labels in one row on top of each other" "$DIR/overlap.xml"

# The same two rects in different containers: a panel over the list. This is the shape of
# every viewer and sheet dump, and it is not a finding.
cat > "$DIR/panel.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node class="android.widget.LinearLayout" bounds="[0,0][1080,2400]">
      <node text="Archive" bounds="[243,321][475,405]" package="com.kokofiles.app.debug" />
    </node>
    <node class="android.widget.LinearLayout" bounds="[0,300][1080,420]">
      <node text="Share" bounds="[175,343][354,427]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect ok "a panel's label over a list row" "$DIR/panel.xml"

# A label wider than the screen: the check that found the selection bar clipped to "Mo".
cat > "$DIR/edge.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node class="android.widget.LinearLayout" bounds="[0,2000][1080,2100]">
      <node text="Files" bounds="[900,2010][1200,2090]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect fail "a label past the right edge" "$DIR/edge.xml"

# An ellipsis the app drew itself on a label that is not one of the screen's.
cat > "$DIR/trunc.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node class="android.widget.LinearLayout" bounds="[0,300][1080,400]">
      <node text="Settin…" bounds="[20,310][300,390]" package="com.kokofiles.app.debug" />
    </node>
  </node>
</hierarchy>
XML
expect fail "an ellipsised label" "$DIR/trunc.xml"

# A sentence the app writes with its own ellipsis, and the same sentence clipped. The viewer
# says "Opening big-doc.pdf…" while it copies the file: the ellipsis is its punctuation, and run
# 53001577943 failed a green run on it. A sentence that is shorter than the words the capture
# required is still a truncation, and that half is tested beside it.
cat > "$DIR/sentence-ellipsis.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="big-doc.pdf" bounds="[40,180][400,240]" package="com.kokofiles.app.debug" />
    <node text="Opening big-doc.pdf…" bounds="[358,356][723,400]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect ok "a sentence whose ellipsis is the app's own" "$DIR/sentence-ellipsis.xml" "--require=Opening big-doc.pdf"

cat > "$DIR/sentence-clipped.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="big-doc.pdf" bounds="[40,180][400,240]" package="com.kokofiles.app.debug" />
    <node text="Opening big-d…" bounds="[358,356][723,400]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect fail "a sentence clipped before the words it was required to carry" "$DIR/sentence-clipped.xml" "--require=Opening big-doc.pdf"

# A required sentence that ends in a full stop. The requirement is "nothing visible in it" and the
# screen says "...there is nothing visible in it." - the full stop made the word "IT." and the
# requirement reported "it" missing on a screen that says it (run 53027884759). The sentence that
# does not carry the words still fails, beside it.
cat > "$DIR/sentence-full-stop.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="truncated-photo.png arrived, but there is nothing visible in it." bounds="[100,900][980,1000]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect ok "a required sentence whose last word carries a full stop" "$DIR/sentence-full-stop.xml" "--require=nothing visible in it"

cat > "$DIR/sentence-other.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="truncated-photo.png arrived, but this app could not decode it." bounds="[100,900][980,1000]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect fail "a required sentence the screen does not carry" "$DIR/sentence-other.xml" "--require=nothing visible in it"

# Words are matched in order, not as a bag. A screen that shows the four words on four separate
# rows does not say the sentence, and the old bag-of-words comparison called it present. The
# wrapped case is the one that has to keep working: at a large text scale a sentence splits over
# two nodes and it is still the sentence.
cat > "$DIR/sentence-scattered.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="nothing" bounds="[40,200][300,260]" package="com.kokofiles.app.debug" />
    <node text="visible" bounds="[40,400][300,460]" package="com.kokofiles.app.debug" />
    <node text="in" bounds="[40,600][300,660]" package="com.kokofiles.app.debug" />
    <node text="it" bounds="[40,800][300,860]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect fail "the words of a sentence scattered over four rows" "$DIR/sentence-scattered.xml" "--require=nothing visible in it"

cat > "$DIR/sentence-wrapped.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="nothing visible" bounds="[40,200][900,260]" package="com.kokofiles.app.debug" />
    <node text="in it." bounds="[40,270][400,330]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect ok "a sentence wrapped over two nodes" "$DIR/sentence-wrapped.xml" "--require=nothing visible in it"

# A label the screen must carry and does not.
cat > "$DIR/missing.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug">
    <node text="Files" bounds="[20,20][300,90]" package="com.kokofiles.app.debug" />
  </node>
</hierarchy>
XML
expect fail "a required label that is not there" "$DIR/missing.xml" "--require=Trash"

# A dump with no text is not a screen, and every rule above would pass on it.
cat > "$DIR/nothing.xml" <<'XML'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" package="com.kokofiles.app.debug" />
</hierarchy>
XML
expect fail "a dump with no text at all" "$DIR/nothing.xml"

rm -rf "$DIR"
echo "rect check test passed: $pass of $((pass + fail))"
[ "$fail" = 0 ]
