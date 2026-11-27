#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Aabb {
    pub fn intersects(&self, other: &Aabb) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

#[derive(Clone, Debug)]
pub struct PlayerBody {
    pub bounds: Aabb,
    pub vx: f32,
    pub vy: f32,
    pub grounded: bool,
    pub coyote_timer: f32,
}

impl PlayerBody {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            bounds: Aabb { x, y, w: 0.8, h: 1.75 },
            vx: 0.0,
            vy: 0.0,
            grounded: false,
            coyote_timer: 0.0,
        }
    }

    pub fn step(&mut self, dt: f32, move_axis: f32, jump_pressed: bool, platforms: &[Aabb]) {
        const GRAVITY: f32 = -28.0;
        const RUN_SPEED: f32 = 8.5;
        const JUMP_VEL: f32 = 12.2;

        self.vx = move_axis.clamp(-1.0, 1.0) * RUN_SPEED;
        if self.grounded {
            self.coyote_timer = 0.11;
        } else {
            self.coyote_timer = (self.coyote_timer - dt).max(0.0);
        }

        if jump_pressed && self.coyote_timer > 0.0 {
            self.vy = JUMP_VEL;
            self.grounded = false;
            self.coyote_timer = 0.0;
        }

        self.vy += GRAVITY * dt;
        self.bounds.x += self.vx * dt;
        self.bounds.y += self.vy * dt;
        self.grounded = false;

        for plat in platforms {
            if self.bounds.intersects(plat) && self.vy <= 0.0 {
                self.bounds.y = plat.y + plat.h;
                self.vy = 0.0;
                self.grounded = true;
            }
        }
    }
}

fn main() {
    let platforms = [
        Aabb { x: -10.0, y: 0.0, w: 40.0, h: 1.0 },
        Aabb { x: 4.0, y: 2.5, w: 6.0, h: 0.5 },
    ];
    let mut player = PlayerBody::new(0.0, 1.0);
    println!("[ironforge] Running 60Hz deterministic platformer simulation slice...");
    for frame in 0..30 {
        let jump = frame == 2;
        player.step(1.0 / 60.0, 1.0, jump, &platforms);
        if frame % 6 == 0 {
            println!(
                "  frame {:02} | pos=({:.2}, {:.2}) vel=({:.2}, {:.2}) grounded={}",
                frame, player.bounds.x, player.bounds.y, player.vx, player.vy, player.grounded
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_lands_and_jumps_with_coyote_window() {
        let floor = [Aabb { x: -5.0, y: 0.0, w: 20.0, h: 1.0 }];
        let mut p = PlayerBody::new(0.0, 1.0);
        p.step(1.0 / 60.0, 0.0, false, &floor);
        assert!(p.grounded);
        p.step(1.0 / 60.0, 1.0, true, &floor);
        assert!(p.vy > 10.0);
    }
}
