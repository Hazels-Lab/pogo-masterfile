// Generated from Pokémon GO masterfile — group "eventPassTierSettings", 520 entries (structural types).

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
			iconType: "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID" | "RAID_PASS";
			text:
				| "1.5x_xp_raid_bonus"
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "bonus_two_free_raid_passes_paid"
				| "dai_duration_double"
				| "gift_open_double_stardust"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "incubator_distance_half"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName: "active_bonuses_label" | "go_pass_cumulative_bonuses_header";
	};
	bonusSettings?: {
		bonusBoxes: Array<{
			iconType: "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID" | "RAID_PASS";
			text:
				| "1.5x_xp_raid_bonus"
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "bonus_two_free_raid_passes_paid"
				| "dai_duration_double"
				| "gift_open_double_stardust"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "incubator_distance_half"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName:
			| "1.5x_xp_raid_bonus"
			| "gift_open_double_stardust"
			| "season_pass_milestone_bonus_title_01"
			| "season_pass_milestone_bonus_title_02"
			| "season_pass_milestone_bonus_title_03"
			| "season_pass_milestone_bonus_title_04"
			| "short_bonus_daily_raid_pass_plus_one"
			| "short_incubator_distance_half";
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
				| "ITEM_TROY_DISK_GLACIAL"
				| "ITEM_ULTRA_BALL"
				| "ITEM_XL_RARE_CANDY";
		};
		megaResource?: {
			amount: number;
			pokemonId: "GLALIE";
		};
		neutralAvatarItemTemplate?: {
			displayTemplateId: "N_DISPLAY_n_hat_clodsiresanta";
			itemTemplateId: "N_AVATAR_n_hat_clodsiresanta";
		};
		playerAttribute?: {
			durationMins: number;
			key:
				| "december2026_season_pass_entitlement"
				| "december2026_season_pass_rank_01"
				| "december2026_season_pass_rank_02"
				| "december2026_season_pass_rank_03"
				| "december2026_season_pass_rank_04"
				| "live_ops_event_pass_2026_winter_holidays_rank_01_free"
				| "live_ops_event_pass_2026_winter_holidays_rank_01_paid"
				| "live_ops_event_pass_2026_winter_holidays_rank_20_free"
				| "live_ops_event_pass_2026_winter_holidays_rank_20_paid";
			value?: "unlocked";
		};
		pokemonEncounter?: {
			isFeaturedPokemon: boolean;
			pokemonDisplay?: {
				breadModeEnum?: "BREAD_MODE";
				costume?: "HOLIDAY_2021_NOEVOLVE" | "WINTER_2018" | "WINTER_2024";
				form:
					| "AVALUGG_HISUIAN"
					| "BEEDRILL_NORMAL"
					| "CHARCADET_NORMAL"
					| "CUBCHOO_NORMAL"
					| "DEDENNE_NORMAL"
					| "DELIBIRD_WINTER_2020"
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
					| "ROLYCOLY_NORMAL"
					| "SANDYGAST_NORMAL"
					| "SKIDDO_NORMAL"
					| "SNORUNT_NORMAL"
					| "SPHEAL_NORMAL"
					| "STANTLER_NORMAL"
					| "STARAVIA_NORMAL"
					| "STARYU_NORMAL"
					| "TADBULB_NORMAL"
					| "TANGELA_WINTER_2026_01"
					| "VANILLISH_NORMAL"
					| "VOLTORB_HISUIAN"
					| "VOLTORB_NORMAL"
					| "WOOLOO_NORMAL"
					| "WOOPER_PALDEA_WINTER_2026_01";
			};
			pokemonId:
				| "AVALUGG"
				| "BEEDRILL"
				| "CHARCADET"
				| "CUBCHOO"
				| "DEDENNE"
				| "DELIBIRD"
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
				| "ROLYCOLY"
				| "SANDYGAST"
				| "SINISTEA"
				| "SKIDDO"
				| "SNORUNT"
				| "SPHEAL"
				| "STANTLER"
				| "STARAVIA"
				| "STARYU"
				| "TADBULB"
				| "TANGELA"
				| "VANILLISH"
				| "VOLTORB"
				| "WOOLOO"
				| "WOOPER";
			statsLimitsOverride?: {
				maxPokemonLevel: number;
				minPokemonLevel: number;
			};
		};
		stardust?: number;
		type: "AVATAR_CLOTHING" | "CANDY" | "EXPERIENCE" | "ITEM" | "MEGA_RESOURCE" | "PLAYER_ATTRIBUTE" | "POKEMON_ENCOUNTER" | "STARDUST" | "XL_CANDY";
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
