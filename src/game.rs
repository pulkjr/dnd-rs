use crate::{
    systems::render_world,
    world::{Health, Movement, Renderable, World},
};
use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use std::time::{Duration, Instant};

pub struct Game;

impl Game {
    pub fn run(&mut self) {
        enable_raw_mode().expect("Failed to enable raw mode");

        let mut world = self.initialize();
        let mut last_update = Instant::now();
        let tick = Duration::from_millis(100); // 10 ticks per second

        render_world(&world);
        while let Ok(input) = read_key_blocking() {
            if input == 'q' {
                break;
            }

            handle_player_input(&mut world, &input);

            let now = Instant::now();

            while now.duration_since(last_update) >= tick {
                enemy_ai_tick(&mut world);
                last_update += tick;
            }
            render_world(&world);
        }
        disable_raw_mode().expect("Failed to disable raw mode");
    }
    pub fn initialize(&mut self) -> World {
        let mut world = World::new();

        // Create the player entity
        let player = world.create_entity();

        world.player = player;

        world.add_position(player, world.map.player_spawn);

        world.add_movement(
            player,
            Movement {
                velocity_x: 0,
                velocity_y: 0,
            },
        );
        world.add_renderable(
            player,
            Renderable {
                glyph: '@', // player glyph
            },
        );
        world.add_sight(player, 8); // sight radius
        world.add_health(
            player,
            Health {
                current: 10,
                max: 10,
            },
        );

        // later: create enemies, doors-as-entities if needed, etc.

        world
    }
}
fn read_key_blocking() -> Result<char, std::io::Error> {
    loop {
        if let Event::Key(ev) = event::read()? {
            match ev.code {
                KeyCode::Char(c) => return Ok(c),
                KeyCode::Esc => return Ok('q'), // treat Esc as quit, optional
                _ => {}
            }
        }
    }
}
fn handle_player_input(world: &mut World, input: &char) {
    let (dx, dy) = match input {
        'h' => (-1, 0),
        'j' => (0, 1),
        'k' => (0, -1),
        'l' => (1, 0),
        _ => (0, 0),
    };

    if (dx != 0 || dy != 0)
        && let Some(pos) = world.positions.get_mut(&world.player)
    {
        pos.x += dx;
        pos.y += dy;
    }
}
fn enemy_ai_tick(world: &mut World) {
    // Example: move all enemies in a small circle or left/right
    for (entity, pos) in world.positions.iter_mut() {
        if *entity == world.player {
            continue;
        }
        // very dumb AI example: oscillate horizontally
        pos.x += 1;
    }
}
