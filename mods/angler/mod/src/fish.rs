use crate::tuning;
/// The size of the shadow: all that a player knows before the catch is out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SizeClass {
    #[default]
    Small,
    Medium,
    Large,
    Huge,
}

impl SizeClass {
    pub const ALL: [Self; 4] = [Self::Small, Self::Medium, Self::Large, Self::Huge];

    pub fn of_cm(cm: f64) -> Self {
        Self::ALL
            .into_iter()
            .find(|c| cm <= tuning::size_class(*c).0)
            .unwrap_or(Self::Huge)
    }
}

/// How a catch fights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Style {
    /// Short, quick jerks in series.
    #[default]
    Jerky,
    /// Pulls down for long, then rests for long.
    Diving,
    /// Lies on its side and waits until you believe it.
    Shamming,
    /// Doesn't fight, but snags on the bottom.
    DeadWeight,
    /// Somebody holds the other end: the harder you pull, the harder they do.
    Contrary,
    /// You won't land this one.
    Giant,
}

impl Style {
    pub const ALL: [Self; 6] = [
        Self::Jerky,
        Self::Diving,
        Self::Shamming,
        Self::DeadWeight,
        Self::Contrary,
        Self::Giant,
    ];
}
