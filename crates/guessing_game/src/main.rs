use std::cmp::Ordering;

pub fn evaluate_guess(secret: u32, guess: u32) -> Ordering {
    guess.cmp(&secret)
}

fn main() {
    let secret = 42u32;
    for candidate in [25u32, 50, 42] {
        let verdict = match evaluate_guess(secret, candidate) {
            Ordering::Less => "Too low",
            Ordering::Greater => "Too high",
            Ordering::Equal => "Locked on target!",
        };
        println!("[guessing_game] probe={candidate} -> {verdict}");
    }
}
