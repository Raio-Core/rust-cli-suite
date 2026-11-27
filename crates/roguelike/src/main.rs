#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Wall,
    Floor,
    Relic,
    Exit,
}

pub trait Combatant {
    fn name(&self) -> &str;
    fn hp(&self) -> i32;
    fn attack_power(&self) -> i32;
}

#[derive(Debug)]
pub struct Hero {
    pub x: usize,
    pub y: usize,
    pub health: i32,
    pub relics: u32,
}

impl Combatant for Hero {
    fn name(&self) -> &str { "Warden" }
    fn hp(&self) -> i32 { self.health }
    fn attack_power(&self) -> i32 { 7 + (self.relics as i32 * 2) }
}

pub struct Dungeon {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
}

impl Dungeon {
    pub fn sample() -> Self {
        let raw = [
            "##########",
            "#@..*...>#",
            "#.##.##..#",
            "#....*...#",
            "##########",
        ];
        let mut tiles = Vec::new();
        for row in raw {
            for ch in row.chars() {
                tiles.push(match ch {
                    '#' => Tile::Wall,
                    '*' => Tile::Relic,
                    '>' => Tile::Exit,
                    _ => Tile::Floor,
                });
            }
        }
        Self { width: 10, height: 5, tiles }
    }

    pub fn try_move(&mut self, hero: &mut Hero, dx: isize, dy: isize) -> &'static str {
        let nx = (hero.x as isize + dx).max(0) as usize;
        let ny = (hero.y as isize + dy).max(0) as usize;
        let idx = ny * self.width + nx;
        match self.tiles.get(idx).copied().unwrap_or(Tile::Wall) {
            Tile::Wall => "Blocked by ancient masonry.",
            Tile::Floor => {
                hero.x = nx;
                hero.y = ny;
                "Stepped silently across flagstones."
            }
            Tile::Relic => {
                hero.x = nx;
                hero.y = ny;
                hero.relics += 1;
                self.tiles[idx] = Tile::Floor;
                "Recovered an Iron Relic (+2 ATK)!"
            }
            Tile::Exit => {
                hero.x = nx;
                hero.y = ny;
                "Reached descend stairwell."
            }
        }
    }
}

fn main() {
    let mut map = Dungeon::sample();
    let mut hero = Hero { x: 1, y: 1, health: 24, relics: 0 };
    for (dx, dy) in [(1, 0), (1, 0), (1, 0)] {
        let event = map.try_move(&mut hero, dx, dy);
        println!("[RogueLike] {} @ ({},{}) ATK={} -> {}", hero.name(), hero.x, hero.y, hero.attack_power(), event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collecting_relic_boosts_attack() {
        let mut d = Dungeon::sample();
        let mut h = Hero { x: 3, y: 1, health: 20, relics: 0 };
        let msg = d.try_move(&mut h, 1, 0);
        assert!(msg.contains("Relic"));
        assert_eq!(h.relics, 1);
        assert_eq!(h.attack_power(), 9);
    }
}
