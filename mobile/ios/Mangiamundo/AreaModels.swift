import Foundation

/// A city (every postal code in it), a single postal code, or a whole country where the
/// server serves one as a single area (Belgium, so far).
struct Area: Codable, Equatable, Identifiable {
    /// Opaque, e.g. "osm-relation-196311".
    let id: String
    /// "Leuven", or "3000 Leuven" for a postal code.
    let name: String
    let kind: AreaKind
    /// Where it is, to tell same-named areas apart: "Flemish Brabant, Belgium".
    let detail: String?
    let lat: Double
    let lng: Double
}

enum AreaKind: String, Codable {
    case city
    case postalCode = "postal_code"
    case country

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
    let country: Area?

    /// The areas to switch between, widest first.
    var options: [Area] { [country, city, postalCode].compactMap { $0 } }

    /// The area to show: the one of the `kept` kind when there is one, else the city.
    func pick(keeping kept: AreaKind?) -> Area? {
        let other: Area?
        switch kept {
        case .country: other = country
        case .postalCode: other = postalCode
        case .city, nil: other = nil
        }
        return other ?? city ?? postalCode
    }
}

/// The area the user is exploring: a city or a postal code, found by GPS or a search.
struct SavedLocation: Codable, Equatable {
    var area: Area
    /// Where the map pin goes: the GPS position, or the area's centre.
    var lat: Double
    var lng: Double
    var fromGPS: Bool
    /// The country, city and postal code found at the GPS position, to switch between.
    var options: [Area] = []
}
