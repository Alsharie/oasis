//! Eye-training catalog, routines and progression. Pure: no clock, no OS.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Exercise {
    FollowDot,
    JumpDot,
    NearFar,
    FingerToNose,
    SlowBlinks,
    Palming,
}

impl Exercise {
    pub const ALL: [Exercise; 6] = [
        Exercise::FollowDot,
        Exercise::JumpDot,
        Exercise::NearFar,
        Exercise::FingerToNose,
        Exercise::SlowBlinks,
        Exercise::Palming,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    #[default]
    Auto,
    Hard,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub exercise: Exercise,
    pub secs: u64,
    /// Animation speed multiplier (= level).
    pub speed: f32,
}

/// How hard to go: Easy 0.8, Hard 1.3, Auto grows 5 % per streak day up to 1.3.
pub fn level(difficulty: Difficulty, streak_days: u32) -> f32 {
    match difficulty {
        Difficulty::Easy => 0.8,
        Difficulty::Hard => 1.3,
        Difficulty::Auto => 1.0 + 0.05 * streak_days.min(6) as f32,
    }
}

/// Three different exercises for a long break, rotating by day; fits inside the break
/// with at least 30 s of rest left, never more than 2 minutes.
pub fn mini_routine(day_seed: u64, break_secs: u64, level: f32) -> Vec<Step> {
    if break_secs < 60 {
        return Vec::new();
    }
    let cap = 120.min(break_secs - 30);
    let each = ((30.0 * level).round() as u64).min(cap / 3);
    let start = (day_seed % 6) as usize;
    [0, 2, 4]
        .iter()
        .map(|o| Step { exercise: Exercise::ALL[(start + o) % 6], secs: each, speed: level })
        .collect()
}

/// All six exercises in order. Five minutes at the base level.
pub fn full_session(level: f32) -> Vec<Step> {
    let each = (50.0 * level).round() as u64;
    Exercise::ALL.iter().map(|&exercise| Step { exercise, secs: each, speed: level }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(v: &[Step]) -> u64 {
        v.iter().map(|s| s.secs).sum()
    }

    #[test]
    fn level_by_difficulty_and_streak() {
        assert_eq!(level(Difficulty::Easy, 10), 0.8);
        assert_eq!(level(Difficulty::Hard, 0), 1.3);
        assert_eq!(level(Difficulty::Auto, 0), 1.0);
        assert!((level(Difficulty::Auto, 3) - 1.15).abs() < 1e-6);
        assert!((level(Difficulty::Auto, 40) - 1.3).abs() < 1e-6);
    }

    #[test]
    fn mini_routine_three_distinct_exercises() {
        for seed in 0..12 {
            let r = mini_routine(seed, 300, 1.0);
            assert_eq!(r.len(), 3);
            assert!(r[0].exercise != r[1].exercise && r[1].exercise != r[2].exercise && r[0].exercise != r[2].exercise);
        }
    }

    #[test]
    fn mini_routine_rotates_by_day() {
        assert_ne!(mini_routine(0, 300, 1.0)[0].exercise, mini_routine(1, 300, 1.0)[0].exercise);
    }

    #[test]
    fn routine_fits_short_long_break() {
        assert!(total(&mini_routine(0, 90, 1.3)) <= 60);
        assert!(mini_routine(0, 59, 1.0).is_empty());
        assert!(total(&mini_routine(0, 300, 1.3)) <= 120);
        assert_eq!(total(&mini_routine(0, 300, 1.0)), 90);
    }

    #[test]
    fn full_session_is_about_five_minutes() {
        let s = full_session(1.0);
        assert!((270..=330).contains(&total(&s)));
        let order: Vec<Exercise> = s.iter().map(|x| x.exercise).collect();
        assert_eq!(order, Exercise::ALL.to_vec());
        assert!(s.iter().all(|x| x.speed == 1.0));
    }
}
