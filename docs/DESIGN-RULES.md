# Design and error rules

Short enough to read before building the next app, and every rule here was paid for by
something that went wrong in this repo. Part one is ours, with the finding that produced it.
Part two is published guidance, cited, and only the parts that are specific enough to check.

---

## 1. What this loop earned

**A screen that clears before it reads looks dead.** The Files list emptied itself while the
folder was being fetched, so a slow connection showed a blank page with a nav and nothing
else. A screen with nothing in it says the app is broken; a screen that says "Loading…" says
wait. Every view that fetches now renders its own loading state, and a request that runs long
says so instead of spinning forever (`docs/error-messages.md`, shots `loading-360.png`,
`timeout-notice-360.png`).

**A control that is never laid out never reports.** The contrast sweep measured 455 pieces of
text across seven pages and found none below 4.5:1, and the same sweep reported eight
failures on Connect that were not real: the route fades in, and the capture ran during the
fade. Measure from rendered pixels, never from CSS values, and give the page time to settle
before you believe a number. A hidden element is not evidence of anything, in either
direction.

**Two identical builds are the control for any pixel diff.** A page shows a fresh pairing
code, a share slug and a live token value on every load, so a plain before/after diff cannot
tell styling from content. Capture the same spec three times on one build and only believe
the differences the two control runs do not also show (`run.sh samediff`). That control is
what let a 12 KB stylesheet change ship on evidence rather than a hunch.

**Fixtures that claim a type and are random bytes make every screenshot a lie.** The audit
seed wrote `/dev/urandom` into files named `.pdf`, so the preview handed Chromium noise, the
browser said it could not load the document, and the finding looked like a server bug. It was
the fixture. Every seeded file is now a real file of the type its name claims: a valid PDF
with a real xref table, real text, a real image.

**A row has to fit the column it is in, at both ends.** The recurring defect shape is a
width written for the wide case: a fixed toolbar, a `min-w-[…]`, a search box with a fixed
basis. At 360 the Files search box was cut to "Search this fol". Check every screen at the
narrow end and at 400 % zoom, not only where it was designed.

**Copy that was generated rather than written reads like "1 item(s)".** Counts went through
`countOf()`, platform names through `platformName()`, MIME types through `typeName()`, and
future times through `timeUntil()`, because `relativeTime()` says "just now" for a timestamp
that has not happened yet. If a string is assembled from a number, an enum or a MIME type,
that is the bug.

**A failure state that renders nothing is worse than a plain sentence.** The Connect page
failed to a blank code box. A failed request shows the server's own sentence, which is why
the server's error text is now a test (`server/test/messages.test.ts`: 40 messages, every one
a sentence with a full stop, no errno, no SCREAMING_CONSTANT, no `undefined`). The client may
show that sentence as it is; it must not invent one.

**A check is only a check if there is a case it refuses.** Five things in this repository
looked like checks and were not, and every one was found by asking "what would make this exit
non-zero?" and getting no answer:

- `ci-green.sh record` wrote the record that guards Kotlin compilation from any sha anyone
  typed, with nothing verified.
- `contrast.py` printed a ratio table and exited 0 whatever it said.
- `bundle.mjs` printed the first visit's total and exited 0 whatever it said.
- The capture harness threw away every seed response, so a failed upload left it
  photographing a library it had never built, and it still said "seeded".
- The a11y harness seeded `.pdf` files full of noise and measured them.

The test for a new check is not "does it print the right number" but "name the input that
makes it fail". If you cannot name one, it is a note, not a check, and a row that rests on it
is an opinion. Two corollaries: a guard needs its own test, which is what `gate-selftest.py`
is (it extracts the real gate and proves it refuses a short run, a skip and a missing numbers
file), and a check whose success path needs a credential needs a read-only mode that can be
run without one, which is `ci-green.sh check`.

**A hidden page takes its controls with it.** A sheet marked `aria-modal` let Tab walk out to
the nav behind it, and a second sheet opened on top of the first left the sheet below with
its Cancel and Save name clipped but still in the DOM. One dialog at a time: close before you
open, keep focus inside, and put focus back where it came from.

**A layout engine will not invent a break point.** The details sheet showed a file's
sha256 cut off at its edge, so the value got `wrap: word-wrap` and a comment saying it
was fixed. The next frame showed the same hash running off the same edge: word-wrap
breaks at word boundaries, and a hash has none. Any long unbroken value needs a break
placed by hand - a token, an id, a URL with no slashes, a base64 blob, a filename with
no spaces - and the break belongs in the value the sheet draws, not in a hope about the
engine. The web client gets the same two lines from `break-all`; this client splits the
hash at its 32nd character.

The general shape is worth keeping: a comment claiming a layout is fixed is not
evidence, and the frame that shows the fix is. That attempt passed clippy, passed the
tests, and read as correct in the diff.

**A child that asks for no stretch takes the most of it.** On the Webhooks page two tokens'
Log buttons stood 110 px apart in rows that looked alike, and on the Trash page a row's
Restore button moved with the length of the name beside it. The rows were not narrow: the
probe measured the row at x=252 w=996 and the layout inside it at x=252 w=996, the full card
width, while `RowAction[Log]` sat at x=805 in the top row and x=706 in the two below. The
text column asked for a share of the spare width with `horizontal-stretch: 1`; the path and
the buttons said nothing, and in Slint saying nothing is not zero - `LayoutData::default` in
i-slint-core 1.19.1 sets `stretch` to `f32::MAX`, so an unstretched child outbids one that
asks for 1, takes the spare width, and leaves the text column with its own width and the
empty space at the end of the row. Five attempts to widen the row changed nothing, because
the width was never the problem. Every row that wants its trailing controls at the edge now
puts `horizontal-stretch: 0` on them and 1 on the text.

The numbers came from a debug probe (`KFILES_RECTS_RAW=1`, which now prints every field of
every control's report) rather than from reading the code, and the code looked right in all
five wrong versions. A layout that lies is the class of bug a probe finds and a reading does
not.

---

## 2. Published guidance worth following

Only rules that are specific enough to check, with what they say and where it comes from.
Where a rule matches one of ours above, it is noted.

**Contrast: 4.5:1 for body text, 3:1 for large text.** WCAG 2.2 SC 1.4.3 Contrast (Minimum),
Level AA. Applies to text and images of text, with exceptions for inactive controls,
decoration, logotypes and incidental text inside pictures.
<https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html> — matches our pixel-measured floor.

**Reflow: no horizontal scrolling at 320 CSS px.** WCAG 2.2 SC 1.4.10 Reflow, Level AA:
content must work "at a width equivalent to 320 CSS pixels", which is 1280 px at 400 % zoom,
and horizontal content at 256 CSS px height. <https://www.w3.org/WAI/WCAG22/Understanding/reflow.html>
— this is the "both ends" rule with a number attached, and the reason a fixed width is a bug.

**Focus must be visible, and it must not be time-limited.** WCAG 2.2 SC 2.4.7 Focus Visible,
Level AA: "any keyboard operable user interface has a mode of operation where the keyboard
focus indicator is visible". <https://www.w3.org/WAI/WCAG22/Understanding/focus-visible>
— prove it by walking the page with real Tab presses, not by reading the CSS.

**An error must name the item and describe it in text.** WCAG 2.2 SC 3.3.1 Error
Identification, Level A: "the item that is in error is identified and the error is described
to the user in text", and re-displaying a failed form without saying it failed is not enough.
SC 3.3.3 Error Suggestion (Level AA) adds that you should say how to fix it.
<https://www.w3.org/WAI/WCAG22/Understanding/error-identification>

**Error copy: close to the source, not colour alone, plain words, and an actual remedy.**
NN/g's error-message guidelines: put the message next to the control that failed; use
redundant indicators (text, icon, border) rather than colour alone; avoid jargon and error
codes; do not write "An error occurred", which has no context; offer a remedy; keep a
non-blaming tone and avoid humour, which goes stale on the tenth encounter; and do not fire
an error while someone is still exploring a field. <https://www.nngroup.com/articles/error-message-guidelines/>

**Colour is for state that words cannot carry, not for decoration.** Ink is a monochrome
design: ink on paper, hairlines, one accent for selection and focus. The one colour that
stays is `--kf-danger` (#B42318 on paper, #FF8A80 in the dark), used on error text and on
the control that destroys something. Both clients already carry the same two values
(`web/src/tokens.css`, `android/.../ui/theme/Theme.kt`), so this is a rule the code follows,
written down rather than a change. The colour never stands alone: the sentence next to it
says what failed and what to do, which is the part a person reads. A coloured element with
nothing to say - a green dot for "fine", a red button that already says Delete - is
decoration, and in Ink decoration is grey.
A capability lost is the same family as an error from the person's side: a transfer that can
no longer be resumed, a backup that stopped short. It takes the same colour, and the sentence
says what was lost and what can still be done about it. A third token between danger and
nothing would be the design system bending around one sentence.

**Form errors: what went wrong and how to fix it, plus a summary at the top.** The GOV.UK
Design System's error message component says to "explain what went wrong and how to fix it",
prefixed with a visually hidden "Error:" so a screen reader hears it, and the error summary
pattern puts "There is a problem" at the top of the page with a link to each field.
<https://design-system.service.gov.uk/components/error-message/> and
<https://design-system.service.gov.uk/components/error-summary/>

**Response times: 0.1 s feels instant, 1 s keeps the flow, 10 s is the limit of attention.**
Jakob Nielsen's three limits: beyond about 1 s the user notices the delay, and for delays
that may run to 10 s or vary, you must give feedback saying roughly when it will be done.
<https://www.nngroup.com/articles/response-times-3-important-limits/> — the number behind our
loading line and the long-request notice.

**Counts need plural rules, not string concatenation.** ICU MessageFormat defines a plural
construct with the CLDR categories (`one`, `other`, and in other languages `few`, `many`), and
the CLDR specification is the reference for which categories a language uses.
<https://unicode.org/reports/tr35/tr35-messageFormat.html> — our `countOf()` is the same idea
in English only; if the app is ever localised, that is the thing to replace.

**"Looks AI-generated" is a set of specific, checkable tells, not a vibe.** Two practitioner
catalogues that name them: a purple-to-blue gradient, a centred hero, three identical feature
cards, default fonts, a bento grid, and copy that could belong to any company
(<https://unslopui.org/blog/what-makes-a-website-look-ai-generated>); and a longer catalogue
that adds the same caution the whole idea needs, that any one tell can be the right choice and
"several together mean nobody chose". It cites a check of 1,590 Show HN landing pages against
16 patterns, where 22 % carried four or more (<https://undefaultstudio.com/tells>). These are
practitioner catalogues, not research, so use them as a list of defaults to notice, not a list
of bans: the fix is to make a decision about this product.

---

## 3. The checklist

Before calling a screen done:

- it says what it is doing before it has data, and says something when the request fails
- it works at 320 CSS px wide and at 400 % zoom, with no sideways scrolling
- every count, enum, MIME type and timestamp goes through a helper, never a template
- the text was measured from pixels against 4.5:1, after the page settled
- it can be driven with the keyboard alone, and focus is visible and comes back
- one dialog at a time, and closing one puts you where you were
- anything the screenshots show is a real file of the type it claims
- if a change claims to be visually neutral, `run.sh samediff` says so
