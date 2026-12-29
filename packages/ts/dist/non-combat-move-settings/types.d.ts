// Generated from Pokémon GO masterfile — group "nonCombatMoveSettings", 29 entries (structural types).

import type { W } from "../_utils";

export interface NonCombatMoveSettings<TemplateID extends string = string, TData extends NonCombatMoveSettingsData = NonCombatMoveSettingsData> {
	templateId: TemplateID;
	data: {
		templateId: TemplateID;
		nonCombatMoveSettings: TData & {
			enableMultiUse: true;
			enableNonCombatMove: true;
		};
	};
}
export type NonCombatMoveSettingsType = W<NonCombatMoveSettings>;

export interface NonCombatMoveSettingsData {
	bonusEffect: {
		attackDefenseBonus?: {
			attributes: [
				{
					combatTypes: ["COMBAT_TYPE_RAID"];
				},
				{
					combatTypes: ["COMBAT_TYPE_DMAX", "COMBAT_TYPE_GMAX"];
				},
			];
		};
		dayNightBonus?: {
			incenseItem: "ITEM_INCENSE_DAY_BONUS" | "ITEM_INCENSE_NIGHT_BONUS";
		};
		maxMoveBonus?: {
			excludedPokedexIds: ["ZACIAN", "ZAMAZENTA"];
			numAllMaxMoveLevelIncrease: number;
		};
		megaMoveBonus?: {
			extraMegaRaidShieldBreak?: number;
			specialMove: "TEMP_EVOLUTION_MEGA_X_V0150_POKEMON_MEWTWO" | "TEMP_EVOLUTION_MEGA_Y_V0150_POKEMON_MEWTWO";
			visibleAppraisalStarTiers?: [number, number];
		};
		slowFreezeBonus?: {
			catchCircleOuterTimeScaleOverride: number;
			catchCircleSpeedChangeThreshold: number;
			catchCircleTimeScaleOverride: number;
		};
		spaceBonus?: {
			encounterRangeMeters: number;
			pokemonVisibleRangeMeters: number;
			serverAllowableEncounterRangeMeters: number;
		};
		timeBonus?: {
			affectedItems: ["ITEM_INCENSE_ORDINARY", "ITEM_INCENSE_DAILY_ADVENTURE", "ITEM_STAR_PIECE", "ITEM_LUCKY_EGG"];
		};
	};
	bonusType:
		| number
		| "ATTACK_BONUS"
		| "DAY_BONUS"
		| "DEFENSE_BONUS"
		| "FREEZE_BONUS"
		| "MAX_MOVE_BONUS"
		| "MEGA_X_BONUS"
		| "MEGA_Y_BONUS"
		| "NIGHT_BONUS"
		| "SLOW_BONUS"
		| "SPACE_BONUS"
		| "TIME_BONUS";
	cost: {
		candyCost: number;
		stardustCost?: number;
		tempEvoResourceCost?: {
			megaEnergyCost: number;
			tempEvoPokemonBranch: {
				pokedexId: "MEWTWO";
				tempEvoId: "TEMP_EVOLUTION_MEGA_X" | "TEMP_EVOLUTION_MEGA_Y";
			};
		};
	};
	durationMs: "360000" | "600000" | "720000";
	extraDurationMs?: "4000";
	innLobbyActivationSettings?: {
		enableActivationInMaxLobby?: boolean;
		enableActivationInMegaRaidLobby?: boolean;
		enableActivationInRaidLobby?: boolean;
	};
	uniqueId:
		| "BEHEMOTH_BASH"
		| "BEHEMOTH_BLADE"
		| "DYNAMAX_CANNON"
		| "FREEZE_SHOCK"
		| "ICE_BURN"
		| "MOONGEIST_BEAM"
		| "MULTI_ATTACK_BUG"
		| "MULTI_ATTACK_DARK"
		| "MULTI_ATTACK_DRAGON"
		| "MULTI_ATTACK_ELECTRIC"
		| "MULTI_ATTACK_FAIRY"
		| "MULTI_ATTACK_FIGHTING"
		| "MULTI_ATTACK_FIRE"
		| "MULTI_ATTACK_FLYING"
		| "MULTI_ATTACK_GHOST"
		| "MULTI_ATTACK_GRASS"
		| "MULTI_ATTACK_GROUND"
		| "MULTI_ATTACK_ICE"
		| "MULTI_ATTACK_NORMAL"
		| "MULTI_ATTACK_POISON"
		| "MULTI_ATTACK_PSYCHIC"
		| "MULTI_ATTACK_ROCK"
		| "MULTI_ATTACK_STEEL"
		| "MULTI_ATTACK_WATER"
		| "ROAR_OF_TIME"
		| "SPACIAL_REND"
		| "SUNSTEEL_STRIKE"
		| "TEMP_EVOLUTION_MEGA_X_V0150_POKEMON_MEWTWO"
		| "TEMP_EVOLUTION_MEGA_Y_V0150_POKEMON_MEWTWO";
}
