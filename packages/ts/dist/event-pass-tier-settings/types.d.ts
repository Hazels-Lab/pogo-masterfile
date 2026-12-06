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
			iconType: "BUDDY" | "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID";
			text:
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "live_ops_event_pass_2026_tropical_paradise_buddy_mega_energy_five"
				| "raid_xp_double"
				| "season_pass_bonus_hatch_xp_stardust";
		}>;
		eventName: "active_bonuses_label" | "go_pass_cumulative_bonuses_header";
	};
	bonusSettings?: {
		bonusBoxes: Array<{
			iconType: "BUDDY" | "EGG_INCUBATOR" | "FRIENDSHIP" | "GIFT" | "INCENSE" | "RAID";
			text:
				| "bonus_friendship_levelup_1.5x"
				| "bonus_friendship_raid_double"
				| "dai_duration_double"
				| "gift_open_more_daily"
				| "gift_send_more_daily"
				| "gift_storage_more"
				| "live_ops_event_pass_2026_tropical_paradise_buddy_mega_energy_five"
				| "raid_xp_double"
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
				| "live_ops_event_pass_2026_tropical_paradise_rank_02_free";
			value?: "unlocked";
		};
		pokemonEncounter?: {
			isFeaturedPokemon: boolean;
			pokemonDisplay?: {
				breadModeEnum?: "BREAD_MODE";
				form:
					| "AVALUGG_HISUIAN"
					| "BEEDRILL_NORMAL"
					| "CHARCADET_NORMAL"
					| "CHERUBI_NORMAL"
					| "CUBCHOO_NORMAL"
					| "ELECTABUZZ_NORMAL"
					| "FIDOUGH_NORMAL"
					| "FRILLISH_FEMALE"
					| "FRILLISH_NORMAL"
					| "GLALIE_NORMAL"
					| "GOOMY_NORMAL"
					| "GREAVARD_NORMAL"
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
				| "CHERUBI"
				| "CUBCHOO"
				| "DRAGONAIR"
				| "ELECTABUZZ"
				| "FIDOUGH"
				| "FRILLISH"
				| "GLALIE"
				| "GOOMY"
				| "GREAVARD"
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
