use serde::{Deserialize, Serialize};

/// Stable IDs from Gloam's Glo AI character catalog.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GloMascot {
    Fox,
    Otter,
    Owl,
    Bunny,
    #[default]
    #[serde(other)]
    Panda,
}

impl GloMascot {
    pub(crate) const ALL: [Self; 5] = [Self::Panda, Self::Fox, Self::Otter, Self::Owl, Self::Bunny];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Panda => "Panda",
            Self::Fox => "Fox",
            Self::Otter => "Otter",
            Self::Owl => "Owl",
            Self::Bunny => "Bunny",
        }
    }
}
