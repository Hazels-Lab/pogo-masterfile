// Generated from Pokémon GO masterfile — group "nonCombatMoveSettings", 29 entries (variant aliases).

import type { S } from "../../_utils";
import type { NonCombatMoveSettings } from "../types";

export type NonCombatMoveSettingsV0388MoveSpacialRend = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0388_MOVE_SPACIAL_REND",
		{
			bonusEffect: {
				spaceBonus: {
					encounterRangeMeters: 80;
					pokemonVisibleRangeMeters: 90;
					serverAllowableEncounterRangeMeters: 350;
				};
			};
			bonusType: "SPACE_BONUS";
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			uniqueId: "SPACIAL_REND";
		}
	>
>;
export type NonCombatMoveSettingsV0394MoveRoarOfTime = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0394_MOVE_ROAR_OF_TIME",
		{
			bonusEffect: {
				timeBonus: {
					affectedItems: ["ITEM_INCENSE_ORDINARY", "ITEM_INCENSE_DAILY_ADVENTURE", "ITEM_STAR_PIECE", "ITEM_LUCKY_EGG"];
				};
			};
			bonusType: "TIME_BONUS";
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "360000";
			extraDurationMs: "4000";
			uniqueId: "ROAR_OF_TIME";
		}
	>
>;
export type NonCombatMoveSettingsV0404MoveSunsteelStrike = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0404_MOVE_SUNSTEEL_STRIKE",
		{
			bonusEffect: {
				dayNightBonus: {
					incenseItem: "ITEM_INCENSE_DAY_BONUS";
				};
			};
			bonusType: "DAY_BONUS";
			cost: {
				candyCost: 3;
				stardustCost: 3000;
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			uniqueId: "SUNSTEEL_STRIKE";
		}
	>
>;
export type NonCombatMoveSettingsV0405MoveMoongeistBeam = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0405_MOVE_MOONGEIST_BEAM",
		{
			bonusEffect: {
				dayNightBonus: {
					incenseItem: "ITEM_INCENSE_NIGHT_BONUS";
				};
			};
			bonusType: "NIGHT_BONUS";
			cost: {
				candyCost: 3;
				stardustCost: 3000;
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			uniqueId: "MOONGEIST_BEAM";
		}
	>
>;
export type NonCombatMoveSettingsV0466MoveFreezeShock = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0466_MOVE_FREEZE_SHOCK",
		{
			bonusEffect: {
				slowFreezeBonus: {
					catchCircleOuterTimeScaleOverride: 0.5;
					catchCircleSpeedChangeThreshold: 1;
					catchCircleTimeScaleOverride: 0.5;
				};
			};
			bonusType: "FREEZE_BONUS";
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "FREEZE_SHOCK";
		}
	>
>;
export type NonCombatMoveSettingsV0467MoveIceBurn = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0467_MOVE_ICE_BURN",
		{
			bonusEffect: {
				slowFreezeBonus: {
					catchCircleOuterTimeScaleOverride: 4;
					catchCircleSpeedChangeThreshold: 1.6;
					catchCircleTimeScaleOverride: 0.2;
				};
			};
			bonusType: "SLOW_BONUS";
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "ICE_BURN";
		}
	>
>;
export type NonCombatMoveSettingsV0469MoveBehemothBlade = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0469_MOVE_BEHEMOTH_BLADE",
		{
			bonusEffect: {
				attackDefenseBonus: {
					attributes: [
						{
							combatTypes: ["COMBAT_TYPE_RAID"];
						},
						{
							combatTypes: ["COMBAT_TYPE_DMAX", "COMBAT_TYPE_GMAX"];
						},
					];
				};
			};
			bonusType: "ATTACK_BONUS";
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "360000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "BEHEMOTH_BLADE";
		}
	>
>;
export type NonCombatMoveSettingsV0470MoveBehemothBash = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0470_MOVE_BEHEMOTH_BASH",
		{
			bonusEffect: {
				attackDefenseBonus: {
					attributes: [
						{
							combatTypes: ["COMBAT_TYPE_RAID"];
						},
						{
							combatTypes: ["COMBAT_TYPE_DMAX", "COMBAT_TYPE_GMAX"];
						},
					];
				};
			};
			bonusType: "DEFENSE_BONUS";
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "360000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "BEHEMOTH_BASH";
		}
	>
>;
export type NonCombatMoveSettingsV0482MoveDynamaxCannon = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0482_MOVE_DYNAMAX_CANNON",
		{
			bonusEffect: {
				maxMoveBonus: {
					excludedPokedexIds: ["ZACIAN", "ZAMAZENTA"];
					numAllMaxMoveLevelIncrease: 1;
				};
			};
			bonusType: "MAX_MOVE_BONUS";
			cost: {
				candyCost: 30;
				stardustCost: 5000;
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
			};
			uniqueId: "DYNAMAX_CANNON";
		}
	>
>;
export type NonCombatMoveSettingsV0597MoveMultiAttackNormal = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0597_MOVE_MULTI_ATTACK_NORMAL",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
				stardustCost: 5000;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_NORMAL";
		}
	>
>;
export type NonCombatMoveSettingsV0598MoveMultiAttackFighting = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0598_MOVE_MULTI_ATTACK_FIGHTING",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_FIGHTING";
		}
	>
>;
export type NonCombatMoveSettingsV0599MoveMultiAttackFlying = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0599_MOVE_MULTI_ATTACK_FLYING",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_FLYING";
		}
	>
>;
export type NonCombatMoveSettingsV0600MoveMultiAttackPoison = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0600_MOVE_MULTI_ATTACK_POISON",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_POISON";
		}
	>
>;
export type NonCombatMoveSettingsV0601MoveMultiAttackGround = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0601_MOVE_MULTI_ATTACK_GROUND",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_GROUND";
		}
	>
>;
export type NonCombatMoveSettingsV0602MoveMultiAttackRock = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0602_MOVE_MULTI_ATTACK_ROCK",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_ROCK";
		}
	>
>;
export type NonCombatMoveSettingsV0603MoveMultiAttackBug = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0603_MOVE_MULTI_ATTACK_BUG",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_BUG";
		}
	>
>;
export type NonCombatMoveSettingsV0604MoveMultiAttackGhost = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0604_MOVE_MULTI_ATTACK_GHOST",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_GHOST";
		}
	>
>;
export type NonCombatMoveSettingsV0605MoveMultiAttackSteel = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0605_MOVE_MULTI_ATTACK_STEEL",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_STEEL";
		}
	>
>;
export type NonCombatMoveSettingsV0606MoveMultiAttackFire = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0606_MOVE_MULTI_ATTACK_FIRE",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_FIRE";
		}
	>
>;
export type NonCombatMoveSettingsV0607MoveMultiAttackWater = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0607_MOVE_MULTI_ATTACK_WATER",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_WATER";
		}
	>
>;
export type NonCombatMoveSettingsV0608MoveMultiAttackGrass = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0608_MOVE_MULTI_ATTACK_GRASS",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_GRASS";
		}
	>
>;
export type NonCombatMoveSettingsV0609MoveMultiAttackElectric = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0609_MOVE_MULTI_ATTACK_ELECTRIC",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_ELECTRIC";
		}
	>
>;
export type NonCombatMoveSettingsV0610MoveMultiAttackPsychic = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0610_MOVE_MULTI_ATTACK_PSYCHIC",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_PSYCHIC";
		}
	>
>;
export type NonCombatMoveSettingsV0611MoveMultiAttackIce = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0611_MOVE_MULTI_ATTACK_ICE",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_ICE";
		}
	>
>;
export type NonCombatMoveSettingsV0612MoveMultiAttackDragon = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0612_MOVE_MULTI_ATTACK_DRAGON",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_DRAGON";
		}
	>
>;
export type NonCombatMoveSettingsV0613MoveMultiAttackDark = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0613_MOVE_MULTI_ATTACK_DARK",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_DARK";
		}
	>
>;
export type NonCombatMoveSettingsV0614MoveMultiAttackFairy = S<
	NonCombatMoveSettings<
		"NON_COMBAT_V0614_MOVE_MULTI_ATTACK_FAIRY",
		{
			bonusEffect: object;
			bonusType: 12;
			cost: {
				candyCost: 5;
			};
			durationMs: "600000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "MULTI_ATTACK_FAIRY";
		}
	>
>;
export type NonCombatMoveSettingsVmMoveTempEvolutionMegaXV0150PokemonMewtwo = S<
	NonCombatMoveSettings<
		"NON_COMBAT_VM_MOVE_TEMP_EVOLUTION_MEGA_X_V0150_POKEMON_MEWTWO",
		{
			bonusEffect: {
				megaMoveBonus: {
					extraMegaRaidShieldBreak: 1;
					specialMove: "TEMP_EVOLUTION_MEGA_X_V0150_POKEMON_MEWTWO";
				};
			};
			bonusType: "MEGA_X_BONUS";
			cost: {
				candyCost: 5;
				tempEvoResourceCost: {
					megaEnergyCost: 75;
					tempEvoPokemonBranch: {
						pokedexId: "MEWTWO";
						tempEvoId: "TEMP_EVOLUTION_MEGA_X";
					};
				};
			};
			durationMs: "600000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMegaRaidLobby: true;
			};
			uniqueId: "TEMP_EVOLUTION_MEGA_X_V0150_POKEMON_MEWTWO";
		}
	>
>;
export type NonCombatMoveSettingsVmMoveTempEvolutionMegaYV0150PokemonMewtwo = S<
	NonCombatMoveSettings<
		"NON_COMBAT_VM_MOVE_TEMP_EVOLUTION_MEGA_Y_V0150_POKEMON_MEWTWO",
		{
			bonusEffect: {
				megaMoveBonus: {
					specialMove: "TEMP_EVOLUTION_MEGA_Y_V0150_POKEMON_MEWTWO";
					visibleAppraisalStarTiers: [3, 4];
				};
			};
			bonusType: "MEGA_Y_BONUS";
			cost: {
				candyCost: 5;
				tempEvoResourceCost: {
					megaEnergyCost: 75;
					tempEvoPokemonBranch: {
						pokedexId: "MEWTWO";
						tempEvoId: "TEMP_EVOLUTION_MEGA_Y";
					};
				};
			};
			durationMs: "720000";
			extraDurationMs: "4000";
			innLobbyActivationSettings: {
				enableActivationInMaxLobby: true;
				enableActivationInRaidLobby: true;
			};
			uniqueId: "TEMP_EVOLUTION_MEGA_Y_V0150_POKEMON_MEWTWO";
		}
	>
>;

export type NonCombatMoveSettingsMasterfileEntry =
	| NonCombatMoveSettingsV0388MoveSpacialRend
	| NonCombatMoveSettingsV0394MoveRoarOfTime
	| NonCombatMoveSettingsV0404MoveSunsteelStrike
	| NonCombatMoveSettingsV0405MoveMoongeistBeam
	| NonCombatMoveSettingsV0466MoveFreezeShock
	| NonCombatMoveSettingsV0467MoveIceBurn
	| NonCombatMoveSettingsV0469MoveBehemothBlade
	| NonCombatMoveSettingsV0470MoveBehemothBash
	| NonCombatMoveSettingsV0482MoveDynamaxCannon
	| NonCombatMoveSettingsV0597MoveMultiAttackNormal
	| NonCombatMoveSettingsV0598MoveMultiAttackFighting
	| NonCombatMoveSettingsV0599MoveMultiAttackFlying
	| NonCombatMoveSettingsV0600MoveMultiAttackPoison
	| NonCombatMoveSettingsV0601MoveMultiAttackGround
	| NonCombatMoveSettingsV0602MoveMultiAttackRock
	| NonCombatMoveSettingsV0603MoveMultiAttackBug
	| NonCombatMoveSettingsV0604MoveMultiAttackGhost
	| NonCombatMoveSettingsV0605MoveMultiAttackSteel
	| NonCombatMoveSettingsV0606MoveMultiAttackFire
	| NonCombatMoveSettingsV0607MoveMultiAttackWater
	| NonCombatMoveSettingsV0608MoveMultiAttackGrass
	| NonCombatMoveSettingsV0609MoveMultiAttackElectric
	| NonCombatMoveSettingsV0610MoveMultiAttackPsychic
	| NonCombatMoveSettingsV0611MoveMultiAttackIce
	| NonCombatMoveSettingsV0612MoveMultiAttackDragon
	| NonCombatMoveSettingsV0613MoveMultiAttackDark
	| NonCombatMoveSettingsV0614MoveMultiAttackFairy
	| NonCombatMoveSettingsVmMoveTempEvolutionMegaXV0150PokemonMewtwo
	| NonCombatMoveSettingsVmMoveTempEvolutionMegaYV0150PokemonMewtwo;

export type NonCombatMoveSettingsTemplateID = NonCombatMoveSettingsMasterfileEntry["templateId"];
