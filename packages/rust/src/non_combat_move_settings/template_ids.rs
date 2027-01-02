//! Generated from Pokémon GO masterfile — group "nonCombatMoveSettings" templateIds.

use crate::{AllVariants, AsStr, FromStrEnum};
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, AllVariants, AsStr, FromStrEnum,
)]
pub enum NonCombatMoveSettingsTemplateId {
    #[serde(rename = "NON_COMBAT_V0388_MOVE_SPACIAL_REND")]
    NonCombatV0388MoveSpacialRend,
    #[serde(rename = "NON_COMBAT_V0394_MOVE_ROAR_OF_TIME")]
    NonCombatV0394MoveRoarOfTime,
    #[serde(rename = "NON_COMBAT_V0404_MOVE_SUNSTEEL_STRIKE")]
    NonCombatV0404MoveSunsteelStrike,
    #[serde(rename = "NON_COMBAT_V0405_MOVE_MOONGEIST_BEAM")]
    NonCombatV0405MoveMoongeistBeam,
    #[serde(rename = "NON_COMBAT_V0466_MOVE_FREEZE_SHOCK")]
    NonCombatV0466MoveFreezeShock,
    #[serde(rename = "NON_COMBAT_V0467_MOVE_ICE_BURN")]
    NonCombatV0467MoveIceBurn,
    #[serde(rename = "NON_COMBAT_V0469_MOVE_BEHEMOTH_BLADE")]
    NonCombatV0469MoveBehemothBlade,
    #[serde(rename = "NON_COMBAT_V0470_MOVE_BEHEMOTH_BASH")]
    NonCombatV0470MoveBehemothBash,
    #[serde(rename = "NON_COMBAT_V0482_MOVE_DYNAMAX_CANNON")]
    NonCombatV0482MoveDynamaxCannon,
    #[serde(rename = "NON_COMBAT_V0597_MOVE_MULTI_ATTACK_NORMAL")]
    NonCombatV0597MoveMultiAttackNormal,
    #[serde(rename = "NON_COMBAT_V0598_MOVE_MULTI_ATTACK_FIGHTING")]
    NonCombatV0598MoveMultiAttackFighting,
    #[serde(rename = "NON_COMBAT_V0599_MOVE_MULTI_ATTACK_FLYING")]
    NonCombatV0599MoveMultiAttackFlying,
    #[serde(rename = "NON_COMBAT_V0600_MOVE_MULTI_ATTACK_POISON")]
    NonCombatV0600MoveMultiAttackPoison,
    #[serde(rename = "NON_COMBAT_V0601_MOVE_MULTI_ATTACK_GROUND")]
    NonCombatV0601MoveMultiAttackGround,
    #[serde(rename = "NON_COMBAT_V0602_MOVE_MULTI_ATTACK_ROCK")]
    NonCombatV0602MoveMultiAttackRock,
    #[serde(rename = "NON_COMBAT_V0603_MOVE_MULTI_ATTACK_BUG")]
    NonCombatV0603MoveMultiAttackBug,
    #[serde(rename = "NON_COMBAT_V0604_MOVE_MULTI_ATTACK_GHOST")]
    NonCombatV0604MoveMultiAttackGhost,
    #[serde(rename = "NON_COMBAT_V0605_MOVE_MULTI_ATTACK_STEEL")]
    NonCombatV0605MoveMultiAttackSteel,
    #[serde(rename = "NON_COMBAT_V0606_MOVE_MULTI_ATTACK_FIRE")]
    NonCombatV0606MoveMultiAttackFire,
    #[serde(rename = "NON_COMBAT_V0607_MOVE_MULTI_ATTACK_WATER")]
    NonCombatV0607MoveMultiAttackWater,
    #[serde(rename = "NON_COMBAT_V0608_MOVE_MULTI_ATTACK_GRASS")]
    NonCombatV0608MoveMultiAttackGrass,
    #[serde(rename = "NON_COMBAT_V0609_MOVE_MULTI_ATTACK_ELECTRIC")]
    NonCombatV0609MoveMultiAttackElectric,
    #[serde(rename = "NON_COMBAT_V0610_MOVE_MULTI_ATTACK_PSYCHIC")]
    NonCombatV0610MoveMultiAttackPsychic,
    #[serde(rename = "NON_COMBAT_V0611_MOVE_MULTI_ATTACK_ICE")]
    NonCombatV0611MoveMultiAttackIce,
    #[serde(rename = "NON_COMBAT_V0612_MOVE_MULTI_ATTACK_DRAGON")]
    NonCombatV0612MoveMultiAttackDragon,
    #[serde(rename = "NON_COMBAT_V0613_MOVE_MULTI_ATTACK_DARK")]
    NonCombatV0613MoveMultiAttackDark,
    #[serde(rename = "NON_COMBAT_V0614_MOVE_MULTI_ATTACK_FAIRY")]
    NonCombatV0614MoveMultiAttackFairy,
    #[serde(rename = "NON_COMBAT_VM_MOVE_TEMP_EVOLUTION_MEGA_X_V0150_POKEMON_MEWTWO")]
    NonCombatVmMoveTempEvolutionMegaXV0150PokemonMewtwo,
    #[serde(rename = "NON_COMBAT_VM_MOVE_TEMP_EVOLUTION_MEGA_Y_V0150_POKEMON_MEWTWO")]
    NonCombatVmMoveTempEvolutionMegaYV0150PokemonMewtwo,
}
