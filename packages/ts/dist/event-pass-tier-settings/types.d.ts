// Generated from Pokémon GO masterfile — group "eventPassTierSettings", 1040 entries (structural types).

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
			iconType: "BUDDY" | "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID" | "STARDUST" | "TRADE";
			text:
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "catch_stardust_double"
				| "catch_stardust_triple"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "live_ops_event_pass_2026_tropical_paradise_buddy_mega_energy_five"
				| "lucky_friend_increase"
				| "lucky_trade_increase"
				| "raid_xp_double"
				| "season_pass_bonus_hatch_xp_stardust"
				| "trade_extra_candy"
				| "trade_guaranteed_candyxl";
		}>;
		eventName: "active_bonuses_label" | "go_pass_cumulative_bonuses_header";
	};
	bonusSettings?: {
		bonusBoxes: Array<{
			iconType: "BUDDY" | "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID" | "STARDUST" | "TRADE";
			text:
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "catch_stardust_double"
				| "catch_stardust_triple"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "live_ops_event_pass_2026_tropical_paradise_buddy_mega_energy_five"
				| "lucky_friend_increase"
				| "lucky_trade_increase"
				| "raid_xp_double"
				| "season_pass_bonus_hatch_xp_stardust"
				| "trade_extra_candy"
				| "trade_guaranteed_candyxl";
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
				| "ABSOL"
				| "BERGMITE"
				| "CHARCADET"
				| "CHESPIN"
				| "COMBEE"
				| "CUBCHOO"
				| "DHELMISE"
				| "DIGLETT"
				| "DRATINI"
				| "DURALUDON"
				| "ELECTABUZZ"
				| "FALINKS"
				| "FIDOUGH"
				| "FLITTLE"
				| "GIBLE"
				| "GOOMY"
				| "GREAVARD"
				| "GROUDON"
				| "IMPIDIMP"
				| "KLINK"
				| "KYUREM"
				| "LAPRAS"
				| "MAGMAR"
				| "MASCHIFF"
				| "MILTANK"
				| "NICKIT"
				| "PHANPY"
				| "PIKACHU"
				| "POLTCHAGEIST"
				| "PYUKUMUKU"
				| "ROOKIDEE"
				| "SANDSHREW"
				| "SANDYGAST"
				| "SINISTEA"
				| "SKIDDO"
				| "SLAKOTH"
				| "SLOWPOKE"
				| "SLUGMA"
				| "SNORLAX"
				| "SNORUNT"
				| "STARLY"
				| "STARYU"
				| "SWABLU"
				| "TADBULB"
				| "TINKATINK"
				| "TURTONATOR"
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
		megaResource?: {
			amount: number;
			pokemonId: "BEEDRILL" | "HOUNDOOM" | "MANECTRIC" | "SABLEYE" | "SLOWBRO";
		};
		neutralAvatarItemTemplate?: {
			displayTemplateId: "N_DISPLAY_n_pose_starballoon";
			itemTemplateId: "N_AVATAR_n_pose_starballoon";
		};
		playerAttribute?: {
			durationMins: number;
			key:
				| "december2026_season_pass_entitlement"
				| "december2026_season_pass_rank_01"
				| "december2026_season_pass_rank_02"
				| "december2026_season_pass_rank_03"
				| "december2026_season_pass_rank_04"
				| "live_ops_event_pass_2026_tropical_paradise_rank_01_free"
				| "live_ops_event_pass_2026_tropical_paradise_rank_02_free"
				| "november2026_season_pass_entitlement"
				| "november2026_season_pass_rank_01"
				| "november2026_season_pass_rank_02"
				| "november2026_season_pass_rank_03"
				| "november2026_season_pass_rank_04"
				| "twilight_trails_finale_event_pass_entitlement"
				| "twilight_trails_finale_event_pass_milestone_1"
				| "twilight_trails_finale_event_pass_milestone_3"
				| "twilight_trails_finale_event_pass_milestone_3_paid";
			value?: "unlocked";
		};
		pokecoin?: number;
		pokemonEncounter?: {
			isFeaturedPokemon: boolean;
			pokemonDisplay?: {
				breadModeEnum?: "BREAD_MODE";
				costume?: "FALL_2022_NOEVOLVE" | "HALLOWEEN_2021_NOEVOLVE" | "SPRING_2024";
				form: string;
			};
			pokemonId: string;
			statsLimitsOverride?: {
				maxPokemonLevel: number;
				minPokemonLevel: number;
			};
		};
		stardust?: number;
		type:
			| "AVATAR_CLOTHING"
			| "CANDY"
			| "EXPERIENCE"
			| "ITEM"
			| "MEGA_RESOURCE"
			| "PLAYER_ATTRIBUTE"
			| "POKECOIN"
			| "POKEMON_ENCOUNTER"
			| "STARDUST"
			| "XL_CANDY";
		xlCandy?: {
			amount: number;
			pokemonId:
				| "CHERUBI"
				| "CHESPIN"
				| "COMBEE"
				| "CUBCHOO"
				| "DIGLETT"
				| "DRATINI"
				| "ELECTABUZZ"
				| "FALINKS"
				| "FIDOUGH"
				| "GIBLE"
				| "GOOMY"
				| "GREAVARD"
				| "GROUDON"
				| "KLINK"
				| "KYUREM"
				| "LAPRAS"
				| "MAGMAR"
				| "MASCHIFF"
				| "MILTANK"
				| "NICKIT"
				| "PHANPY"
				| "PIKACHU"
				| "ROOKIDEE"
				| "SANDSHREW"
				| "SANDYGAST"
				| "SINISTEA"
				| "SLAKOTH"
				| "SLUGMA"
				| "SNORUNT"
				| "STARLY"
				| "STARYU"
				| "SWABLU"
				| "TADBULB"
				| "TINKATINK"
				| "VANILLITE"
				| "VOLTORB"
				| "WEEDLE";
		};
	}>;
	track: "FREE" | "PREMIUM";
}
