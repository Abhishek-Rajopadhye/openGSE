use opengse::world::{World, WorldError};

struct WorldIds {
    paris: opengse::world::LocationId,
    rouen: opengse::world::LocationId,
    lille: opengse::world::LocationId,
    brussels: opengse::world::LocationId,
    amsterdam: opengse::world::LocationId,
    dover: opengse::world::LocationId,
}

fn build_test_world() -> (World, WorldIds) {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();
    let lille = world.add_location("Lille", earth).unwrap();
    let brussels = world.add_location("Brussels", earth).unwrap();
    let amsterdam = world.add_location("Amsterdam", earth).unwrap();
    let dover = world.add_location("Dover", earth).unwrap();

    world.add_link(paris, rouen, 4).unwrap();
    world.add_link(paris, lille, 7).unwrap();
    world.add_link(rouen, lille, 8).unwrap();
    world.add_link(lille, brussels, 4).unwrap();
    world.add_link(brussels, amsterdam, 7).unwrap();

    let ids = WorldIds {
        paris,
        rouen,
        lille,
        brussels,
        amsterdam,
        dover,
    };

    (world, ids)
}

// ---------------------------------------------------------
// Maps
// ---------------------------------------------------------

#[test]
fn maps_receive_unique_ids() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let mars = world.add_map("Mars").unwrap();

    assert_ne!(earth, mars);
}

#[test]
fn maps_can_be_retrieved_by_id() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    assert_eq!(world.get_map(earth).unwrap().name(), "Earth");
}

#[test]
fn locations_belong_to_their_assigned_map() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let mars = world.add_map("Mars").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let mars_base = world.add_location("Mars Base", mars).unwrap();

    assert_eq!(world.get_location(paris).unwrap().map_id(), earth);
    assert_eq!(world.get_location(mars_base).unwrap().map_id(), mars);
}

#[test]
fn locations_cannot_be_added_to_missing_maps() {
    let mut world = World::new();

    let mut other_world = World::new();
    other_world.add_map("Earth").unwrap();
    let missing_map = other_world.add_map("Mars").unwrap();

    assert_eq!(
        world.add_location("Mars Base", missing_map),
        Err(WorldError::InvalidMap(missing_map))
    );
}

// ---------------------------------------------------------
// Location creation and lookup
// ---------------------------------------------------------

#[test]
fn locations_receive_unique_ids() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();

    assert_ne!(paris, rouen);
}

#[test]
fn locations_can_be_retrieved_by_id() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let paris = world.add_location("Paris", earth).unwrap();

    let location = world.get_location(paris).unwrap();

    assert_eq!(location.name(), "Paris");
}

#[test]
fn invalid_location_id_returns_none() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let _paris = world.add_location("Paris", earth).unwrap();

    // Generate an ID that is outside this world's location range.
    let mut other_world = World::new();
    let other_earth = other_world.add_map("Earth").unwrap();

    other_world.add_location("London", other_earth).unwrap();
    let foreign_id = other_world.add_location("Rouen", other_earth).unwrap();

    assert!(world.get_location(foreign_id).is_none());
}

#[test]
fn locations_are_never_removed_when_deactivated() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();

    world.deactivate_location(paris).unwrap();

    assert_eq!(world.location_count(), 2);
    assert!(!world.get_location(paris).unwrap().is_active());
    assert_eq!(world.get_location(rouen).unwrap().name(), "Rouen");
}

// ---------------------------------------------------------
// Connections
// ---------------------------------------------------------

#[test]
fn self_connections_are_rejected() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let paris = world.add_location("Paris", earth).unwrap();

    assert_eq!(
        world.add_link(paris, paris, 4),
        Err(WorldError::SelfConnection(paris))
    );
}

#[test]
fn links_to_inactive_locations_are_rejected() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();

    world.deactivate_location(rouen).unwrap();

    assert_eq!(
        world.add_link(paris, rouen, 4),
        Err(WorldError::LocationInactive(rouen))
    );
}

#[test]
fn reverse_direction_duplicate_connections_are_rejected() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();

    world.add_link(paris, rouen, 4).unwrap();

    assert_eq!(
        world.add_link(rouen, paris, 4),
        Err(WorldError::DuplicateConnection(rouen, paris))
    );
}

#[test]
fn links_are_bidirectional() {
    let (world, ids) = build_test_world();

    let paris_neighbors = world.neighbors(ids.paris).unwrap();
    let rouen_neighbors = world.neighbors(ids.rouen).unwrap();

    assert!(
        paris_neighbors
            .iter()
            .any(|c| { c.destination() == ids.rouen && c.travel_days() == 4 })
    );

    assert!(
        rouen_neighbors
            .iter()
            .any(|c| { c.destination() == ids.paris && c.travel_days() == 4 })
    );
}

#[test]
fn neighbors_are_sorted_by_location_id() {
    let (world, ids) = build_test_world();

    let neighbors = world.neighbors(ids.paris).unwrap();

    let neighbor_ids: Vec<_> = neighbors
        .iter()
        .map(|connection| connection.destination())
        .collect();

    assert_eq!(neighbor_ids, vec![ids.rouen, ids.lille]);
}

#[test]
fn missing_location_returns_error_when_adding_link() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let paris = world.add_location("Paris", earth).unwrap();

    // Create an ID higher than any ID in the receiving world.
    let mut other_world = World::new();
    let other_earth = other_world.add_map("Earth").unwrap();

    other_world.add_location("London", other_earth).unwrap();

    let foreign_id = other_world.add_location("Rouen", other_earth).unwrap();

    let result = world.add_link(paris, foreign_id, 4);

    assert_eq!(result, Err(WorldError::InvalidLocation(foreign_id)));
}

#[test]
fn zero_travel_time_returns_error() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();

    let result = world.add_link(paris, rouen, 0);

    assert_eq!(result, Err(WorldError::ZeroTravelTime));
}

#[test]
fn duplicate_connections_are_rejected() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let rouen = world.add_location("Rouen", earth).unwrap();

    world.add_link(paris, rouen, 4).unwrap();

    assert_eq!(
        world.add_link(paris, rouen, 5),
        Err(WorldError::DuplicateConnection(paris, rouen))
    );
}

#[test]
fn closed_links_are_not_returned_as_neighbors() {
    let (mut world, ids) = build_test_world();

    world.set_link_open(ids.paris, ids.lille, false).unwrap();

    let neighbors = world.neighbors(ids.paris).unwrap();

    assert!(neighbors.iter().all(|c| { c.destination() != ids.lille }));

    let neighbors = world.neighbors(ids.lille).unwrap();

    assert!(neighbors.iter().all(|c| { c.destination() != ids.paris }));
}

#[test]
fn missing_connection_returns_correct_error() {
    let (mut world, ids) = build_test_world();

    assert_eq!(
        world.set_link_open(ids.paris, ids.dover, false),
        Err(WorldError::MissingConnection(ids.paris, ids.dover))
    );
}

// ---------------------------------------------------------
// Cross-map connections
// ---------------------------------------------------------

#[test]
fn locations_on_different_maps_can_be_connected() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let mars = world.add_map("Mars").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let mars_base = world.add_location("Mars Base", mars).unwrap();

    world.add_link(paris, mars_base, 12).unwrap();

    let route = world.find_route(paris, mars_base).unwrap();

    assert_eq!(route.total_days(), 12);
    assert_eq!(route.locations(), &[paris, mars_base]);
}

#[test]
fn routes_can_cross_multiple_maps() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();
    let underground = world.add_map("Underground").unwrap();
    let mars = world.add_map("Mars").unwrap();

    let paris = world.add_location("Paris", earth).unwrap();
    let deep_gate = world.add_location("Deep Gate", underground).unwrap();
    let mars_base = world.add_location("Mars Base", mars).unwrap();

    world.add_link(paris, deep_gate, 3).unwrap();
    world.add_link(deep_gate, mars_base, 5).unwrap();

    let route = world.find_route(paris, mars_base).unwrap();

    assert_eq!(route.total_days(), 8);

    assert_eq!(route.locations(), &[paris, deep_gate, mars_base]);
}

// ---------------------------------------------------------
// Route finding
// ---------------------------------------------------------

#[test]
fn paris_to_amsterdam_takes_18_days() {
    let (world, ids) = build_test_world();

    let route = world.find_route(ids.paris, ids.amsterdam).unwrap();

    assert_eq!(route.total_days(), 18);

    assert_eq!(
        route.locations(),
        &[ids.paris, ids.lille, ids.brussels, ids.amsterdam]
    );
}

#[test]
fn closing_paris_lille_route_takes_23_days() {
    let (mut world, ids) = build_test_world();

    world.set_link_open(ids.paris, ids.lille, false).unwrap();

    let route = world.find_route(ids.paris, ids.amsterdam).unwrap();

    assert_eq!(route.total_days(), 23);

    assert_eq!(
        route.locations(),
        &[ids.paris, ids.rouen, ids.lille, ids.brussels, ids.amsterdam]
    );
}

#[test]
fn route_to_same_location_takes_zero_days() {
    let (world, ids) = build_test_world();

    let route = world.find_route(ids.paris, ids.paris).unwrap();

    assert_eq!(route.total_days(), 0);
    assert_eq!(route.locations(), &[ids.paris]);
}

#[test]
fn disconnected_locations_have_no_route() {
    let (world, ids) = build_test_world();

    assert!(world.find_route(ids.paris, ids.dover).is_none());
}

#[test]
fn inactive_locations_cannot_be_used_in_routes() {
    let (mut world, ids) = build_test_world();

    world.deactivate_location(ids.lille).unwrap();

    assert!(world.find_route(ids.paris, ids.amsterdam).is_none());
}

#[test]
fn equal_routes_choose_the_lower_location_id() {
    let mut world = World::new();

    let earth = world.add_map("Earth").unwrap();

    let start = world.add_location("Start", earth).unwrap();
    let lower = world.add_location("Lower", earth).unwrap();
    let higher = world.add_location("Higher", earth).unwrap();
    let destination = world.add_location("Destination", earth).unwrap();

    // Lower-ID route: 5 + 5 = 10.
    world.add_link(start, lower, 5).unwrap();
    world.add_link(lower, destination, 5).unwrap();

    // Higher-ID route: 2 + 8 = 10.
    world.add_link(start, higher, 2).unwrap();
    world.add_link(higher, destination, 8).unwrap();

    let route = world.find_route(start, destination).unwrap();

    assert_eq!(route.total_days(), 10);

    assert_eq!(route.locations(), &[start, lower, destination]);
}

// ---------------------------------------------------------
// World cloning
// ---------------------------------------------------------

#[test]
fn cloned_world_preserves_location_ids() {
    let (world, ids) = build_test_world();

    let mut cloned_world = world.clone();

    assert_eq!(
        cloned_world.get_location(ids.paris).unwrap().name(),
        "Paris"
    );

    cloned_world.deactivate_location(ids.paris).unwrap();

    assert!(world.get_location(ids.paris).unwrap().is_active());
    assert!(!cloned_world.get_location(ids.paris).unwrap().is_active());
}
