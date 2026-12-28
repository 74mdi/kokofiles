package com.kokofiles.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Divider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.runtime.setValue
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import com.kokofiles.app.R
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kokofiles.app.UploadPhase
import com.kokofiles.app.UploadTask
import com.kokofiles.app.ui.theme.KFilesDimens
import com.kokofiles.app.ui.theme.LocalTokens

/**
 * The web client's primitives, one for one.
 *
 * The site is a set of CSS classes with fixed heights: a 34px button, a 34px
 * input, a card with a 1px hairline and a radius, a 44px row inside it, a mono
 * label in caps. Material's own defaults are taller and rounder than any of
 * that, so each screen was drifting away from the site by a few dp per control.
 * These are the classes, and the screens are built out of them, which is the
 * only way the two clients can keep the same box in the same place.
 */

/** The site's base text: 13px in the UI family. */
@Composable
fun kfText(): TextStyle {
    val t = LocalTokens.current
    return TextStyle(fontFamily = t.ui, fontSize = 13.sp, color = t.fg)
}

/** The site's .kf-mono at 11px, muted: sizes, paths, counts. */
@Composable
fun kfMono11(): TextStyle {
    val t = LocalTokens.current
    return TextStyle(fontFamily = t.mono, fontSize = 11.sp, color = t.muted)
}

/** The site's .kf-mono at 12px, muted: right-hand columns. */
@Composable
fun kfMono12(): TextStyle {
    val t = LocalTokens.current
    return TextStyle(fontFamily = t.mono, fontSize = 12.sp, color = t.muted)
}

/** The site's .kf-display at a given px size, with its -0.01em tracking. */
@Composable
fun kfDisplay(size: Int): TextStyle {
    val t = LocalTokens.current
    return TextStyle(fontFamily = t.display, fontSize = size.sp, letterSpacing = (size * -0.01f).sp, color = t.fg)
}

/** .kf-card: hairline border, radius-lg, surface fill. */
@Composable
fun KfCard(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radiusLg.dp)
    Column(
        modifier.fillMaxWidth().clip(shape).background(t.surface).border(1.dp, t.line, shape),
        content = content,
    )
}

/** .kf-row: min-height row-height, 12dp side padding, 12dp gaps, hairline below. */
@Composable
fun KfRow(
    modifier: Modifier = Modifier,
    last: Boolean = false,
    onClick: (() -> Unit)? = null,
    content: @Composable RowScope.() -> Unit,
) {
    val t = LocalTokens.current
    Column(modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(min = t.rowHeight.dp)
                .let { if (onClick != null) it.clickable { onClick() } else it }
                .padding(horizontal = t.rowPad.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(t.rowPad.dp),
            content = content,
        )
        if (!last) Divider(color = t.lineStrong)
    }
}

/** .kf-label: mono, 11px, caps, wide tracking, muted. */
@Composable
fun KfLabel(text: String, modifier: Modifier = Modifier, color: Color? = null) {
    val t = LocalTokens.current
    Text(
        text = text.uppercase(),
        modifier = modifier,
        style = TextStyle(fontFamily = t.mono, fontSize = 11.sp, letterSpacing = 0.9.sp),
        onTextLayout = kfOverflowReporter(text),
        color = color ?: t.muted,
        maxLines = 1,
    )
}

/** .kf-btn: 34dp tall, 12dp side padding, 1px hairline, 13px medium text. */
@Composable
fun KfBtn(
    label: String,
    modifier: Modifier = Modifier,
    primary: Boolean = false,
    danger: Boolean = false,
    small: Boolean = false,
    iconRes: Int? = null,
    // A button that fills a row centres its label; one that sizes to its text keeps
    // it at the left edge with the 12dp padding. Before this, a weighted button left
    // its label stranded against one side.
    center: Boolean = false,
    onClick: () -> Unit,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radius.dp)
    // One rule for a confirm: it is filled. The fill is the accent, or the danger colour
    // when the action destroys something, so a dialog's two buttons are never the same
    // outlined white shape with the reader left to guess which one commits.
    val fg = when {
        primary && danger -> t.surface
        primary -> t.accentFg
        danger -> t.danger
        else -> t.fg
    }
    val fill = when {
        primary && danger -> t.danger
        primary -> t.accent
        else -> t.surface
    }
    val edge = when {
        primary && danger -> t.danger
        primary -> t.accent
        else -> t.line
    }
    // A button that destroys something answers with a haptic: it is the one press in
    // this app where a thumb wants to know it landed before the screen says so.
    val haptics = LocalHapticFeedback.current
    Row(
        modifier
            // A minimum, not a height: at 200% text a fixed 34dp control clips its own
            // words. This is the defect the design specimen had, in the one place every
            // screen uses.
            .heightIn(min = 34.dp)
            .clip(shape)
            .background(fill)
            .border(1.dp, edge, shape)
            .clickable {
                if (danger) haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                onClick()
            }
            .padding(horizontal = t.space3.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = if (center) {
            Arrangement.spacedBy(t.space2.dp, Alignment.CenterHorizontally)
        } else {
            Arrangement.spacedBy(t.space2.dp)
        },
    ) {
        if (iconRes != null) {
            Icon(painterResource(iconRes), contentDescription = null, tint = fg, modifier = Modifier.size(14.dp))
        }
        Text(
            label,
            style = TextStyle(fontFamily = t.ui, fontSize = if (small) 12.sp else 13.sp, fontWeight = FontWeight.Medium),
            color = fg,
            maxLines = 1,
            onTextLayout = kfOverflowReporter(label),
        )
    }
}

/** .kf-icon-btn: a 34dp square, no border, one 14dp glyph.
 *
 * bordered draws the .kf-btn frame around it, which is what the toolbar's controls
 * use: the site's view toggle is kf-btn kf-icon-btn, so it has the same border and
 * surface as the Zip button beside it, and a bare glyph next to a framed button
 * looked like a stray icon rather than a control.
 */
@Composable
fun KfIconBtn(
    iconRes: Int,
    description: String,
    modifier: Modifier = Modifier,
    tint: Color? = null,
    size: Int = 14,
    bordered: Boolean = false,
    touch: Int = 48,
    onClick: (() -> Unit)? = null,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radius.dp)
    // The drawn button stays 34dp. The target around it is 48dp, because 34dp is not
    // something a thumb can be asked to hit. A call site that sits inside a 34dp
    // control row (the toolbar) passes touch = 34 and keeps that row's height.
    Box(modifier.size(touch.dp), contentAlignment = Alignment.Center) {
        Box(
            Modifier
                .size(34.dp)
                .clip(shape)
                .let { if (bordered) it.background(t.surface).border(1.dp, t.line, shape) else it }
                .let { if (onClick != null) it.clickable { onClick() } else it },
            contentAlignment = Alignment.Center,
        ) {
            Icon(painterResource(iconRes), contentDescription = description, tint = tint ?: t.muted, modifier = Modifier.size(size.dp))
        }
    }
}

/** The app's own dialog frame.
 *
 * Material's AlertDialog lays its own 24dp padding around the content and then puts
 * the buttons on a row inset from it, so one form ended on three different edges:
 * measured on the device, the fields stopped at 631px, the buttons at 606px, and the
 * sheet itself at 679px. It also gives each field the width its content wants, which
 * is how one form came out with 479, 359 and 543px fields.
 *
 * This is the app's frame instead, built from the same tokens as the screens: one
 * page gutter, fields that fill it so they share one width, and an action row that
 * ends on the same edge as the fields.
 */
@Composable
fun KfDialog(
    title: String,
    onDismiss: () -> Unit,
    actions: @Composable RowScope.() -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radiusLg.dp)
    Dialog(onDismissRequest = onDismiss, properties = DialogProperties(usePlatformDefaultWidth = true)) {
        Column(
            Modifier
                .fillMaxWidth()
                .clip(shape)
                .background(t.surface)
                .border(1.dp, t.line, shape)
                .padding(KFilesDimens.page),
        ) {
            Text(title, style = kfDisplay(17), maxLines = 2, overflow = TextOverflow.Ellipsis)
            Box(Modifier.padding(top = t.space3.dp)) {
                Column(
                    Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(t.space2.dp),
                    content = content,
                )
            }
            Row(
                Modifier.fillMaxWidth().padding(top = KFilesDimens.page),
                horizontalArrangement = Arrangement.spacedBy(t.space2.dp, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
                content = actions,
            )
        }
    }
}

/** The same frame as [KfDialog], with Material's AlertDialog call shape.
 *
 * The screens that still call AlertDialog keep their arguments and get the app's
 * geometry: the token surface, one page gutter, and an action row that ends on the same
 * edge as the fields above it. Material's own dialog put its buttons inside the field
 * edge and painted a lavender surface.
 */
@Composable
fun KfAlertDialog(
    onDismissRequest: () -> Unit,
    title: @Composable () -> Unit,
    text: @Composable () -> Unit,
    confirmButton: @Composable () -> Unit,
    dismissButton: (@Composable () -> Unit)? = null,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radiusLg.dp)
    Dialog(onDismissRequest = onDismissRequest) {
        Column(
            Modifier
                .fillMaxWidth()
                .clip(shape)
                .background(t.surface)
                .border(1.dp, t.line, shape)
                .padding(KFilesDimens.page),
        ) {
            title()
            Box(Modifier.fillMaxWidth().padding(top = t.space3.dp)) { text() }
            Row(
                Modifier.fillMaxWidth().padding(top = KFilesDimens.page),
                horizontalArrangement = Arrangement.spacedBy(t.space2.dp, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                dismissButton?.invoke()
                confirmButton()
            }
        }
    }
}

/** .kf-input: 34dp tall, 10dp side padding, 13px text. */
@Composable
fun KfInput(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
    imeAction: ImeAction = ImeAction.Done,
    onIme: () -> Unit = {},
    description: String? = null,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radius.dp)
    val label = description
    Box(
        modifier
            .heightIn(min = 34.dp)
            .clip(shape)
            .background(t.surface)
            .border(1.dp, t.line, shape)
            // A label the accessibility tree can name, so a test can find this
            // field without counting EditText nodes on the screen.
            .then(if (label != null) Modifier.semantics { contentDescription = label } else Modifier)
            .padding(horizontal = 10.dp),
        contentAlignment = Alignment.CenterStart,
    ) {
        if (value.isEmpty()) {
            Text(placeholder, style = TextStyle(fontFamily = t.ui, fontSize = 13.sp), color = t.muted, maxLines = 1)
        }
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            singleLine = true,
            textStyle = TextStyle(fontFamily = t.ui, fontSize = 13.sp, color = t.fg),
            cursorBrush = SolidColor(t.fg),
            keyboardOptions = KeyboardOptions(imeAction = imeAction),
            keyboardActions = KeyboardActions(onSearch = { onIme() }, onDone = { onIme() }),
            // As tall as its own line, not as tall as the space it is handed. With
            // fillMaxSize the field grew to the whole height available at a large text
            // scale, and inside a dialog that is the whole screen: the new folder sheet
            // at 200% drew its name field from the label to the bottom edge and its
            // Create and Cancel buttons below the screen, so the sheet could not be used
            // at all. The picture is in run 49428591113.
            modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        )
    }
}

/** .kf-select: a 34dp bordered box showing the current choice and a chevron.
 *
 * `fill` makes it take the width of its column instead of its own 132dp, which is
 * what a form needs: three selects at 240, 180 and full width gave one sheet three
 * right edges.
 */
@Composable
fun KfSelect(
    label: String,
    modifier: Modifier = Modifier,
    width: Int = 132,
    fill: Boolean = false,
    onClick: () -> Unit,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radius.dp)
    Row(
        modifier
            .then(if (fill) Modifier.fillMaxWidth() else Modifier.width(width.dp))
            .heightIn(min = 34.dp)
            .clip(shape)
            .background(t.surface)
            .border(1.dp, t.line, shape)
            .clickable { onClick() }
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, style = TextStyle(fontFamily = t.ui, fontSize = 13.sp), color = t.fg, modifier = Modifier.weight(1f), maxLines = 1)
        // Down, not right: this box opens a list under itself. kf_chevron is the glyph for
        // going into something - a folder, a parent - and a sort control wearing it told the
        // person it would navigate when it would not.
        Icon(painterResource(com.kokofiles.app.R.drawable.kf_chevron_down), contentDescription = null, tint = t.muted, modifier = Modifier.size(t.space3.dp))
    }
}

/** .kf-drop: a dashed box, centred, muted, 28dp of padding. */
@Composable
fun KfDropZone(
    title: String,
    mono: String,
    path: String,
    modifier: Modifier = Modifier,
    note: String? = null,
    onClick: () -> Unit,
) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(t.radiusLg.dp)
    Column(
        modifier
            .fillMaxWidth()
            .clip(shape)
            .clickable { onClick() }
            .drawBehind {
                drawRoundRect(
                    color = t.line,
                    cornerRadius = CornerRadius(t.radiusLg.dp.toPx()),
                    style = Stroke(
                        width = 1.dp.toPx(),
                        pathEffect = PathEffect.dashPathEffect(floatArrayOf(5.dp.toPx(), 5.dp.toPx())),
                    ),
                )
            }
            .padding(28.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = title + path,
            style = TextStyle(fontFamily = t.ui, fontSize = 13.sp),
            color = t.muted,
            textAlign = TextAlign.Center,
        )
        Text(mono, style = kfMono11(), textAlign = TextAlign.Center, modifier = Modifier.padding(top = t.space1.dp))
        note?.let {
            Text(it, style = kfMono11(), color = t.muted, textAlign = TextAlign.Center, modifier = Modifier.padding(top = t.space1.dp))
        }
    }
}

/**
 * One place for how long a change takes. The four values used to be literals in three
 * files: 180 in, 120 out, and 160 for the row stagger, which is the same class of change
 * answering three different questions about pace.
 */
object KfMotion {
    /** A screen or a row arriving. */
    const val EnterMs = 180
    /** One leaving, which is always quicker than the thing that replaces it. */
    const val ExitMs = 120
    /** The row stagger inside a list. */
    const val StaggerMs = 160
}

/** emptyState: 64dp of air, a 16px display title, one muted line, an action. */
@Composable
fun KfEmpty(title: String, detail: String, action: (@Composable () -> Unit)? = null) {
    val t = LocalTokens.current
    Column(
        Modifier.fillMaxWidth().padding(vertical = 64.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(title, style = kfDisplay(16))
        Text(
            detail,
            style = TextStyle(fontFamily = LocalTokens.current.ui, fontSize = 13.sp),
            color = LocalTokens.current.muted,
            textAlign = TextAlign.Center,
            modifier = Modifier.padding(top = t.space1.dp),
        )
        if (action != null) Box(Modifier.padding(top = t.space4.dp)) { action() }
    }
}

/** A .kf-setting-row: label over a hint, the control under it.
 *
 * The site holds the control to the right of the label, which works at 900 wide. At
 * 360 the control column is most of the row, so the label was squeezed to about
 * 112dp and its hint wrapped to four lines ("Used only for / selection, focus / and
 * active / indicators.") while the control sat in a box half empty beside it. On the
 * phone the control now takes its own line, which gives every control the same left
 * edge, the page gutter, and the label the full width. Same words, same order.
 */
@Composable
fun KfSettingRow(label: String, hint: String, control: @Composable () -> Unit) {
    val t = LocalTokens.current
    Column(Modifier.fillMaxWidth()) {
        Divider(color = t.lineStrong)
        Column(Modifier.fillMaxWidth().padding(top = t.space3.dp, bottom = t.space3.dp)) {
            Text(label, style = TextStyle(fontFamily = t.ui, fontSize = 13.sp), color = t.fg)
            Text(
                hint,
                style = TextStyle(fontFamily = t.ui, fontSize = 12.sp),
                color = t.muted,
                modifier = Modifier.padding(top = 2.dp),
            )
            Box(Modifier.padding(top = t.space2.dp)) { control() }
        }
    }
}

/** A section heading with its one-line detail and its action, as the site has it. */
@Composable
fun KfSection(title: String, detail: String, action: (@Composable () -> Unit)? = null) {
    val t = LocalTokens.current
    Row(Modifier.fillMaxWidth().padding(bottom = t.space3.dp), verticalAlignment = Alignment.Top) {
        Column(Modifier.weight(1f)) {
            Text(title, style = kfDisplay(17))
            Text(
                detail,
                style = TextStyle(fontFamily = t.ui, fontSize = 12.sp),
                color = t.muted,
                modifier = Modifier.padding(top = 2.dp),
            )
        }
        if (action != null) action()
    }
}

/** The page heading: eyebrow (Trove only), 24px title, mono subtitle. */
@Composable
fun KfHeading(title: String, subtitle: String? = null, eyebrow: String? = null, actions: (@Composable () -> Unit)? = null) {
    val t = LocalTokens.current
    Column(Modifier.fillMaxWidth().padding(bottom = t.space5.dp)) {
        if (eyebrow != null && t.eyebrow) KfLabel(eyebrow, modifier = Modifier.padding(bottom = t.space1.dp))
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Top) {
            Column(Modifier.weight(1f)) {
                Text(title, style = kfDisplay(24))
                if (subtitle != null) {
                    // Tracked capitals are a label, not a sentence: a subtitle long enough
                    // to wrap took five lines at 2.0x and pushed the first row off the
                    // screen. Below 1.3x the tracking stays; above it the subtitle is set
                    // in sentence case with normal spacing, so it costs one or two lines
                    // at the size where lines are scarce.
                    val scale = LocalDensity.current.fontScale
                    val tracked = scale < 1.3f
                    Text(
                        if (tracked) subtitle.uppercase() else subtitle,
                        style = TextStyle(
                            fontFamily = t.mono,
                            fontSize = 11.sp,
                            letterSpacing = if (tracked) 0.9.sp else 0.sp,
                        ),
                        color = t.muted,
                        modifier = Modifier.padding(top = t.space1.dp),
                    )
                }
            }
            if (actions != null) {
                Row(horizontalArrangement = Arrangement.spacedBy(t.space2.dp), verticalAlignment = Alignment.Top) { actions() }
            }
        }
    }
}

/** The row checkbox: the site's 16dp box, drawn inside a 48dp target. */
@Composable
fun KfCheck(checked: Boolean, description: String, onChange: (Boolean) -> Unit) {
    val t = LocalTokens.current
    val shape = RoundedCornerShape(2.dp)
    // 16dp is the site's size and it stays the drawn size. The thing a thumb has to
    // hit is 48dp, and that number is the one that decides whether selecting a file
    // works at all.
    Box(
        Modifier
            .size(48.dp)
            .toggleable(value = checked, role = Role.Checkbox, onValueChange = onChange)
            .semantics { contentDescription = description },
        contentAlignment = Alignment.CenterStart,
    ) {
        Box(
            Modifier
                // The 12dp of the target sits where the row's own padding was, so the
                // box draws exactly where it always drew and the target reaches 48dp.
                .padding(start = t.space3.dp)
                .size(t.space4.dp)
                .clip(shape)
                .background(if (checked) t.accent else t.surface)
                .border(1.dp, if (checked) t.accent else t.lineStrong, shape),
            contentAlignment = Alignment.Center,
        ) {
            if (checked) {
                Icon(
                    painterResource(com.kokofiles.app.R.drawable.kf_check),
                    contentDescription = null,
                    tint = t.accentFg,
                    modifier = Modifier.size(10.dp),
                )
            }
        }
    }
}

/** .kf-badge: a 20dp pill, mono, hairline border, optional state dot. */
@Composable
fun KfBadge(text: String, dot: Color? = null, color: Color? = null) {
    val t = LocalTokens.current
    Row(
        Modifier
            // heightIn, not height: a pill has to be as tall as the word inside it,
            // and at 200% a fixed 20dp let "password" draw outside its own border.
            .heightIn(min = t.space5.dp)
            .clip(RoundedCornerShape(999.dp))
            .border(1.dp, t.lineStrong, RoundedCornerShape(999.dp))
            .padding(horizontal = t.space2.dp, vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        if (dot != null) {
            Box(Modifier.size(6.dp).clip(RoundedCornerShape(999.dp)).background(dot))
        }
        Text(text, style = TextStyle(fontFamily = t.mono, fontSize = 11.sp), color = color ?: t.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/** The site's segmented control: the choice in use is the filled one. */
@Composable
fun KfSegmented(options: List<Pair<String, String>>, current: String, onPick: (String) -> Unit) {
    val t = LocalTokens.current
    Row(horizontalArrangement = Arrangement.spacedBy(t.space1.dp)) {
        for ((value, label) in options) {
            KfBtn(label, primary = value == current, small = true) { onPick(value) }
        }
    }
}

/**
 * Whether the app's own motion should run.
 *
 * Two things can turn it off: the switch in Settings, or the phone's animator
 * duration scale being zero, which is what Android reports when someone has
 * turned animations off for accessibility. Following the system by default is the
 * honest starting position: the switch then says what is actually happening.
 */
@Composable
fun motionEnabled(reducedMotion: String): Boolean {
    val context = LocalContext.current
    val systemReduced = remember {
        runCatching {
            android.provider.Settings.Global.getFloat(
                context.contentResolver,
                android.provider.Settings.Global.ANIMATOR_DURATION_SCALE,
                1f,
            ) == 0f
        }.getOrDefault(false)
    }
    return when (reducedMotion) {
        "reduce" -> false
        else -> !systemReduced
    }
}

/**
 * The site's stagger: rows arrive a few at a time instead of all at once. Short
 * and calm on purpose, and nothing at all when motion is off.
 */
@Composable
fun StaggerIn(index: Int, enabled: Boolean, content: @Composable () -> Unit) {
    var shown by remember { mutableStateOf(!enabled) }
    LaunchedEffect(enabled) {
        if (enabled) {
            kotlinx.coroutines.delay((index * 25L).coerceAtMost(250L))
            shown = true
        }
    }
    val alpha by androidx.compose.animation.core.animateFloatAsState(
        targetValue = if (shown) 1f else 0f,
        animationSpec = androidx.compose.animation.core.tween(KfMotion.EnterMs),
        label = "row-alpha",
    )
    val offset by androidx.compose.animation.core.animateFloatAsState(
        targetValue = if (shown) 0f else 8f,
        animationSpec = androidx.compose.animation.core.tween(KfMotion.EnterMs),
        label = "row-offset",
    )
    Box(
        Modifier.graphicsLayer {
            this.alpha = alpha
            translationY = offset.dp.toPx()
        },
    ) { content() }
}

/**
 * One row of a hairline card, when the card's rows are lazy items.
 *
 * A LazyColumn cannot draw a border around a range of its own items, so the card is
 * drawn by its rows instead: the first rounds its top corners and draws the top
 * hairline, the last rounds its bottom and draws the bottom one, and every row draws
 * its own two sides. Visually it is the same card, and the list stays lazy, which is
 * the whole point: a thousand composed rows cost a thousand rows of memory.
 */
/**
 * Say in the log when a piece of text did not fit.
 *
 * The accessibility dump reports the string Compose was given, not the string it drew: a
 * nav label showing "Conne…" is still "Connect" in the dump, so a check that reads only
 * the dump cannot see it. TextLayoutResult knows, because hasVisualOverflow is true
 * exactly when the text was clipped or ellipsised. The shared text components report
 * through this, and the capture fails a screen that logs one, so a clipped word is found
 * by the run rather than by whoever happens to open the picture.
 */
fun kfOverflowReporter(text: String): (androidx.compose.ui.text.TextLayoutResult) -> Unit = { result ->
    if (result.hasVisualOverflow) {
        android.util.Log.w("KFiles", "KF_TEXT_OVERFLOW " + text.replace('\n', ' '))
    }
}

/**
 * A file name that keeps its extension whole.
 *
 * A long name used to wrap wherever it ran out of room, so at 200% text the list drew
 * "budget-2026.c" and then "sv": the extension was cut in half, and a name cut inside its
 * extension reads as a damaged file rather than a long one.
 *
 * The name is measured before it is drawn, and if it does not fit, characters come out of
 * the middle until it does, so both ends survive: "budget-2…csv". Two earlier attempts
 * were wrong in instructive ways. Drawing the stem and the extension as two texts elided
 * correctly and broke every text matcher and screen reader that expects the whole name on
 * one node (the instrumented size test caught it). TextOverflow.MiddleEllipsis does not
 * exist in this Compose version, and it does not compile. Measuring first keeps one node
 * with the whole name in the accessibility tree, and only changes what is drawn.
 */
@Composable
fun KfFileName(
    name: String,
    modifier: Modifier = Modifier,
    style: TextStyle = kfText(),
) {
    val measurer = androidx.compose.ui.text.rememberTextMeasurer()
    androidx.compose.foundation.layout.BoxWithConstraints(modifier) {
        val room = constraints.maxWidth
        val shown = androidx.compose.runtime.remember(name, room, style) {
            if (room <= 0) {
                name
            } else {
                val widthOf = { candidate: String ->
                    measurer.measure(
                        androidx.compose.ui.text.AnnotatedString(candidate),
                        style, maxLines = 1,
                    ).size.width
                }
                if (widthOf(name) <= room) {
                    name
                } else {
                    // Keep the extension, and as much of the front of the name as fits.
                    val dot = name.lastIndexOf('.')
                    val tail = if (dot > 0 && name.length - dot in 2..9 && !name.substring(dot).contains(' ')) {
                        name.substring(dot)
                    } else {
                        ""
                    }
                    val head = name.substring(0, name.length - tail.length)
                    var keep = head.length
                    while (keep > 1 && widthOf(head.take(keep) + "…" + tail) > room) keep -= 1
                    head.take(keep) + "…" + tail
                }
            }
        }
        Text(shown, style = style, maxLines = 1, overflow = TextOverflow.Clip)
    }
}

@Composable
fun KfCardRow(first: Boolean, last: Boolean, content: @Composable RowScope.() -> Unit) {
    val t = LocalTokens.current
    val radius = t.radiusLg.dp
    val shape = RoundedCornerShape(
        topStart = if (first) radius else 0.dp,
        topEnd = if (first) radius else 0.dp,
        bottomStart = if (last) radius else 0.dp,
        bottomEnd = if (last) radius else 0.dp,
    )
    Column(
        Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(t.surface)
            .drawBehind {
                val w = 1.dp.toPx()
                drawRect(t.line, topLeft = Offset(0f, 0f), size = Size(w, size.height))
                drawRect(t.line, topLeft = Offset(size.width - w, 0f), size = Size(w, size.height))
                if (first) drawRect(t.line, topLeft = Offset(0f, 0f), size = Size(size.width, w))
                if (last) drawRect(t.line, topLeft = Offset(0f, size.height - w), size = Size(size.width, w))
            },
    ) {
        Row(
            // Vertical padding as well as horizontal: a row whose content is three
            // lines tall (a share's name, its URL and its state) used to grow to
            // exactly its text, so the card's edge cut the last line in half. One-line
            // rows are still the design's rowHeight, because that minimum wins.
            Modifier.fillMaxWidth().heightIn(min = t.rowHeight.dp)
                .padding(horizontal = t.rowPad.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(t.rowPad.dp),
            content = content,
        )
        if (!last) Divider(color = t.lineStrong)
    }
}

/**
 * Sizes the way the site prints them: one decimal below ten, none above it
 * ("87.9 KB", "234 KB"). Two clients that round the same file differently look
 * like a bug, so this lives next to the primitives that draw them.
 */
internal fun humanSize(bytes: Long): String {
    if (bytes < 1024) return "$bytes B"
    val units = listOf("KB", "MB", "GB", "TB")
    var value = bytes / 1024.0
    var i = 0
    while (value >= 1024 && i < units.lastIndex) { value /= 1024; i++ }
    return if (value < 10) String.format(java.util.Locale.US, "%.1f %s", value, units[i])
    else String.format(java.util.Locale.US, "%.0f %s", value, units[i])
}

private fun clockLabel(ms: Long): String {
    val total = (ms / 1000L).coerceAtLeast(0L)
    return String.format(java.util.Locale.US, "%02d:%02d", total / 60, total % 60)
}

private fun speedLabel(bytesPerSecond: Double): String =
    if (bytesPerSecond <= 0.0) "" else humanSize(bytesPerSecond.toLong()) + "/s"

/** The mono line under the bar: how far, how long, and what happened at the end. */
private fun transferState(context: android.content.Context, task: UploadTask): String = when (task.phase) {
    UploadPhase.Running ->
        context.getString(
            R.string.kit_transfer_running,
            humanSize(task.moved), humanSize(task.total), clockLabel(task.elapsedMs),
        )
    UploadPhase.Done ->
        context.getString(R.string.kit_transfer_done, humanSize(task.total), clockLabel(task.elapsedMs)) +
            // A resumed upload did not send the bytes the server already had, so the
            // end state says how much was already there instead of implying the whole
            // file travelled in that time.
            (if (task.alreadyThere > 0L) {
                context.getString(R.string.kit_transfer_already_there, humanSize(task.alreadyThere))
            } else {
                ""
            })
    UploadPhase.Cancelled ->
        context.getString(R.string.kit_transfer_cancelled, humanSize(task.moved), humanSize(task.total))
    UploadPhase.Failed ->
        context.getString(
            R.string.kit_transfer_failed,
            humanSize(task.moved), humanSize(task.total),
            task.error ?: context.getString(R.string.kit_unknown_error),
        )
    UploadPhase.Paused ->
        context.getString(R.string.kit_transfer_paused, humanSize(task.moved), humanSize(task.total))
}

/**
 * An upload, drawn where the person started it: the file's name, a bar, the bytes
 * the server has acknowledged, the speed, and a way out while it runs. The bar is
 * the accent, which the design reserves for an active indicator; the track is the
 * same hairline every row uses, so it reads as part of the list rather than a
 * floating banner.
 */
@Composable
fun KfTransferRow(task: UploadTask, onCancel: () -> Unit, onDismiss: () -> Unit, onResume: () -> Unit = {}) {
    val t = LocalTokens.current
    val context = LocalContext.current
    val shape = RoundedCornerShape(t.radiusLg.dp)
    val barColor = if (task.phase == UploadPhase.Failed) t.danger else t.accent
    Column(
        Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(t.surface)
            .border(1.dp, t.line, shape)
            .padding(14.dp)
            .semantics {
                contentDescription = when (task.phase) {
                    UploadPhase.Running -> context.getString(
                        R.string.kit_a11y_uploading, task.name, (task.fraction * 100).toInt(),
                    )
                    UploadPhase.Done -> context.getString(R.string.kit_a11y_uploaded, task.name)
                    UploadPhase.Cancelled -> context.getString(R.string.kit_a11y_cancelled, task.name)
                    UploadPhase.Failed -> context.getString(R.string.kit_a11y_failed, task.name)
                    UploadPhase.Paused -> context.getString(R.string.kit_a11y_paused, task.name)
                }
            },
    ) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(
                task.name, style = kfText(), maxLines = 1, overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
                onTextLayout = kfOverflowReporter(task.name),
            )
            if (task.phase == UploadPhase.Running && task.bytesPerSecond > 0.0) {
                Text(
                    speedLabel(task.bytesPerSecond), style = kfMono11(), color = t.muted,
                    modifier = Modifier.padding(start = t.space2.dp),
                )
            }
        }
        Box(Modifier.fillMaxWidth().padding(top = t.space2.dp).height(3.dp).clip(RoundedCornerShape(2.dp)).background(t.line)) {
            if (task.fraction > 0f) {
                Box(Modifier.fillMaxWidth(task.fraction).height(3.dp).background(barColor))
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(top = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(t.space2.dp),
        ) {
            Text(
                transferState(context, task), style = kfMono11(),
                color = if (task.phase == UploadPhase.Failed) t.danger else t.muted,
                maxLines = 2, modifier = Modifier.weight(1f),
            )
            when (task.phase) {
                UploadPhase.Running -> KfBtn(context.getString(R.string.cancel), small = true, onClick = onCancel)
                UploadPhase.Paused -> KfBtn(context.getString(R.string.kit_continue), small = true, primary = true, onClick = onResume)
                else -> KfBtn(context.getString(R.string.kit_dismiss), small = true, onClick = onDismiss)
            }
        }
    }
}
