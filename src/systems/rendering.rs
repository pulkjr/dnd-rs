use crate::resources::Tile;
use crate::world::World;
use crossterm::{
    cursor::MoveTo,
    execute,
    terminal::{Clear, ClearType},
};
use std::io::{Write, stdout};

pub fn render_world(world: &World) {
    // clear the terminal and move cursor to (0,0)
    let mut out = stdout();
    execute!(out, Clear(ClearType::All), MoveTo(0, 0)).unwrap();

    // Terminal size (columns, rows)
    let (term_w, term_h) = crossterm::terminal::size().unwrap();

    let term_w = term_w as usize;
    let term_h = term_h as usize;

    let w = world.map.width.min(term_w);
    let h = world.map.height.min(term_h);

    let mut grid = vec![vec![' '; w]; h];

    // Draw rooms
    for room in &world.map.rooms {
        for (ly, row) in room.tiles.iter().enumerate() {
            for (lx, tile) in row.iter().enumerate() {
                let gx = room.x_as_usize() + lx;
                let gy = room.y_as_usize() + ly;
                let ch = match tile {
                    Tile::Floor => '.',
                    Tile::Wall => '#',
                    Tile::Empty | Tile::Grass | Tile::Water | Tile::Snow => ' ',
                };
                grid[gy][gx] = ch;
            }
        }
    }

    // Draw corridors as floor
    for corridor in &world.map.corridors {
        for pos in &corridor.path {
            let x = pos.x as usize;
            let y = pos.y as usize;
            grid[y][x] = '.';
        }
    }

    // Draw doors
    for door in &world.map.doors {
        grid[door.y][door.x] = '+';
    }

    // Draw entities
    for (id, pos) in &world.positions {
        if let Some(r) = world.renderables.get(id) {
            let x = pos.x as usize;
            let y = pos.y as usize;
            grid[y][x] = r.glyph;
        }
    }

    // TODO: add the players field of view rendering

    for row in grid {
        let line: String = row.into_iter().collect();
        write!(out, "{line}\r\n").unwrap();
    }
    out.flush().unwrap();
}
