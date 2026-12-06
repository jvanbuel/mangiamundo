package app.mangiamundo.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CardGiftcard
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.WorkspacePremium
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import app.mangiamundo.core.LevelReward
import app.mangiamundo.core.LevelRewardKind
import app.mangiamundo.core.Profile
import app.mangiamundo.core.byLevel
import app.mangiamundo.core.describe
import app.mangiamundo.core.kindLabel
import app.mangiamundo.core.nextRewards

/** The level-reward choices in use, and how to change them; null where they can't be changed. */
data class RewardChoices(val palette: String, val cardStyle: String, val onUse: (LevelReward) -> Unit)

private fun LevelReward.swatch(): List<Color>? = when (kind) {
    LevelRewardKind.THEME -> SWATCHES["theme"]?.get(id)
    LevelRewardKind.CARD -> SWATCHES["card"]?.get(id)
    else -> null
}

/** Sea at the top left, land below the diagonal, and a lit country as a dot. */
@Composable
fun RewardSwatch(colors: List<Color>, modifier: Modifier = Modifier) {
    val line = LocalAppColors.current.line
    val shape = RoundedCornerShape(7.dp)
    Box(
        modifier
            .size(24.dp)
            .clip(shape)
            .drawBehind {
                drawRect(colors[1])
                drawPath(Path().apply { moveTo(0f, 0f); lineTo(size.width, 0f); lineTo(0f, size.height); close() }, colors[0])
                drawCircle(colors[2], radius = size.minDimension * 0.21f, center = Offset(size.width * 0.68f, size.height * 0.62f))
            }
            .border(1.dp, line, shape),
    )
}

/** "Level 3 unlocks the …" and, opened, every level's rewards with a way to use them. */
@Composable
fun RewardsSummary(profile: Profile, choices: RewardChoices?, startOpen: Boolean = false) {
    if (profile.rewards.isEmpty()) return
    val colors = LocalAppColors.current
    var open by rememberSaveable { mutableStateOf(startOpen) }
    val next = nextRewards(profile)
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(
            Modifier
                .clip(RoundedCornerShape(10.dp))
                .clickable(role = Role.Button, onClickLabel = if (open) "Hide rewards" else "Show rewards") { open = !open }
                .background(colors.panelRaised)
                .padding(horizontal = 10.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Icon(Icons.Rounded.CardGiftcard, contentDescription = null, tint = colors.accentText, modifier = Modifier.size(18.dp))
            Text(
                if (next == null) {
                    buildAnnotatedString { append("Every reward unlocked. Well eaten!") }
                } else {
                    buildAnnotatedString {
                        withStyle(SpanStyle(fontWeight = FontWeight.ExtraBold)) { append("Level ${next.level}") }
                        append(" unlocks the ${describe(next.rewards)}")
                    }
                },
                style = MaterialTheme.typography.bodySmall,
                color = colors.text,
                modifier = Modifier.weight(1f),
            )
            Text(
                "${profile.rewards.count { it.unlocked }}/${profile.rewards.size}",
                style = MaterialTheme.typography.labelMedium,
                color = colors.muted,
            )
            Icon(if (open) Icons.Rounded.ExpandLess else Icons.Rounded.ExpandMore, contentDescription = null, tint = colors.muted, modifier = Modifier.size(18.dp))
        }
        if (open) RewardsLadder(profile, choices)
    }
}

@Composable
private fun RewardsLadder(profile: Profile, choices: RewardChoices?) {
    val colors = LocalAppColors.current
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        for (level in byLevel(profile.rewards)) {
            val reached = level.level <= profile.level
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    Modifier
                        .size(28.dp)
                        .clip(CircleShape)
                        .background(if (reached) colors.accent else colors.track)
                        .then(if (reached) Modifier else Modifier.border(1.dp, colors.line, CircleShape))
                        .semantics { contentDescription = "Level ${level.level}" },
                    contentAlignment = Alignment.Center,
                ) {
                    Text("${level.level}", style = MaterialTheme.typography.labelMedium, color = if (reached) colors.onAccent else colors.muted)
                }
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (r in level.rewards) RewardRow(r, profile, choices)
                }
            }
        }
    }
}

@Composable
private fun RewardRow(r: LevelReward, profile: Profile, choices: RewardChoices?) {
    val colors = LocalAppColors.current
    val inUse = when (r.kind) {
        LevelRewardKind.THEME -> choices?.palette == r.id
        LevelRewardKind.CARD -> choices?.cardStyle == r.id
        else -> r.name == profile.title
    }
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        val faded = Modifier.alpha(if (r.unlocked) 1f else 0.55f)
        val swatch = r.swatch()
        if (swatch != null) {
            RewardSwatch(swatch, faded)
        } else {
            Icon(Icons.Rounded.WorkspacePremium, contentDescription = null, tint = colors.discoveredText, modifier = faded.size(24.dp).padding(2.dp))
        }
        Column(faded.weight(1f)) {
            Text(r.name, style = MaterialTheme.typography.titleSmall, color = colors.text)
            Text("${r.kindLabel} · ${r.description}", style = MaterialTheme.typography.bodySmall, color = colors.muted)
        }
        when {
            !r.unlocked -> Icon(Icons.Rounded.Lock, contentDescription = "Unlocks at level ${r.level}", tint = colors.muted, modifier = Modifier.size(18.dp))
            choices != null && (r.kind == LevelRewardKind.THEME || r.kind == LevelRewardKind.CARD) -> UseButton(r, inUse) { choices.onUse(r) }
            r.kind == LevelRewardKind.TITLE && inUse -> Text("Yours", style = MaterialTheme.typography.labelMedium, color = colors.discoveredText)
        }
    }
}

/** A small pill: "Use", or filled "In use" for the reward chosen. */
@Composable
private fun UseButton(r: LevelReward, inUse: Boolean, onClick: () -> Unit) {
    val colors = LocalAppColors.current
    val shape = RoundedCornerShape(50)
    Box(
        Modifier
            .clip(shape)
            .background(if (inUse) colors.accent else colors.panel)
            .border(1.dp, if (inUse) colors.accent else colors.line, shape)
            .clickable(role = Role.Button, onClickLabel = "Use the ${r.name} ${r.kindLabel}", onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 4.dp),
    ) {
        Text(if (inUse) "In use" else "Use", style = MaterialTheme.typography.labelMedium, color = if (inUse) colors.onAccent else colors.accentText)
    }
}

/**
 * Chips for the unlocked rewards of [kind] with their swatches, the [chosen] one selected.
 * Nothing shows while only the classic one is unlocked.
 */
@Composable
fun RewardPicker(
    rewards: List<LevelReward>,
    kind: LevelRewardKind,
    chosen: String,
    onPick: (LevelReward) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
) {
    val options = rewards.filter { it.kind == kind && it.unlocked }
    if (options.size < 2) return
    Row(
        modifier.horizontalScroll(rememberScrollState()),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (label != null) Text(label, style = MaterialTheme.typography.bodySmall, color = LocalAppColors.current.muted)
        for (r in options) {
            FilterChip(
                selected = r.id == chosen,
                onClick = { onPick(r) },
                label = { Text(r.name) },
                leadingIcon = r.swatch()?.let { { RewardSwatch(it, Modifier.size(18.dp)) } },
            )
        }
    }
}
