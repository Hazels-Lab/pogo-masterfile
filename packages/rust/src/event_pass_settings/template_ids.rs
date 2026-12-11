//! Generated from Pokémon GO masterfile — group "eventPassSettings" templateIds.

use crate::{AllVariants, AsStr, FromStrEnum};
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, AllVariants, AsStr, FromStrEnum,
)]
pub enum EventPassSettingsTemplateId {
    #[serde(rename = "EVENT_PASS_DECEMBER2026_SEASON")]
    EventPassDecember2026Season,
    #[serde(rename = "EVENT_PASS_LIVE_OPS_2026_TROPICAL_PARADISE")]
    EventPassLiveOps2026TropicalParadise,
    #[serde(rename = "EVENT_PASS_SYNAPSE_WINTER_2027_EVENT")]
    EventPassSynapseWinter2027Event,
}
