use crate::components::Position;

#[derive(Clone, Copy)]
pub enum Tile {
    Floor,
    Wall,
    Empty,
    Grass,
    Water,
    Snow,
}
pub enum DoorDestination {
    Level(usize),
    Room(usize),
}
#[derive(Clone)]
pub struct Room {
    // Unique identifier for the room
    pub id: usize,

    // Top-left corner position of the room in the map
    pub position: Position,

    // Dimensions of the roomw
    pub width: usize,

    // Dimensions of the roomw
    pub height: usize,

    // 2D grid of tiles representing the room layout
    pub tiles: Vec<Vec<Tile>>,
}
impl Room {
    pub fn x_as_usize(&self) -> usize {
        self.position.x as usize
    }
    pub fn y_as_usize(&self) -> usize {
        self.position.y as usize
    }
    pub fn center(&self) -> Position {
        Position {
            x: self.position.x + (self.width as i32) / 2,
            y: self.position.y + (self.height as i32) / 2,
        }
    }
}
pub struct Corridor {
    pub from_room: usize,
    pub to_room: usize,
    pub path: Vec<Position>,
}
pub struct Door {
    pub x: usize,
    pub y: usize,
    pub from_room: usize,
    pub destination: DoorDestination,
}

pub struct Map {
    pub height: usize,
    pub width: usize,
    pub rooms: Vec<Room>,
    pub corridors: Vec<Corridor>,
    pub doors: Vec<Door>,
    pub player_spawn: Position,
    pub enemy_spawns: Vec<Position>,
}

impl Map {
    pub fn make_room(id: usize, x: usize, y: usize, w: usize, h: usize) -> Room {
        let mut tiles = vec![vec![Tile::Floor; w]; h];

        for yy in 0..h {
            for xx in 0..w {
                let is_border = yy == 0 || yy == h - 1 || xx == 0 || xx == w - 1;
                if is_border {
                    tiles[yy][xx] = Tile::Wall;
                }
            }
        }

        Room {
            id,
            position: Position {
                x: x as i32,
                y: y as i32,
            },
            width: w,
            height: h,
            tiles,
        }
    }
    pub fn make_corridor(a: &Room, b: &Room) -> Corridor {
        let ax = (a.position.x as usize) + a.width;
        let ay = (a.position.y as usize) + a.height / 2;
        let bx = b.position.x as usize;
        let by = (b.position.y as usize) + b.height / 2;

        let mut path = Vec::new();

        // Horizontal first
        if ax <= bx {
            for x in ax..=bx {
                path.push(Position {
                    x: x as i32,
                    y: ay as i32,
                });
            }
        } else {
            for x in bx..=ax {
                path.push(Position {
                    x: x as i32,
                    y: ay as i32,
                });
            }
        }

        // Then vertical if needed
        if ay <= by {
            for y in ay..=by {
                path.push(Position {
                    x: bx as i32,
                    y: y as i32,
                });
            }
        } else {
            for y in by..=ay {
                path.push(Position {
                    x: bx as i32,
                    y: y as i32,
                });
            }
        }

        Corridor {
            from_room: a.id,
            to_room: b.id,
            path,
        }
    }
    /// Create Level 1:
    /// - 3 rectangular rooms
    /// - corridors connecting room 1–2 and 2–3
    /// - a door in room 2 leading to level 2
    /// - a door in room 3 leading to level 3
    /// - player + 2 enemy start positions
    pub fn level1() -> Self {
        let width = 60;
        let height = 25;

        // Room 1: left
        let room1 = Map::make_room(1, 5, 5, 10, 8);
        // Room 2: center
        let room2 = Map::make_room(2, 25, 5, 10, 8);
        // Room 3: right
        let room3 = Map::make_room(3, 45, 5, 10, 8);

        // Simple straight-line corridor between centers of room 1 and 2.
        let corridor_1_2 = Map::make_corridor(&room1, &room2);
        let corridor_2_3 = Map::make_corridor(&room2, &room3);
        let corridors = vec![corridor_1_2, corridor_2_3];

        // Doors:
        // Door from room 2 to level 2: put just inside the south wall of room 2.
        let door2_x = (room2.position.x as usize) + room2.width / 2;
        let door2_y = (room2.position.y as usize) + room2.height - 1; // bottom wall

        let door_to_level2 = Door {
            x: door2_x,
            y: door2_y,
            from_room: room2.id,
            destination: DoorDestination::Level(2),
        };

        // Door from room 3 to level 3: put on the east wall of room 3.
        let door3_x = room3.x_as_usize() + room3.width - 1; // right wall
        let door3_y = room3.y_as_usize() + room3.height / 2;

        let door_to_level3 = Door {
            x: door3_x,
            y: door3_y,
            from_room: room3.id,
            destination: DoorDestination::Level(3),
        };

        let doors = vec![door_to_level2, door_to_level3];

        // Starting positions:
        // Player in the center of room 1.
        let player_spawn = room1.center();

        // Two enemies in the center: one in room 2, one in room 3.
        let enemy1_spawn = room2.center();
        let enemy2_spawn = room3.center();

        let enemy_spawns = vec![enemy1_spawn, enemy2_spawn];

        let rooms = vec![room1, room2, room3];

        Map {
            width,
            height,
            rooms,
            corridors,
            doors,
            player_spawn,
            enemy_spawns,
        }
    }
}
