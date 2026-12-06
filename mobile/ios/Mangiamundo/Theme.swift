import SwiftUI
import UIKit

/// The palette of web/src/app.css, so every client looks the same: blue for the app
/// and for countries still to discover, gold once a country is tasted, and a
/// sparkling diamond once it is completed. Each colour follows the system light/dark
/// setting, and the map theme a level unlocked recolours the app and the map (see
/// `Palette`); medal colours stay the same on every theme.
enum Theme {
    static let bg = Color(light: 0xF2F5F8, dark: 0x0D1A28, role: .bg)
    static let panel = Color(light: 0xFFFFFF, dark: 0x132536, role: .panel)
    static let panelRaised = Color(light: 0xEEF3F8, dark: 0x1A3047, role: .panelRaised)
    static let line = Color(light: 0xD5DEE8, dark: 0x28425D, role: .line)
    static let text = Color(light: 0x14263A, dark: 0xEAF1F8, role: .text)
    static let muted = Color(light: 0x5A6A7D, dark: 0x93A6BB, role: .muted)
    static let accent = Color(light: 0x2873C2, dark: 0x5BA6EE, role: .accent)
    static let onAccent = Color(light: 0xFFFFFF, dark: 0x07182A, role: .onAccent)
    /// Accent-coloured text on tinted backgrounds.
    static let accentText = Color(light: 0x1D5A9E, dark: 0x8CC3F5, role: .accentText)
    static let danger = Color(light: 0xB3261E, dark: 0xFF9D8A)
    static let ocean = Color(light: 0xDBE5EF, dark: 0x0A1726, role: .ocean)
    static let land = Color(light: 0xFBFAF7, dark: 0x22364B, role: .land)
    static let mapBorder = Color(light: 0xCFD8E2, dark: 0x0A1726, role: .mapBorder)
    static let available = Color(light: 0x2873C2, dark: 0x3B8FD9, role: .available)
    static let availableEdge = Color(light: 0x1D5A9E, dark: 0x8CC3F5, role: .availableEdge)
    static let discovered = Color(light: 0xE0A100, dark: 0xF2C14E)
    static let discoveredEdge = Color(light: 0x8A6200, dark: 0xF2C14E)
    static let discoveredText = Color(light: 0x7A5600, dark: 0xF2C14E)
    static let onDiscovered = Color(light: 0x3D2A00, dark: 0x2A1A00)
    static let platinum = Color(light: 0xC3C8D0, dark: 0xC9CED6)
    static let platinumEdge = Color(light: 0x5F6773, dark: 0xEEF1F5)
    /// Platinum as a surface: a cool metallic sheen.
    static let platinumMetal = LinearGradient(
        stops: [
            .init(color: Color(hex: 0xF4F6F8), location: 0),
            .init(color: Color(hex: 0xC3C8D0), location: 0.45),
            .init(color: Color(hex: 0xEEF0F3), location: 0.6),
            .init(color: Color(hex: 0xAAB1BB), location: 1),
        ],
        startPoint: .topLeading,
        endPoint: .bottomTrailing
    )
    /// The diamond's base fill on the map.
    static let completed = Color(light: 0xE3F5FE, dark: 0xE3F5FE)
    static let completedEdge = Color(light: 0x2F8FC4, dark: 0x8FD6FF)
    static let completedFacet = Color(light: 0x8FCDEF, dark: 0x8FCDEF)
    static let onCompleted = Color(light: 0x0B4A6B, dark: 0x0B4A6B)
    /// Limited-time events and celebrations: something to act on, so the action colour.
    static let event = Theme.accent
    /// The empty part of a progress bar, and its outline.
    static let track = Color(light: 0xDBE2EA, dark: 0x24405C, role: .track)
    static let trackEdge = Color(light: 0x8796A8, dark: 0x57708C)

    /// The diamond as a surface: icy, with a hint of prism.
    static let diamond = LinearGradient(
        stops: [
            .init(color: Color(hex: 0xF7FDFF), location: 0),
            .init(color: Color(hex: 0xC9ECFD), location: 0.35),
            .init(color: Color(hex: 0xF1EAFF), location: 0.5),
            .init(color: Color(hex: 0xBDE5FB), location: 0.65),
            .init(color: Color(hex: 0xF0FBFF), location: 1),
        ],
        startPoint: .topLeading,
        endPoint: .bottomTrailing
    )

    /// A full progress bar in icy blue with a bright band.
    static let diamondBar = LinearGradient(
        colors: [completedEdge, Color(hex: 0xBFEAFF), completedEdge],
        startPoint: .leading,
        endPoint: .trailing
    )

    /// Nunito, a rounded sans used in heavy weights. Sizes follow the system text
    /// styles, so text still scales with the user's Dynamic Type setting.
    enum Weight: String {
        case regular = "Nunito-Regular"
        case medium = "Nunito-Medium"
        case semibold = "Nunito-SemiBold"
        case bold = "Nunito-Bold"
        case extraBold = "Nunito-ExtraBold"
        case black = "Nunito-Black"
    }

    static func font(_ style: Font.TextStyle, _ weight: Weight = .medium) -> Font {
        let size: CGFloat
        switch style {
        case .largeTitle: size = 34
        case .title: size = 28
        case .title2: size = 22
        case .title3: size = 20
        case .headline: size = 17
        case .subheadline: size = 15
        case .callout: size = 16
        case .footnote: size = 13
        case .caption: size = 12
        case .caption2: size = 11
        default: size = 17
        }
        return .custom(weight.rawValue, size: size, relativeTo: style)
    }

}

extension Color {
    /// The same colour in light and dark mode.
    init(hex: UInt32) { self.init(light: hex, dark: hex) }

    /// A colour for light and dark mode that a map theme can replace in the [role] it plays.
    init(light: UInt32, dark: UInt32, role: Palette.Role? = nil) {
        self.init(uiColor: UIColor { traits in
            let pair = role.flatMap { Palette.colors[traits.palette]?[$0] } ?? (light, dark)
            let hex = traits.userInterfaceStyle == .dark ? pair.dark : pair.light
            return UIColor(
                red: CGFloat((hex >> 16) & 0xFF) / 255,
                green: CGFloat((hex >> 8) & 0xFF) / 255,
                blue: CGFloat(hex & 0xFF) / 255,
                alpha: 1
            )
        })
    }
}

/// The map themes levels unlock: the colours of web/src/lib/palettes.css over the
/// classic ones. The theme in use travels as a trait, so every colour above follows it
/// the way it follows dark mode, without views being rebuilt.
enum Palette {
    static let classic = "classic"

    enum Role {
        case bg, panel, panelRaised, line, text, muted, accent, onAccent, accentText
        case ocean, land, mapBorder, available, availableEdge, track
    }

    typealias Pair = (light: UInt32, dark: UInt32)

    static let colors: [String: [Role: Pair]] = [
        "night-market": [
            .bg: (0xF7F1FA, 0x120A1F), .panel: (0xFFFFFF, 0x1B1030), .panelRaised: (0xF3E9F8, 0x251742),
            .line: (0xE3D3EC, 0x3A2660), .ocean: (0xECE0F4, 0x0D0619), .land: (0xFFFAFD, 0x2A1D45),
            .mapBorder: (0xDCCBE6, 0x0D0619), .accent: (0xB8227A, 0xFF5CB6), .accentText: (0x9A1A66, 0xFF9AD3),
            .onAccent: (0xFFFFFF, 0x22041A), .available: (0xD0368F, 0xE0409A), .availableEdge: (0x9A1A66, 0xFF8CC8),
            .track: (0xEADCF1, 0x33215A),
        ],
        "spice-route": [
            .bg: (0xFAF3EA, 0x1C120C), .panel: (0xFFFDF9, 0x26180F), .panelRaised: (0xF5E9D9, 0x322016),
            .line: (0xE6D3BB, 0x4A3122), .ocean: (0xECDCC2, 0x150D08), .land: (0xFFFAF2, 0x3A271B),
            .mapBorder: (0xD9C3A3, 0x150D08), .accent: (0xB4442A, 0xF08A5D), .accentText: (0x94361F, 0xF5AD8B),
            .onAccent: (0xFFFFFF, 0x2A0F04), .available: (0xC4512F, 0xE06A3C), .availableEdge: (0x8E3820, 0xF5AD8B),
            .track: (0xECDCC8, 0x432C1E),
        ],
        "atlas": [
            .bg: (0xF1E8D6, 0x17150F), .panel: (0xFBF6EA, 0x211E16), .panelRaised: (0xEFE4CD, 0x2B271D),
            .line: (0xD8C8A6, 0x433C2C), .text: (0x2F2618, 0xEFE6D2), .muted: (0x6E5F45, 0xB3A688),
            .ocean: (0xCDDBD2, 0x10130F), .land: (0xF8F0DC, 0x36311F),
            .mapBorder: (0xB9A682, 0x10130F), .accent: (0x2F6F62, 0x6FBFA9), .accentText: (0x24584D, 0x9AD6C4),
            .onAccent: (0xFFFFFF, 0x0B211B), .available: (0x3A7D6E, 0x4FA38D), .availableEdge: (0x24584D, 0x9AD6C4),
            .track: (0xE2D5B8, 0x3A3427),
        ],
        "aurora": [
            .bg: (0xEEF1F8, 0x07121C), .panel: (0xFFFFFF, 0x0D1B29), .panelRaised: (0xE9EDF8, 0x142638),
            .line: (0xD3DCEC, 0x233D55), .ocean: (0xDFE3F7, 0x050C16), .land: (0xFBFCFF, 0x1B2D40),
            .mapBorder: (0xCFD5EA, 0x050C16), .accent: (0x5B3FD9, 0x9D86FF), .accentText: (0x4A30B8, 0xC0B2FF),
            .onAccent: (0xFFFFFF, 0x150A3A), .available: (0x6A4EE8, 0x7C5CFF), .availableEdge: (0x4A30B8, 0xB9A8FF),
            .track: (0xDDE2F2, 0x1E3448),
        ],
    ]

    /// Three colours to preview a map theme or card style by: sea, land, and a lit country.
    static let swatches: [LevelRewardKind: [String: [UInt32]]] = [
        .theme: [
            "classic": [0xDBE5EF, 0xFBFAF7, 0x2873C2],
            "night-market": [0x1A0F2E, 0x2E2148, 0xE0409A],
            "spice-route": [0xECDCC2, 0xFFFAF2, 0xC4512F],
            "atlas": [0xCDDBD2, 0xF8F0DC, 0x3A7D6E],
            "aurora": [0x0D1B29, 0x1B2D40, 0x7C5CFF],
        ],
        .card: [
            "classic": [0xDBE5EF, 0xFFFFFF, 0x2873C2],
            "postcard": [0xD6E4DE, 0xFBF4E4, 0xB5462F],
            "night-market": [0x1A0F2E, 0x140A24, 0xE0409A],
            "gilded": [0x1F2A38, 0x16202C, 0xE0A100],
            "aurora": [0x1D0F3A, 0x2EE6A8, 0x7C5CFF],
        ],
    ]
}

/// The map theme in use, as a trait so dynamic colours can read it.
struct PaletteTrait: UITraitDefinition {
    static let defaultValue = Palette.classic
    /// Dynamic colours resolve again when it changes, as for dark mode.
    static let affectsColorAppearance = true
}

extension UITraitCollection {
    var palette: String { self[PaletteTrait.self] }
}

extension UIMutableTraits {
    var palette: String {
        get { self[PaletteTrait.self] }
        set { self[PaletteTrait.self] = newValue }
    }
}

/// The map theme in use in SwiftUI, passed on to the trait above.
struct PaletteKey: EnvironmentKey, UITraitBridgedEnvironmentKey {
    static let defaultValue = Palette.classic

    static func read(from traitCollection: UITraitCollection) -> String { traitCollection.palette }

    static func write(to mutableTraits: inout UIMutableTraits, value: String) { mutableTraits.palette = value }
}

extension EnvironmentValues {
    var palette: String {
        get { self[PaletteKey.self] }
        set { self[PaletteKey.self] = newValue }
    }
}
