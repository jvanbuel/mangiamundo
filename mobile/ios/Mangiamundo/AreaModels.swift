import Foundation

/// A city (every postal code in it), a single postal code, or the country or the world
/// around one.
struct Area: Codable, Equatable, Identifiable {
    /// Opaque, e.g. "osm-relation-196311".
    let id: String
    /// "Leuven", or "3000 Leuven" for a postal code.
    let name: String
    let kind: AreaKind
    /// Where it is, to tell same-named areas apart: "Flemish Brabant, Belgium".
    let detail: String?
    /// The country it lies in, e.g. "BE"; nil for the world.
    var country: String? = nil
    let lat: Double
    let lng: Double
}

enum AreaKind: String, Codable {
    case city
    case postalCode = "postal_code"
    /// A whole country, e.g. `country-be`.
    case country
    /// Every place the server knows, near or far.
    case world

    /// A kind this app doesn't know yet reads as a city instead of failing.
    init(from decoder: Decoder) throws {
        self = AreaKind(rawValue: try decoder.singleValueContainer().decode(String.self)) ?? .city
    }
}

/// How far loading an area's restaurants has come, from `/api/areas/{id}/progress`.
struct AreaProgress: Decodable, Equatable {
    /// 0 to 100.
    let percent: Int
    /// What is happening, e.g. "Looking for restaurants".
    let text: String
}

/// The areas a point lies in.
struct Located: Decodable {
    let city: Area?
    let postalCode: Area?

    var options: [Area] { [city, postalCode].compactMap { $0 } }
}

/// The area the user is exploring: a city or a postal code, found by GPS or a search.
struct SavedLocation: Codable, Equatable {
    var area: Area
    /// Where the map pin goes: the GPS position, or the area's centre.
    var lat: Double
    var lng: Double
    var fromGPS: Bool
    /// The city and postal code found at the GPS position, to switch between.
    var options: [Area] = []
    /// While the game is widened to a country or the world (`area`), the city or postal
    /// code it was widened from, and the areas it can be widened to.
    var home: Area? = nil
    var wider: [Area]? = nil

    /// The city or postal code, also while the game is widened.
    var here: Area { home ?? area }
}

/// What `/api/discover` says about its area: here, the areas to widen the game to.
struct DiscoverArea: Decodable {
    let id: String
    var wider: [Area] = []
}

/// What the game can be played on, narrowest first: `home` (the city or postal code), its
/// country and the world. `stored` is what was kept when the game was widened; before
/// that, `discover` says, once it is about `home`. Empty until something says.
func areaScopes(home: Area, stored: [Area]?, discover: DiscoverArea?) -> [Area] {
    let wider = stored ?? (discover?.id == home.id ? discover?.wider ?? [] : [])
    return wider.isEmpty ? [] : [home] + wider
}
