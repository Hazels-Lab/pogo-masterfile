// Generated from Pokémon GO masterfile — group "eventPassSettings", 3 entries (structural types).

import type { W } from "../_utils";

export interface EventPassSettings<TemplateID extends string = string, TData extends EventPassSettingsData = EventPassSettingsData> {
	templateId: TemplateID;
	data: {
		templateId: TemplateID;
		eventPassSettings: TData & {
			eventPassDisplaySettings: {
				bonusBoxes: [
					{
						iconType: "SPAWN_UNKNOWN";
						quantity: 5;
						text: "quest_catch_pokemon_singular";
					},
					{
						iconType: "EGG";
						quantity: 40;
						text: "quest_hatch_egg_singular";
					},
					{
						iconType: "RAID";
						quantity: 100;
						text: "quest_win_raid_singular";
					},
				];
				headerIconUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff1297c70_PGO_S25_Logo_512x512.png";
				premiumRewardBannerTop: "event_pass_premium_reward_banner_top_text";
				premiumRewardsDescription: "season_pass_premium_rewards_desc_monthly_no_disclaimer";
				todayViewSection: "SEASONAL_EVENT_PASS_SECTION";
			};
			prefix: TemplateID;
		};
	};
}
export type EventPassSettingsType = W<EventPassSettings>;

export interface EventPassSettingsData {
	additionalBonusTiersLevel: number;
	eventPassDisplaySettings: {
		eventPassTitleKey:
			| "live_ops_event_pass_2026_tropical_paradise_base_track_title"
			| "season_pass_base_track_title_dec"
			| "season_pass_base_track_title_horizons_fall_2026";
		eventPassTrackUpgradeDescriptions: [
			{
				detailsLinkKey:
					| "live_ops_event_pass_2026_tropical_paradise_details_link"
					| "live_ops_event_pass_2027_synapse_winter_details_link"
					| "season_pass_details_link_december2026";
				eventDurationKey:
					| "live_ops_event_pass_2026_tropical_paradise_event_duration"
					| "live_ops_event_pass_2027_synapse_winter_event_duration"
					| "season_pass_december2026_event_duration";
				eventPassTrackToUpgradeTo: "PREMIUM";
				passTrackUpgradeHeaderDescription:
					| "live_ops_event_pass_2026_tropical_paradise_track_unlock_description"
					| "live_ops_event_pass_2027_synapse_winter_track_unlock_description"
					| "season_pass_december2026_track_upgrade_header_description";
				ranksToHighlightRewards: [number, number, number];
				trackUnlockImageUrl: "https://storage.googleapis.com/prod-public-images/ic_eventpass_deluxe.png";
				trackUnlockPlusPointsImageUrl: "https://storage.googleapis.com/prod-public-images/ic_eventpass_deluxe_plus.png";
				trackUnlockPlusPointsSkuId:
					| "pgorelease.december1_2026_deluxe_event_pass_track_unlock_plus_points"
					| "pgorelease.december2_2026_deluxe_event_pass_track_unlock_plus_points"
					| "pgorelease.month1_deluxe_event_pass_track_unlock_plus_points";
				trackUnlockSkuId:
					| "pgorelease.december1_2026_deluxe_event_pass_track_unlock"
					| "pgorelease.december2_2026_deluxe_event_pass_track_unlock"
					| "pgorelease.month1_deluxe_event_pass_track_unlock";
				upgradeDescriptionKey:
					| "live_ops_event_pass_2026_tropical_paradise_upgrade_description"
					| "live_ops_event_pass_2027_synapse_winter_upgrade_description"
					| "season_pass_december2026_upgrade_description";
			},
		];
		premiumRewardBannerBottom:
			| "event_pass_premium_reward_banner_bottom_text_bugoutbuddies2026"
			| "event_pass_premium_reward_banner_bottom_text_timed_incubator";
		premiumRewardBannerImageUrl:
			| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff1297c70_PGO_S25_Logo_512x512.png"
			| "https://pgorelease-assets.nianticstatic.com/GameDesignAssets/Incubator_green128x128.png";
		premiumRewardBannerMiddle: "item_incubator_timed_name" | "item_move_reroll_elite_special_attack_name" | "pokemon_name_0771";
		sectionDisplayPriority: number;
	};
	expirationTime: "2026-12-07T20:00:00" | "2026-12-14T20:00:00" | "2027-01-05T10:00:00";
	gracePeriodEndTime: "2026-12-09T20:00:00" | "2026-12-16T20:00:00" | "2027-01-07T10:00:00";
	maxTierLevel: number;
	pointsItemId: "ITEM_EVENT_PASS_POINT_LIVE_OPS_01" | "ITEM_EVENT_PASS_POINT_LIVE_OPS_02" | "ITEM_EVENT_PASS_POINT_MONTHLY_01";
	trackConditions: [
		{
			track: "FREE";
			trackTitleKey:
				| "live_ops_event_pass_2026_tropical_paradise_base_track_title"
				| "season_pass_base_track_title_dec"
				| "season_pass_base_track_title_horizons_fall_2026";
		},
		{
			badge: "BADGE_EVENT_0255" | "BADGE_EVENT_0262" | "BADGE_EVENT_0263";
			track: "PREMIUM";
			trackTitleKey:
				| "live_ops_event_pass_2026_tropical_paradise_deluxe_track_title"
				| "season_pass_premium_track_title_dec"
				| "season_pass_premium_track_title_horizons_fall_2026";
		},
	];
}
