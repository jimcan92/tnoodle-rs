//! Upstream PuzzleRegistry keys. Puzzle implementations arrive in later phases.
use crate::scrambles::{DynPuzzle, Error};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PuzzleRegistry {
    Two,
    Three,
    Four,
    FourFast,
    Five,
    Six,
    Seven,
    ThreeNi,
    FourNi,
    FiveNi,
    ThreeFm,
    Pyram,
    Sq1,
    Minx,
    Clock,
    Skewb,
    Fto,
}
impl PuzzleRegistry {
    pub const ALL: [Self; 17] = [
        Self::Two,
        Self::Three,
        Self::Four,
        Self::FourFast,
        Self::Five,
        Self::Six,
        Self::Seven,
        Self::ThreeNi,
        Self::FourNi,
        Self::FiveNi,
        Self::ThreeFm,
        Self::Pyram,
        Self::Sq1,
        Self::Minx,
        Self::Clock,
        Self::Skewb,
        Self::Fto,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Two => "222",
            Self::Three => "333",
            Self::Four => "444",
            Self::FourFast => "444fast",
            Self::Five => "555",
            Self::Six => "666",
            Self::Seven => "777",
            Self::ThreeNi => "333ni",
            Self::FourNi => "444ni",
            Self::FiveNi => "555ni",
            Self::ThreeFm => "333fm",
            Self::Pyram => "pyram",
            Self::Sq1 => "sq1",
            Self::Minx => "minx",
            Self::Clock => "clock",
            Self::Skewb => "skewb",
            Self::Fto => "fto",
        }
    }
    pub fn get(self) -> Result<Box<dyn DynPuzzle>, Error> {
        match self {
            Self::Two => Ok(Box::new(crate::puzzle::TwoByTwoCubePuzzle)),
            Self::Three => Ok(Box::new(crate::puzzle::ThreeByThreeCubePuzzle)),
            Self::Four => Ok(Box::new(crate::puzzle::FourByFourCubePuzzle::new())),
            Self::FourNi => Ok(Box::new(
                crate::puzzle::NoInspectionFourByFourCubePuzzle::new(),
            )),
            Self::FourFast => Ok(Box::new(
                crate::puzzle::FourByFourRandomTurnsCubePuzzle::new(),
            )),
            Self::ThreeNi => Ok(Box::new(crate::puzzle::NoInspectionThreeByThreeCubePuzzle)),
            Self::ThreeFm => Ok(Box::new(crate::puzzle::ThreeByThreeCubeFewestMovesPuzzle)),
            Self::Five => Ok(Box::new(crate::puzzle::CubePuzzle::new(5))),
            Self::Six => Ok(Box::new(crate::puzzle::CubePuzzle::new(6))),
            Self::Seven => Ok(Box::new(crate::puzzle::CubePuzzle::new(7))),
            Self::FiveNi => Ok(Box::new(
                crate::puzzle::NoInspectionFiveByFiveCubePuzzle::new(),
            )),
            Self::Pyram => Ok(Box::new(crate::puzzle::PyraminxPuzzle)),
            Self::Skewb => Ok(Box::new(crate::puzzle::SkewbPuzzle)),
            Self::Minx => Ok(Box::new(crate::puzzle::MegaminxPuzzle)),
            Self::Sq1 => Ok(Box::new(crate::puzzle::SquareOnePuzzle)),
            Self::Clock => Ok(Box::new(crate::puzzle::ClockPuzzle)),
            Self::Fto => Ok(Box::new(crate::puzzle::FaceTurningOctahedronPuzzle)),
        }
    }
}
impl std::str::FromStr for PuzzleRegistry {
    type Err = Error;
    fn from_str(key: &str) -> Result<Self, Error> {
        Self::ALL
            .into_iter()
            .find(|p| p.key() == key)
            .ok_or_else(|| Error::UnknownPuzzle(key.into()))
    }
}
pub fn get(key: &str) -> Result<Box<dyn DynPuzzle>, Error> {
    key.parse::<PuzzleRegistry>()?.get()
}
