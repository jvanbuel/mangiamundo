-- Places serving a national cuisine anywhere in the world, from a slow weekly import:
-- one Overpass query per national cuisine (`job`, the country's code), at most a fixed
-- number of places each. Feeds the world area and the nearest places of a country, never
-- a city or postal code: the copy is far from complete there. Countries are derived from
-- `cuisine` when read, as for `osm_places`.
CREATE TABLE world_places (
    id      TEXT PRIMARY KEY,
    job     TEXT NOT NULL,
    name    TEXT NOT NULL,
    lat     REAL NOT NULL,
    lng     REAL NOT NULL,
    address TEXT,
    url     TEXT,
    cuisine TEXT NOT NULL,
    opening_hours TEXT
);
CREATE INDEX world_places_job ON world_places(job);
