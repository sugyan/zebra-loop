//! Difficulty levels.

use std::fmt;
use std::str::FromStr;

/// How hard a puzzle is, from the techniques that solving it takes. The levels
/// are ordered: `Easy` is the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
pub enum Difficulty {
    /// The basic techniques are enough.
    Easy,
    /// Takes a technique above those of `Easy`.
    Medium,
    /// Takes a technique above those of `Medium`.
    Hard,
    /// Takes a technique above those of `Hard`.
    Expert,
    /// Takes a technique above those of `Expert`.
    Master,
}

impl Difficulty {
    /// All levels, from the easiest to the hardest.
    pub const ALL: [Difficulty; 5] = [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::Expert,
        Difficulty::Master,
    ];

    /// The name of the level, which `FromStr` and the serde form read back.
    pub fn as_str(self) -> &'static str {
        match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
            Difficulty::Expert => "expert",
            Difficulty::Master => "master",
        }
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl FromStr for Difficulty {
    type Err = DifficultyError;

    fn from_str(s: &str) -> Result<Difficulty, DifficultyError> {
        Difficulty::ALL
            .into_iter()
            .find(|level| level.as_str() == s)
            .ok_or(DifficultyError)
    }
}

/// The text is not the name of a [`Difficulty`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DifficultyError;

impl fmt::Display for DifficultyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "expected a difficulty: `easy`, `medium`, `hard`, `expert` or `master`"
        )
    }
}

impl std::error::Error for DifficultyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        let names = Difficulty::ALL.map(Difficulty::as_str);
        assert_eq!(names, ["easy", "medium", "hard", "expert", "master"]);
        for level in Difficulty::ALL {
            assert_eq!(level.to_string().parse(), Ok(level));
        }
        for wrong in ["", "Easy", " easy", "fiendish"] {
            assert_eq!(wrong.parse::<Difficulty>(), Err(DifficultyError));
        }
        assert_eq!(
            DifficultyError.to_string(),
            "expected a difficulty: `easy`, `medium`, `hard`, `expert` or `master`"
        );
    }

    #[test]
    fn levels_are_ordered() {
        assert!(Difficulty::ALL.is_sorted_by(|a, b| a < b));
    }
}
