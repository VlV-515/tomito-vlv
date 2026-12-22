//! Writes random sequences and the state that Rust reaches after each step, for `scripts/parity.sh`.
//!
//! The Swift code of version 1 replays them. The known bugs of version 1 are left out of the
//! sequences: skipping when the completed sessions are a multiple of the interval, zero included,
//! and changing a duration in a phase that is paused halfway.

use tomito_core::*;

/// SplitMix64.
struct Rng(u64);

impl Rng {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % limit
    }
}

fn main() {
    let seeds: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(200);
    for seed in 0..seeds {
        sequence(seed);
    }
}

fn sequence(seed: u64) {
    let mut rng = Rng(seed);
    let mut s = Settings::default();
    println!("new");
    for q in Quantity::ALL {
        let high = if q == Quantity::LongBreakEvery { 5 } else { 4 };
        change(&mut s, q, 1 + rng.below(high) as i64);
    }
    for t in [Toggle::AutoStartSession, Toggle::AutoStartBreak, Toggle::BreaksEnabled] {
        let on = rng.below(4) != 0;
        s.set_toggle(t, on);
        println!("toggle {} {on}", t.key());
    }
    let (mut timer, mut now) = (Timer::new(&s), 0);
    println!("apply");
    report(&timer, now);
    for _ in 0..400 {
        let every = s.quantity(Quantity::LongBreakEvery);
        match rng.below(20) {
            0 => {
                timer.toggle(now);
                println!("run");
            }
            1 if rng.below(4) == 0 => {
                timer.stop(&s);
                println!("stop");
            }
            2 if rng.below(4) == 0 => {
                timer.restart(now, &s);
                println!("restart");
            }
            3 if timer.phase() != Phase::Session || !timer.completed().is_multiple_of(every) => {
                timer.skip(now, &s);
                println!("skip");
            }
            4 if timer.is_running() || !timer.snapshot(now).started => {
                change(&mut s, Quantity::ALL[rng.below(3) as usize], 1 + rng.below(6) as i64);
                timer.settings_changed(&s);
                println!("apply");
            }
            _ => {
                if !timer.is_running() {
                    timer.start(now);
                    println!("start");
                }
                let seconds = 1 + rng.below(40);
                for _ in 0..seconds {
                    if timer.is_running() {
                        now += 1000;
                        timer.tick(now, &s);
                    }
                }
                println!("tick {seconds}");
            }
        }
        report(&timer, now);
    }
}

fn change(s: &mut Settings, quantity: Quantity, value: i64) {
    s.set_quantity(quantity, value);
    println!("quantity {} {}", quantity.key(), s.quantity(quantity));
}

fn report(timer: &Timer, now: u64) {
    let phase = match timer.phase() {
        Phase::Session => "session",
        Phase::ShortBreak => "shortBreak",
        Phase::LongBreak => "longBreak",
    };
    let clock = clock(timer.seconds_left(now));
    println!("= {phase} {clock} {} {}", timer.is_running(), timer.completed());
}
