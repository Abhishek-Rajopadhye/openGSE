//! The game world: maps, locations, links and routes.
//!
//! One [`World`] holds every location. Each location belongs to a named map,
//! and links can join locations on different maps.

use std::fmt;

/// Identifies a location within one [`World`].
///
/// Only a world can create these. An ID stays valid because locations are never
/// removed. Copies of a world share IDs, but using an ID with an unrelated world
/// may find the wrong location.
///
/// IDs depend on loading order, so do not use them as permanent keys in files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocationId(u32);

impl LocationId {
    /// Returns the ID's number.
    pub fn value(self) -> u32 {
        self.0
    }
}

/// Identifies a map within one [`World`].
///
/// The same rules apply as for [`LocationId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MapId(u32);

impl MapId {
    /// Returns the ID's number.
    pub fn value(self) -> u32 {
        self.0
    }
}

/// A named part of the world, such as Earth or an underground realm.
#[derive(Debug, Clone)]
pub struct Map {
    name: String,
}

impl Map {
    /// Returns the map's name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// One direction of a link, as seen from the location that stores it.
///
/// Every link is stored as two matching connections, one at each end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    destination: LocationId,
    travel_days: u32,
    open: bool,
}

impl Connection {
    /// Returns the location this connection leads to.
    pub fn destination(&self) -> LocationId {
        self.destination
    }
    /// Returns the travel time in whole days, always at least 1.
    pub fn travel_days(&self) -> u32 {
        self.travel_days
    }
    /// Returns whether this connection can currently be used.
    pub fn is_open(&self) -> bool {
        self.open
    }
}

/// A place in the world, with links to other places.
#[derive(Debug, Clone)]
pub struct Location {
    name: String,
    map_id: MapId,
    connections: Vec<Connection>,
    active: bool,
}

impl Location {
    /// Returns the location's name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Returns the map this location belongs to.
    pub fn map_id(&self) -> MapId {
        self.map_id
    }
    /// Returns every connection, ordered by destination ID.
    ///
    /// This includes closed connections and those leading to inactive locations.
    /// For usable connections only, see [`World::neighbors`].
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }
    /// Returns whether this location can currently be used.
    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// Reasons a change to the world, or a question about it, can fail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    /// No location has this ID.
    InvalidLocation(LocationId),
    /// No map has this ID.
    InvalidMap(MapId),
    /// The location exists but is inactive.
    LocationInactive(LocationId),
    /// Travel time must be at least one day.
    ZeroTravelTime,
    /// These locations are already linked, in either direction.
    DuplicateConnection(LocationId, LocationId),
    /// Both locations exist, but no link joins them.
    MissingConnection(LocationId, LocationId),
    /// A location cannot be linked to itself.
    SelfConnection(LocationId),
    /// The world has run out of map IDs.
    TooManyMaps,
    /// The world has run out of location IDs.
    TooManyLocations,
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLocation(id) => {
                write!(f, "Invalid location ID: {}", id.value())
            }

            Self::InvalidMap(id) => {
                write!(f, "Invalid map ID: {}", id.value())
            }

            Self::LocationInactive(id) => {
                write!(f, "Location {} is inactive", id.value())
            }

            Self::ZeroTravelTime => {
                write!(f, "Travel time must be at least one day")
            }

            Self::DuplicateConnection(a, b) => {
                write!(
                    f,
                    "Connection between {} and {} already exists",
                    a.value(),
                    b.value()
                )
            }

            Self::MissingConnection(a, b) => {
                write!(
                    f,
                    "No connection exists between {} and {}",
                    a.value(),
                    b.value()
                )
            }

            Self::SelfConnection(id) => {
                write!(f, "Location {} cannot connect to itself", id.value())
            }

            Self::TooManyMaps => {
                write!(f, "World cannot contain more than u32::MAX maps")
            }

            Self::TooManyLocations => {
                write!(f, "World cannot contain more than u32::MAX locations")
            }
        }
    }
}

impl std::error::Error for WorldError {}

/// A path between two locations and the time it takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    locations: Vec<LocationId>,
    total_days: u64,
}

impl Route {
    /// Returns the locations in travel order, including the start and destination.
    pub fn locations(&self) -> &[LocationId] {
        &self.locations
    }
    /// Returns the total travel time in days.
    pub fn total_days(&self) -> u64 {
        self.total_days
    }
}

/// Holds every map, location and link.
///
/// Cloning a world keeps all its IDs, so a copy can be used to test "what if?"
/// changes without affecting the original.
#[derive(Debug, Clone, Default)]
pub struct World {
    maps: Vec<Map>,
    locations: Vec<Location>,
}

impl World {
    /// Creates a world with no maps or locations.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a map and returns its ID.
    ///
    /// Names do not need to be unique.
    ///
    /// # Errors
    ///
    /// Returns [`WorldError::TooManyMaps`] if no map IDs are left.
    pub fn add_map(&mut self, name: impl Into<String>) -> Result<MapId, WorldError> {
        let index = u32::try_from(self.maps.len()).map_err(|_| WorldError::TooManyMaps)?;

        let id = MapId(index);

        self.maps.push(Map { name: name.into() });

        Ok(id)
    }
    /// Returns a map, or None if the ID does not exist.
    pub fn get_map(&self, id: MapId) -> Option<&Map> {
        self.maps.get(id.0 as usize)
    }
    /// Returns the number of maps.
    pub fn map_count(&self) -> usize {
        self.maps.len()
    }

    /// Adds an active location with no links and returns its ID.
    ///
    /// Names do not need to be unique.
    ///
    /// # Errors
    ///
    /// - [`WorldError::InvalidMap`] if the map does not exist.
    /// - [`WorldError::TooManyLocations`] if no location IDs are left.
    pub fn add_location(
        &mut self,
        name: impl Into<String>,
        map_id: MapId,
    ) -> Result<LocationId, WorldError> {
        if self.get_map(map_id).is_none() {
            return Err(WorldError::InvalidMap(map_id));
        }

        let index =
            u32::try_from(self.locations.len()).map_err(|_| WorldError::TooManyLocations)?;

        let id = LocationId(index);

        self.locations.push(Location {
            name: name.into(),
            map_id,
            connections: Vec::new(),
            active: true,
        });

        Ok(id)
    }
    /// Returns a location, active or not, or None if the ID does not exist.
    pub fn get_location(&self, id: LocationId) -> Option<&Location> {
        self.locations.get(id.0 as usize)
    }
    /// Returns the number of locations, including inactive ones.
    pub fn location_count(&self) -> usize {
        self.locations.len()
    }
    /// Makes a location unusable without removing it.
    ///
    /// Its links are kept, but it no longer appears in routes or as a neighbor.
    /// Keeping it means every other ID stays correct. Deactivating a location twice
    /// has no further effect.
    ///
    /// # Errors
    ///
    /// Returns [`WorldError::InvalidLocation`] if the location does not exist.
    pub fn deactivate_location(&mut self, id: LocationId) -> Result<(), WorldError> {
        let location = self
            .locations
            .get_mut(id.0 as usize)
            .ok_or(WorldError::InvalidLocation(id))?;

        location.active = false;

        Ok(())
    }
    /// Adds an open, two-way link between two active locations.
    ///
    /// The locations may be on different maps.
    ///
    /// # Errors
    ///
    /// - [`WorldError::ZeroTravelTime`] if `travel_days` is zero.
    /// - [`WorldError::InvalidLocation`] if either location does not exist.
    /// - [`WorldError::LocationInactive`] if either location is inactive.
    /// - [`WorldError::SelfConnection`] if both IDs are the same.
    /// - [`WorldError::DuplicateConnection`] if the locations are already linked.
    ///
    /// The world is unchanged after an error.
    pub fn add_link(
        &mut self,
        a: LocationId,
        b: LocationId,
        travel_days: u32,
    ) -> Result<(), WorldError> {
        if travel_days == 0 {
            return Err(WorldError::ZeroTravelTime);
        }

        self.validate_active_location(a)?;
        self.validate_active_location(b)?;

        if a == b {
            return Err(WorldError::SelfConnection(a));
        }

        if self.has_connection(a, b) {
            return Err(WorldError::DuplicateConnection(a, b));
        }

        self.locations[a.0 as usize].connections.push(Connection {
            destination: b,
            travel_days,
            open: true,
        });

        self.locations[b.0 as usize].connections.push(Connection {
            destination: a,
            travel_days,
            open: true,
        });

        self.sort_connections(a);
        self.sort_connections(b);

        Ok(())
    }

    /// Opens or closes a link in both directions.
    ///
    /// # Errors
    ///
    /// - [`WorldError::InvalidLocation`] if either location does not exist.
    /// - [`WorldError::LocationInactive`] if either location is inactive.
    /// - [`WorldError::MissingConnection`] if the locations are not linked.
    ///
    /// The world is unchanged after an error.
    pub fn set_link_open(
        &mut self,
        a: LocationId,
        b: LocationId,
        open: bool,
    ) -> Result<(), WorldError> {
        self.validate_active_location(a)?;
        self.validate_active_location(b)?;

        let a_index = self
            .find_connection_index(a, b)
            .ok_or(WorldError::MissingConnection(a, b))?;

        let b_index = self
            .find_connection_index(b, a)
            .ok_or(WorldError::MissingConnection(b, a))?;

        self.locations[a.0 as usize].connections[a_index].open = open;
        self.locations[b.0 as usize].connections[b_index].open = open;

        Ok(())
    }

    /// Returns the usable connections from a location, ordered by destination ID.
    ///
    /// Closed connections and inactive destinations are left out.
    ///
    /// # Errors
    ///
    /// - [`WorldError::InvalidLocation`] if the location does not exist.
    /// - [`WorldError::LocationInactive`] if the location is inactive.
    pub fn neighbors(&self, id: LocationId) -> Result<Vec<&Connection>, WorldError> {
        self.validate_active_location(id)?;

        Ok(self.locations[id.0 as usize]
            .connections
            .iter()
            .filter(|connection| {
                connection.open
                    && self
                        .get_location(connection.destination)
                        .is_some_and(|location| location.active)
            })
            .collect())
    }

    /// Finds the quickest usable route between two locations.
    ///
    /// Routes can cross maps. A route from a location to itself takes zero days.
    ///
    /// Returns `None` if no route exists, or if either location is missing or
    /// inactive.
    ///
    /// The same world always gives the same route. Ties are settled by working
    /// backward from the destination and choosing the lower location ID at each
    /// step. The return journey may therefore use different links.
    pub fn find_route(&self, start: LocationId, destination: LocationId) -> Option<Route> {
        let count = self.locations.len();

        let start_index = start.0 as usize;
        let destination_index = destination.0 as usize;

        let start_location = self.locations.get(start_index)?;
        let destination_location = self.locations.get(destination_index)?;

        if !start_location.active || !destination_location.active {
            return None;
        }

        if start == destination {
            return Some(Route {
                locations: vec![start],
                total_days: 0,
            });
        }

        let mut distances: Vec<Option<u64>> = vec![None; count];
        let mut previous: Vec<Option<LocationId>> = vec![None; count];
        let mut visited = vec![false; count];

        distances[start_index] = Some(0);

        loop {
            let current = (0..count)
                .filter_map(|index| {
                    if visited[index] {
                        return None;
                    }

                    distances[index].map(|distance| (index, distance))
                })
                .min_by_key(|&(index, distance)| (distance, index))
                .map(|(index, _)| index);

            let Some(current_index) = current else {
                break;
            };

            let current_id = LocationId(current_index as u32);

            if current_id == destination {
                break;
            }

            visited[current_index] = true;

            let Some(current_distance) = distances[current_index] else {
                continue;
            };

            for connection in &self.locations[current_index].connections {
                if !connection.open {
                    continue;
                }

                let neighbor_index = connection.destination.0 as usize;

                let Some(neighbor) = self.locations.get(neighbor_index) else {
                    continue;
                };

                if !neighbor.active || visited[neighbor_index] {
                    continue;
                }

                let new_distance = current_distance + u64::from(connection.travel_days);

                let should_update = match distances[neighbor_index] {
                    None => true,

                    Some(existing) if new_distance < existing => true,

                    Some(existing) if new_distance == existing => {
                        previous[neighbor_index].is_none_or(|previous_id| current_id < previous_id)
                    }

                    _ => false,
                };

                if should_update {
                    distances[neighbor_index] = Some(new_distance);
                    previous[neighbor_index] = Some(current_id);
                }
            }
        }

        let total_days = distances[destination_index]?;

        let mut path = Vec::new();
        let mut current = destination;

        path.push(current);

        while current != start {
            current = previous[current.0 as usize]?;
            path.push(current);
        }

        path.reverse();

        Some(Route {
            locations: path,
            total_days,
        })
    }

    fn validate_active_location(&self, id: LocationId) -> Result<(), WorldError> {
        let location = self
            .locations
            .get(id.0 as usize)
            .ok_or(WorldError::InvalidLocation(id))?;

        if !location.active {
            return Err(WorldError::LocationInactive(id));
        }

        Ok(())
    }

    fn has_connection(&self, a: LocationId, b: LocationId) -> bool {
        self.locations[a.0 as usize]
            .connections
            .iter()
            .any(|connection| connection.destination == b)
    }

    fn find_connection_index(&self, a: LocationId, b: LocationId) -> Option<usize> {
        self.locations[a.0 as usize]
            .connections
            .iter()
            .position(|connection| connection.destination == b)
    }

    fn sort_connections(&mut self, id: LocationId) {
        self.locations[id.0 as usize]
            .connections
            .sort_by_key(|connection| connection.destination);
    }
}
