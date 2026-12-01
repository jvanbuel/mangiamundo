//! Overpass queries.

use crate::catalog::{self, CUISINES};
use crate::geo::Bbox;

/// The kinds of place that count, as an Overpass tag filter.
const AMENITIES: &str = "[\"amenity\"~\"^(restaurant|fast_food|cafe|pub|bar)$\"]";

/// One element by its place id (`osm-node-123`), only while it is still a restaurant or the
/// like. `None` for ids that aren't OpenStreetMap elements.
pub(super) fn element_query(id: &str) -> Option<String> {
    let (kind, n) = id.strip_prefix("osm-")?.split_once('-')?;
    let n: u64 = n.parse().ok()?;
    matches!(kind, "node" | "way" | "relation")
        .then(|| format!("[out:json][timeout:25];{kind}(id:{n}){AMENITIES};out center tags;"))
}

/// Restaurants in the area's bounding box; [`Overpass::search`] keeps the ones inside the
/// outline. A box query works for every area, also postal codes Overpass has no area for.
///
/// [`Overpass::search`]: super::Overpass
pub(super) fn query(b: Bbox, timeout_secs: u64) -> String {
    // Full precision: rounding could cut off a place just inside an edge.
    let b = format!("({},{},{},{})", b.south, b.west, b.north, b.east);
    format!("[out:json][timeout:{timeout_secs}];nwr{AMENITIES}[\"cuisine\"][\"name\"]{b};out center tags;")
}

/// Which places can have unknown food: cafés, pubs and bars without a cuisine mostly serve
/// none to speak of.
const MEALS: &str = "[\"amenity\"~\"^(restaurant|fast_food)$\"]";

/// [`query`], plus the named restaurants with no `cuisine` at all, for the import.
pub(super) fn import_query(b: Bbox, timeout_secs: u64) -> String {
    let b = format!("({},{},{},{})", b.south, b.west, b.north, b.east);
    format!(
        "[out:json][timeout:{timeout_secs}];\
         (nwr{AMENITIES}[\"cuisine\"][\"name\"]{b};nwr{MEALS}[!\"cuisine\"][\"name\"]{b};);\
         out center tags;"
    )
}

/// Restaurants in a whole country (by its ISO code) whose `cuisine` names a national
/// cuisine. Only those: a country has far more pizza, burger and coffee places than the
/// game counts, and the answer has to fit the server's memory.
pub(super) fn country_query(code: &str, timeout_secs: u64) -> String {
    let tags = cuisine_filter(CUISINES.iter().flat_map(|c| c.osm));
    let code = code.to_uppercase();
    format!(
        "[out:json][timeout:{timeout_secs}][maxsize:536870912];\
         area[\"ISO3166-1\"=\"{code}\"][\"admin_level\"=\"2\"]->.country;\
         nwr{AMENITIES}{tags}[\"name\"](area.country);\
         out center tags;"
    )
}

/// Restaurants anywhere in the world serving one country's food, the first `limit` of them
/// by id: a cuisine as common as Italian has far more than the server needs or could hold.
/// The cuisine goes first, so Overpass starts from the far smaller set it picks out.
pub(super) fn world_query(code: &str, timeout_secs: u64, limit: usize) -> String {
    let tags = cuisine_filter(catalog::cuisine_tags(code).iter());
    format!(
        "[out:json][timeout:{timeout_secs}];\
         nwr{tags}{AMENITIES}[\"name\"];\
         out center tags {limit};"
    )
}

/// A `cuisine` filter matching any of the tags. A value is one cuisine or a list
/// ("thai;vietnamese"), mapped with spaces or underscores.
fn cuisine_filter<'a>(tags: impl Iterator<Item = &'a &'static str>) -> String {
    let tags = tags
        .map(|t| t.replace('_', "[_ ]"))
        .collect::<Vec<_>>()
        .join("|");
    format!("[\"cuisine\"~\"(^ *|[;,] *)({tags}) *([;,]|$)\",i]")
}
