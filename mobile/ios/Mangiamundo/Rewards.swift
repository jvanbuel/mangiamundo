import SwiftUI

/// Rewards that a level unlocks, grouped by that level.
struct LevelRewards: Identifiable {
    let level: Int
    let rewards: [LevelReward]
    var id: Int { level }
}

/// Rewards grouped by the level that unlocks them, in level order.
func byLevel(_ rewards: [LevelReward]) -> [LevelRewards] {
    Dictionary(grouping: rewards, by: \.level)
        .sorted { $0.key < $1.key }
        .map { LevelRewards(level: $0.key, rewards: $0.value) }
}

/// The next level that unlocks something, and what; nil past the last one.
func nextRewards(_ profile: Profile) -> LevelRewards? {
    byLevel((profile.rewards ?? []).filter { !$0.unlocked }).first
}

/// "Flavour Voyager title and Night Market share card".
func describe(_ rewards: [LevelReward]) -> String {
    let parts = rewards.map { "\($0.name) \($0.kind.label)" }
    guard let last = parts.last else { return "" }
    return parts.count > 1 ? parts.dropLast().joined(separator: ", ") + " and " + last : last
}

/// The theme or card style to show: `chosen` while the level has it unlocked, and classic
/// otherwise, as after check-ins are taken back.
func shownReward(_ profile: Profile?, _ kind: LevelRewardKind, _ chosen: String) -> String {
    let unlocked = profile?.rewards?.contains { $0.kind == kind && $0.id == chosen && $0.unlocked } ?? false
    return unlocked ? chosen : Palette.classic
}

/// Sea at the top left, land below the diagonal, and a lit country as a dot.
struct RewardSwatch: View {
    let colors: [UInt32]
    var size: CGFloat = 24

    var body: some View {
        Canvas { context, area in
            context.fill(Path(area), with: .color(Color(hex: colors[1])))
            var sea = Path()
            sea.move(to: .zero)
            sea.addLine(to: CGPoint(x: area.width, y: 0))
            sea.addLine(to: CGPoint(x: 0, y: area.height))
            sea.closeSubpath()
            context.fill(sea, with: .color(Color(hex: colors[0])))
            let r = area.width * 0.21
            let dot = CGRect(x: area.width * 0.68 - r, y: area.height * 0.62 - r, width: r * 2, height: r * 2)
            context.fill(Path(ellipseIn: dot), with: .color(Color(hex: colors[2])))
        }
        .frame(width: size, height: size)
        .clipShape(RoundedRectangle(cornerRadius: size * 0.29))
        .overlay(RoundedRectangle(cornerRadius: size * 0.29).strokeBorder(Theme.line))
        .accessibilityHidden(true)
    }
}

extension LevelReward {
    var swatch: [UInt32]? { Palette.swatches[kind]?[id] }
}

/// "Level 3 unlocks the …" and, opened, every level's rewards with a way to use them.
struct RewardsSummary: View {
    let profile: Profile
    @Environment(AppModel.self) private var model
    @State private var open = false

    var body: some View {
        let rewards = profile.rewards ?? []
        if !rewards.isEmpty {
            VStack(alignment: .leading, spacing: 12) {
                Button { withAnimation(.snappy) { open.toggle() } } label: {
                    HStack(spacing: 8) {
                        Image(systemName: "gift").foregroundStyle(Theme.accentText)
                        Group {
                            if let next = nextRewards(profile) {
                                Text("Level \(next.level)").font(Theme.font(.footnote, .extraBold))
                                    + Text(" unlocks the \(describe(next.rewards))")
                            } else {
                                Text("Every reward unlocked. Well eaten!")
                            }
                        }
                        .font(Theme.font(.footnote))
                        .foregroundStyle(Theme.text)
                        .multilineTextAlignment(.leading)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        Text("\(rewards.filter(\.unlocked).count)/\(rewards.count)")
                            .font(Theme.font(.caption, .bold))
                            .monospacedDigit()
                            .foregroundStyle(Theme.muted)
                        Image(systemName: open ? "chevron.up" : "chevron.down")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(Theme.muted)
                    }
                    .padding(.horizontal, 10)
                    .padding(.vertical, 8)
                    .background(Theme.panelRaised, in: RoundedRectangle(cornerRadius: 10))
                }
                .buttonStyle(.plain)
                .accessibilityHint(open ? "Hides the rewards" : "Shows every level's rewards")
                if open { ladder(rewards) }
            }
        }
    }

    private func ladder(_ rewards: [LevelReward]) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            ForEach(byLevel(rewards)) { level in
                let reached = level.level <= profile.level
                HStack(alignment: .top, spacing: 10) {
                    Text("\(level.level)")
                        .font(Theme.font(.caption, .extraBold))
                        .foregroundStyle(reached ? Theme.onAccent : Theme.muted)
                        .frame(width: 28, height: 28)
                        .background(reached ? Theme.accent : Theme.track, in: Circle())
                        .overlay(Circle().strokeBorder(reached ? Color.clear : Theme.line))
                        .accessibilityLabel("Level \(level.level)")
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(level.rewards, id: \.key) { row($0) }
                    }
                }
            }
        }
    }

    private func inUse(_ r: LevelReward) -> Bool {
        switch r.kind {
        case .theme: model.shownPalette == r.id
        case .card: model.shownCardStyle == r.id
        case .title, .unknown: r.name == profile.title
        }
    }

    private func row(_ r: LevelReward) -> some View {
        HStack(spacing: 10) {
            Group {
                if let swatch = r.swatch {
                    RewardSwatch(colors: swatch)
                } else {
                    Image(systemName: "rosette")
                        .foregroundStyle(Theme.discoveredText)
                        .frame(width: 24, height: 24)
                }
            }
            .opacity(r.unlocked ? 1 : 0.55)
            VStack(alignment: .leading, spacing: 1) {
                Text(r.name).font(Theme.font(.subheadline, .bold))
                Text("\(r.kind.label) · \(r.description)")
                    .font(Theme.font(.caption))
                    .foregroundStyle(Theme.muted)
            }
            .opacity(r.unlocked ? 1 : 0.55)
            .frame(maxWidth: .infinity, alignment: .leading)
            if !r.unlocked {
                Image(systemName: "lock.fill")
                    .font(.footnote)
                    .foregroundStyle(Theme.muted)
                    .accessibilityLabel("Unlocks at level \(r.level)")
            } else if r.kind == .theme || r.kind == .card {
                let using = inUse(r)
                Button(using ? "In use" : "Use") { model.use(r) }
                    .buttonStyle(.plain)
                    .font(Theme.font(.caption, .extraBold))
                    .foregroundStyle(using ? Theme.onAccent : Theme.accentText)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 4)
                    .background(using ? Theme.accent : Theme.panel, in: Capsule())
                    .overlay(Capsule().strokeBorder(using ? Theme.accent : Theme.line))
                    .accessibilityLabel("Use the \(r.name) \(r.kind.label)")
                    .accessibilityAddTraits(using ? .isSelected : [])
            } else if inUse(r) {
                Text("Yours").font(Theme.font(.caption, .extraBold)).foregroundStyle(Theme.discoveredText)
            }
        }
    }
}

/// Chips for the unlocked rewards of `kind` with their swatches, the chosen one selected.
/// Nothing shows while only the classic one is unlocked.
struct RewardPicker: View {
    let rewards: [LevelReward]
    let kind: LevelRewardKind
    let chosen: String
    var label: String?
    @Environment(AppModel.self) private var model

    var body: some View {
        let options = rewards.filter { $0.kind == kind && $0.unlocked }
        if options.count > 1 {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    if let label {
                        Text(label).font(Theme.font(.caption)).foregroundStyle(Theme.muted)
                    }
                    ForEach(options) { r in
                        let selected = r.id == chosen
                        Button { model.use(r) } label: {
                            HStack(spacing: 6) {
                                if let swatch = r.swatch { RewardSwatch(colors: swatch, size: 18) }
                                Text(r.name)
                            }
                            .font(Theme.font(.footnote, .bold))
                            .foregroundStyle(selected ? Theme.onAccent : Theme.text)
                            .padding(.horizontal, 10)
                            .padding(.vertical, 6)
                            .background(selected ? Theme.accent : Theme.panel, in: Capsule())
                            .overlay(Capsule().strokeBorder(selected ? Theme.accent : Theme.line))
                        }
                        .buttonStyle(.plain)
                        .accessibilityAddTraits(selected ? .isSelected : [])
                    }
                }
            }
        }
    }
}
