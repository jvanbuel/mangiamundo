package app.mangiamundo.core

/** The theme and card style everyone has from level 1. */
const val CLASSIC = "classic"

/** Rewards that a level unlocks, grouped by that level. */
data class LevelRewards(val level: Int, val rewards: List<LevelReward>)

/** Rewards grouped by the level that unlocks them, in level order. */
fun byLevel(rewards: List<LevelReward>): List<LevelRewards> =
    rewards.groupBy { it.level }.toSortedMap().map { (level, rs) -> LevelRewards(level, rs) }

/** The next level that unlocks something, and what; null past the last one. */
fun nextRewards(profile: Profile): LevelRewards? = byLevel(profile.rewards.filter { !it.unlocked }).firstOrNull()

private fun LevelRewardKind.label() = when (this) {
    LevelRewardKind.TITLE -> "title"
    LevelRewardKind.THEME -> "map theme"
    LevelRewardKind.CARD -> "share card"
    LevelRewardKind.UNKNOWN -> "reward"
}

/** What a kind of reward is called: "title", "map theme" or "share card". */
val LevelReward.kindLabel: String get() = kind.label()

/** "Flavour Voyager title and Night Market share card". */
fun describe(rewards: List<LevelReward>): String {
    val parts = rewards.map { "${it.name} ${it.kindLabel}" }
    return if (parts.size > 1) parts.dropLast(1).joinToString(", ") + " and " + parts.last() else parts.firstOrNull() ?: ""
}

/**
 * The theme or card style to show: [chosen] while the level has it unlocked, and classic
 * otherwise, as after check-ins are taken back.
 */
fun shownReward(profile: Profile?, kind: LevelRewardKind, chosen: String): String =
    if (profile?.rewards?.any { it.kind == kind && it.id == chosen && it.unlocked } == true) chosen else CLASSIC
