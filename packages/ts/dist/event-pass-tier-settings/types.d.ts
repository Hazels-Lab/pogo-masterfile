// Generated from Pokémon GO masterfile — group "eventPassTierSettings", 640 entries (structural types).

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
			iconType: "BUDDY" | "CANDY_GENERAL" | "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID" | "TIMER";
			text:
				| "bonus_3000_raid_xp"
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "bonus_two_free_raid_passes"
				| "catch_candy_double"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "live_ops_event_pass_2026_tropical_paradise_buddy_mega_energy_five"
				| "live_ops_event_pass_2027_synapse_winter_home_transfer_energy"
				| "raid_xp_double"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName: "active_bonuses_label" | "go_pass_cumulative_bonuses_header";
	};
	bonusSettings?: {
		bonusBoxes: Array<{
			iconType: "BUDDY" | "CANDY_GENERAL" | "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID" | "TIMER";
			text:
				| "bonus_3000_raid_xp"
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "bonus_two_free_raid_passes"
				| "catch_candy_double"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "live_ops_event_pass_2026_tropical_paradise_buddy_mega_energy_five"
				| "live_ops_event_pass_2027_synapse_winter_home_transfer_energy"
				| "raid_xp_double"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName:
			| "bonus_3000_raid_xp"
			| "bonus_two_free_raid_passes"
			| "catch_candy_double"
			| "home_transporter_energy"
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
				| "BAGON"
				| "BERGMITE"
				| "CHARCADET"
				| "CHESPIN"
				| "CUBCHOO"
				| "DRATINI"
				| "ELECTABUZZ"
				| "FIDOUGH"
				| "GIBLE"
				| "GOOMY"
				| "GREAVARD"
				| "KYUREM"
				| "LAPRAS"
				| "MAGMAR"
				| "MASCHIFF"
				| "PIKACHU"
				| "PYUKUMUKU"
				| "SANDYGAST"
				| "SINISTEA"
				| "SKIDDO"
				| "SLOWPOKE"
				| "SNORLAX"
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
				| "ITEM_HYPER_POTION"
				| "ITEM_INCENSE_ORDINARY"
				| "ITEM_INCUBATOR_BASIC"
				| "ITEM_INCUBATOR_SUPER"
				| "ITEM_INCUBATOR_TIMED"
				| "ITEM_LEADER_MAP_FRAGMENT"
				| "ITEM_LUCKY_EGG"
				| "ITEM_MAX_POTION"
				| "ITEM_MAX_REVIVE"
				| "ITEM_MOVE_REROLL_ELITE_SPECIAL_ATTACK"
				| "ITEM_MOVE_REROLL_FAST_ATTACK"
				| "ITEM_MOVE_REROLL_SPECIAL_ATTACK"
				| "ITEM_MP"
				| "ITEM_NANAB_BERRY"
				| "ITEM_PAID_RAID_TICKET"
				| "ITEM_POFFIN"
				| "ITEM_POKE_BALL"
				| "ITEM_RARE_CANDY"
				| "ITEM_RAZZ_BERRY"
				| "ITEM_REVIVE"
				| "ITEM_STAR_PIECE"
				| "ITEM_TROY_DISK"
				| "ITEM_ULTRA_BALL"
				| "ITEM_XL_RARE_CANDY";
		};
		megaResource?: {
			amount: number;
			pokemonId: "SLOWBRO";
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
				| "live_ops_event_pass_2027_synapse_winter_catch_candy_multiplier_free"
				| "live_ops_event_pass_2027_synapse_winter_daily_free_raid_passes_paid"
				| "live_ops_event_pass_2027_synapse_winter_home_transfer_energy_per_hour_free"
				| "live_ops_event_pass_2027_synapse_winter_raid_xp_flat_bonus_free";
			value?: "2" | "7" | "3000" | "unlocked";
		};
		pokemonEncounter?: {
			isFeaturedPokemon: boolean;
			pokemonDisplay?: {
				breadModeEnum?: "BREAD_MODE";
				form:
					| "ABSOL_NORMAL"
					| "AVALUGG_HISUIAN"
					| "BAGON_NORMAL"
					| "BEEDRILL_NORMAL"
					| "CHARCADET_NORMAL"
					| "CHARMELEON_NORMAL"
					| "CHERUBI_NORMAL"
					| "CUBCHOO_NORMAL"
					| "ELECTABUZZ_NORMAL"
					| "FIDOUGH_NORMAL"
					| "FRILLISH_FEMALE"
					| "FRILLISH_NORMAL"
					| "GIBLE_NORMAL"
					| "GLALIE_NORMAL"
					| "GOOMY_NORMAL"
					| "GREAVARD_NORMAL"
					| "INCINEROAR_NORMAL"
					| "KYUREM_NORMAL"
					| "LAPRAS_NORMAL"
					| "LITTEN_NORMAL"
					| "LOMBRE_NORMAL"
					| "LOTAD_NORMAL"
					| "MAGMAR_NORMAL"
					| "MASCHIFF_NORMAL"
					| "PIKACHU_NORMAL"
					| "POPPLIO_NORMAL"
					| "PYUKUMUKU_NORMAL"
					| "QUILLADIN_NORMAL"
					| "ROWLET_NORMAL"
					| "SANDYGAST_NORMAL"
					| "SHELLDER_NORMAL"
					| "SKIDDO_NORMAL"
					| "SLAKOTH_NORMAL"
					| "SLOWBRO_NORMAL"
					| "SLOWKING_NORMAL"
					| "SNORLAX_NORMAL"
					| "SNORUNT_NORMAL"
					| "STARAVIA_NORMAL"
					| "STARLY_NORMAL"
					| "STARYU_NORMAL"
					| "TADBULB_NORMAL"
					| "VANILLISH_NORMAL"
					| "VOLTORB_HISUIAN"
					| "VOLTORB_NORMAL"
					| "WIMPOD_NORMAL";
			};
			pokemonId:
				| "ABSOL"
				| "AVALUGG"
				| "BAGON"
				| "BEEDRILL"
				| "CHARCADET"
				| "CHARMELEON"
				| "CHERUBI"
				| "CUBCHOO"
				| "DRAGONAIR"
				| "ELECTABUZZ"
				| "FIDOUGH"
				| "FRILLISH"
				| "GIBLE"
				| "GLALIE"
				| "GOOMY"
				| "GREAVARD"
				| "INCINEROAR"
				| "KYUREM"
				| "LAPRAS"
				| "LITTEN"
				| "LOMBRE"
				| "LOTAD"
				| "MAGMAR"
				| "MASCHIFF"
				| "PIKACHU"
				| "POPPLIO"
				| "PYUKUMUKU"
				| "QUILLADIN"
				| "ROWLET"
				| "SANDYGAST"
				| "SHELLDER"
				| "SINISTEA"
				| "SKIDDO"
				| "SLAKOTH"
				| "SLOWBRO"
				| "SLOWKING"
				| "SNORLAX"
				| "SNORUNT"
				| "STARAVIA"
				| "STARLY"
				| "STARYU"
				| "TADBULB"
				| "VANILLISH"
				| "VOLTORB"
				| "WIMPOD";
			statsLimitsOverride?: {
				maxPokemonLevel: number;
				minPokemonLevel: number;
			};
		};
		stardust?: number;
		type: "CANDY" | "EXPERIENCE" | "ITEM" | "MEGA_RESOURCE" | "PLAYER_ATTRIBUTE" | "POKEMON_ENCOUNTER" | "STARDUST" | "XL_CANDY";
		xlCandy?: {
			amount: number;
			pokemonId:
				| "CHERUBI"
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
