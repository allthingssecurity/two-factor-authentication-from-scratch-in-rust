//! The second lock: is this code good, now, for the first time?
use crate::code::{STEP, code};

#[derive(Debug, PartialEq)]
pub enum Answer {
    Welcome,
    Wrong,
    /// Wait for this many seconds.
    Wait(u64),
}

/// Counts wrong tries, and makes each one after the fifth cost time.
#[derive(Default)]
pub struct Patience {
    wrong: u32,
    closed_until: u64,
}

impl Patience {
    pub fn wait(&self, now: u64) -> Option<u64> {
        self.closed_until.checked_sub(now).filter(|left| *left > 0)
    }

    pub fn wrong(&mut self, now: u64) {
        self.wrong += 1;
        if self.wrong >= 5 {
            // 30 seconds, then 60, 120, 240 ... up to more than a day.
            let doubled = (self.wrong - 5).min(12);
            self.closed_until = now + (30 << doubled);
        }
    }

    pub fn right(&mut self) {
        *self = Patience::default();
    }
}

pub struct Door {
    secret: Vec<u8>,
    last_used: u64,
    patience: Patience,
}

impl Door {
    pub fn new(secret: &[u8]) -> Door {
        Door {
            secret: secret.to_vec(),
            last_used: 0,
            patience: Patience::default(),
        }
    }

    pub fn knock(&mut self, typed: u32, now: u64) -> Answer {
        if let Some(left) = self.patience.wait(now) {
            return Answer::Wait(left);
        }
        let step = now / STEP;
        for step in [step - 1, step, step + 1] {
            if step > self.last_used && code(&self.secret, step) == typed {
                self.last_used = step;
                self.patience.right();
                return Answer::Welcome;
            }
        }
        self.patience.wrong(now);
        Answer::Wrong
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"12345678901234567890";

    #[test]
    fn a_code_counts_once() {
        let mut door = Door::new(SECRET);
        let now = 1_000_000_000;
        let typed = code(SECRET, now / STEP);
        assert_eq!(door.knock(typed, now), Answer::Welcome);
        assert_eq!(door.knock(typed, now + 1), Answer::Wrong);
    }

    #[test]
    fn a_clock_may_be_one_step_wrong() {
        let now = 1_000_000_000;
        let step = now / STEP;
        let try_at = |s| Door::new(SECRET).knock(code(SECRET, s), now);
        assert_eq!(try_at(step - 2), Answer::Wrong);
        assert_eq!(try_at(step - 1), Answer::Welcome);
        assert_eq!(try_at(step + 1), Answer::Welcome);
        assert_eq!(try_at(step + 2), Answer::Wrong);
    }

    #[test]
    fn guesses_run_out() {
        let mut door = Door::new(SECRET);
        let mut now = 1_000_000_000;
        for _ in 0..5 {
            assert_eq!(door.knock(1_000_001, now), Answer::Wrong);
        }
        assert_eq!(door.knock(1_000_001, now + 10), Answer::Wait(20));
        now += 30;
        assert_eq!(door.knock(1_000_001, now), Answer::Wrong);
        assert_eq!(door.knock(1_000_001, now), Answer::Wait(60));
        for _ in 0..100 {
            now += 200_000;
            assert_eq!(door.knock(1_000_001, now), Answer::Wrong);
        }
    }
}
