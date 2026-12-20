// Generated from Pokémon GO masterfile — group "eventPassTierSettings", 400 entries (structural types).

import type { W } from "../_utils";

export interface EventPassTierSettings<TemplateID extends string = string, TData extends EventPassTierSettingsData = EventPassTierSettingsData> {
	templateId: TemplateID;
	data: {
		templateId: TemplateID;
		eventPassTierSettings: TData;
	};
}
export type EventPassTierSettingsType = W<EventPassTierSettings>;

export interface EventPassTierSettingsData {
	activeBonusDisplaySettings?: {
		bonusBoxes: Array<{
			iconType: "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID";
			text:
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName: "go_pass_cumulative_bonuses_header";
	};
	bonusSettings?: {
		bonusBoxes: Array<{
			iconType: "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID";
			text:
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName:
			| "season_pass_milestone_bonus_title_01"
			| "season_pass_milestone_bonus_title_02"
			| "season_pass_milestone_bonus_title_03"
			| "season_pass_milestone_bonus_title_04";
	};
	isMilestoneRank?: boolean;
	minPointsRequired?: number;
	rank: number;
	rewards?: Array<{
		candy?: {
			amount: number;
			pokemonId:
				| "BERGMITE"
				| "CHARCADET"
				| "CHESPIN"
				| "CUBCHOO"
				| "DRATINI"
				| "ELECTABUZZ"
				| "FIDOUGH"
				| "GOOMY"
				| "GREAVARD"
				| "KYUREM"
				| "LAPRAS"
				| "MAGMAR"
				| "MASCHIFF"
				| "PIKACHU"
				| "SANDYGAST"
				| "SINISTEA"
				| "SKIDDO"
				| "SNORUNT"
				| "STARLY"
				| "STARYU"
				| "TADBULB"
				| "VANILLITE"
				| "VOLTORB"
				| "WEEDLE";
		};
		exp?: number;
		item?: {
			amount: number;
			item:
				| "ITEM_GOLDEN_PINAP_BERRY"
				| "ITEM_GOLDEN_RAZZ_BERRY"
				| "ITEM_GREAT_BALL"
				| "ITEM_INCENSE_ORDINARY"
				| "ITEM_INCUBATOR_BASIC"
				| "ITEM_INCUBATOR_SUPER"
				| "ITEM_INCUBATOR_TIMED"
				| "ITEM_LEADER_MAP_FRAGMENT"
				| "ITEM_LUCKY_EGG"
				| "ITEM_MOVE_REROLL_FAST_ATTACK"
				| "ITEM_MOVE_REROLL_SPECIAL_ATTACK"
				| "ITEM_MP"
				| "ITEM_NANAB_BERRY"
				| "ITEM_PAID_RAID_TICKET"
				| "ITEM_POFFIN"
				| "ITEM_POKE_BALL"
				| "ITEM_RARE_CANDY"
				| "ITEM_RAZZ_BERRY"
				| "ITEM_STAR_PIECE"
				| "ITEM_TROY_DISK"
				| "ITEM_ULTRA_BALL"
				| "ITEM_XL_RARE_CANDY";
		};
		playerAttribute?: {
			durationMins: number;
			key:
				| "december2026_season_pass_entitlement"
				| "december2026_season_pass_rank_01"
				| "december2026_season_pass_rank_02"
				| "december2026_season_pass_rank_03"
				| "december2026_season_pass_rank_04";
		};
		pokemonEncounter?: {
			isFeaturedPokemon: boolean;
			pokemonDisplay?: {
				breadModeEnum?: "BREAD_MODE";
				form:
					| "AVALUGG_HISUIAN"
					| "BEEDRILL_NORMAL"
					| "CHARCADET_NORMAL"
					| "CUBCHOO_NORMAL"
					| "ELECTABUZZ_NORMAL"
					| "FIDOUGH_NORMAL"
					| "GLALIE_NORMAL"
					| "GOOMY_NORMAL"
					| "GREAVARD_NORMAL"
					| "KYUREM_NORMAL"
					| "MAGMAR_NORMAL"
					| "MASCHIFF_NORMAL"
					| "PIKACHU_NORMAL"
					| "QUILLADIN_NORMAL"
					| "SANDYGAST_NORMAL"
					| "SKIDDO_NORMAL"
					| "SNORUNT_NORMAL"
					| "STARAVIA_NORMAL"
					| "STARYU_NORMAL"
					| "TADBULB_NORMAL"
					| "VANILLISH_NORMAL"
					| "VOLTORB_HISUIAN"
					| "VOLTORB_NORMAL";
			};
			pokemonId:
				| "AVALUGG"
				| "BEEDRILL"
				| "CHARCADET"
				| "CUBCHOO"
				| "DRAGONAIR"
				| "ELECTABUZZ"
				| "FIDOUGH"
				| "GLALIE"
				| "GOOMY"
				| "GREAVARD"
				| "KYUREM"
				| "LAPRAS"
				| "MAGMAR"
				| "MASCHIFF"
				| "PIKACHU"
				| "QUILLADIN"
				| "SANDYGAST"
				| "SINISTEA"
				| "SKIDDO"
				| "SNORUNT"
				| "STARAVIA"
				| "STARYU"
				| "TADBULB"
				| "VANILLISH"
				| "VOLTORB";
			statsLimitsOverride?: {
				maxPokemonLevel: number;
				minPokemonLevel: number;
			};
		};
		stardust?: number;
		type: "CANDY" | "EXPERIENCE" | "ITEM" | "PLAYER_ATTRIBUTE" | "POKEMON_ENCOUNTER" | "STARDUST" | "XL_CANDY";
		xlCandy?: {
			amount: number;
			pokemonId:
				| "CHESPIN"
				| "CUBCHOO"
				| "ELECTABUZZ"
				| "FIDOUGH"
				| "GOOMY"
				| "GREAVARD"
				| "KYUREM"
				| "LAPRAS"
				| "MAGMAR"
				| "MASCHIFF"
				| "PIKACHU"
				| "SANDYGAST"
				| "SINISTEA"
				| "SNORUNT"
				| "STARLY"
				| "STARYU"
				| "TADBULB"
				| "VANILLITE"
				| "VOLTORB"
				| "WEEDLE";
		};
	}>;
	track: "FREE" | "PREMIUM";
}
