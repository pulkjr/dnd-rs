use std::collections::HashMap;

use crate::components::{Position, Sight};
use crate::resources::Map;

/// The World struct encapsulates the entire game world state.
/// Holds all entities and their components, and provides methods for creating, deleting, and
/// querying entities.
type EntityId = u32;

pub struct Movement {
    pub velocity_x: i32,
    pub velocity_y: i32,
}
pub struct Renderable {
    pub glyph: char,
}
pub struct Health {
    pub current: i32,
    pub max: i32,
}

/// The `World` struct is the central data container for the ECS architecture.
///
/// Responsibilities:
/// - **Stores** all entities and their associated components (e.g., positions, movements, health).
/// - **Manages** the lifecycle of entities (creation, deletion, component assignment/removal).
/// - **Provides** query access to components for systems to operate on.
///
/// The `World` does **not** contain any game logic or perform updates itself.
/// Game logic and updates are handled by systems, which operate on the data managed by the `World`.
pub struct World {
    pub player: EntityId,
    pub map: Map,
    next_entity_id: EntityId,
    pub positions: HashMap<EntityId, Position>,
    pub movements: HashMap<EntityId, Movement>,
    pub renderables: HashMap<EntityId, Renderable>,
    pub sight: HashMap<EntityId, Sight>,
    pub healths: HashMap<EntityId, Health>,
}
impl World {
    pub fn new() -> Self {
        let map = Map::level1();

        let mut world = World {
            player: 0,
            map,
            next_entity_id: 0,
            positions: HashMap::new(),
            movements: HashMap::new(),
            renderables: HashMap::new(),
            sight: HashMap::new(),
            healths: HashMap::new(),
        };
        let player_entity = world.create_entity();
        world.player = player_entity;
        world.add_position(player_entity, world.map.player_spawn);

        world
    }

    pub fn create_entity(&mut self) -> EntityId {
        let entity_id = self.next_entity_id;
        self.next_entity_id += 1;
        entity_id
    }

    pub fn delete_entity(&mut self, entity_id: EntityId) {
        self.positions.remove(&entity_id);
        self.movements.remove(&entity_id);
    }

    pub fn add_position(&mut self, entity_id: EntityId, position: Position) {
        self.positions.insert(entity_id, position);
    }

    pub fn add_movement(&mut self, entity_id: EntityId, movement: Movement) {
        self.movements.insert(entity_id, movement);
    }

    pub fn add_sight(&mut self, entity: EntityId, range: usize) {
        self.sight.insert(entity, Sight { range });
    }

    pub fn add_health(&mut self, entity: EntityId, health: Health) {
        self.healths.insert(entity, health);
    }

    pub fn get_position(&self, entity_id: EntityId) -> Option<&Position> {
        self.positions.get(&entity_id)
    }

    pub fn get_movement(&self, entity_id: EntityId) -> Option<&Movement> {
        self.movements.get(&entity_id)
    }
    pub fn add_renderable(&mut self, entity_id: EntityId, renderable: Renderable) {
        self.renderables.insert(entity_id, renderable);
    }
}
