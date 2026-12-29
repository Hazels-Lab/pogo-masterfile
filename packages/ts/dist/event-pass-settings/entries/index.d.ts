// Generated from Pokémon GO masterfile — group "eventPassSettings", 2 entries (variant aliases).

import type { S } from "../../_utils";
import type { EventPassSettings } from "../types";

export type EventPassSettingsDecember2026Season = S<
	EventPassSettings<
		"EVENT_PASS_DECEMBER2026_SEASON",
		{
			additionalBonusTiersLevel: 101;
			eventPassDisplaySettings: {
				eventPassTitleKey: "season_pass_base_track_title_dec";
				eventPassTrackUpgradeDescriptions: [
					{
						detailsLinkKey: "season_pass_details_link_december2026";
						eventDurationKey: "season_pass_december2026_event_duration";
						eventPassTrackToUpgradeTo: "PREMIUM";
						passTrackUpgradeHeaderDescription: "season_pass_december2026_track_upgrade_header_description";
						ranksToHighlightRewards: [20, 82, 99];
						trackUnlockImageUrl: "https://storage.googleapis.com/prod-public-images/ic_eventpass_deluxe.png";
						trackUnlockPlusPointsImageUrl: "https://storage.googleapis.com/prod-public-images/ic_eventpass_deluxe_plus.png";
						trackUnlockPlusPointsSkuId: "pgorelease.month1_deluxe_event_pass_track_unlock_plus_points";
						trackUnlockSkuId: "pgorelease.month1_deluxe_event_pass_track_unlock";
						upgradeDescriptionKey: "season_pass_december2026_upgrade_description";
					},
				];
				premiumRewardBannerBottom: "event_pass_premium_reward_banner_bottom_text_timed_incubator";
				premiumRewardBannerImageUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets/Incubator_green128x128.png";
				premiumRewardBannerMiddle: "item_incubator_timed_name";
				sectionDisplayPriority: 15;
				todayViewSection: "SEASONAL_EVENT_PASS_SECTION";
			};
			expirationTime: "2027-01-05T10:00:00";
			gracePeriodEndTime: "2027-01-07T10:00:00";
			maxTierLevel: 200;
			pointsItemId: "ITEM_EVENT_PASS_POINT_MONTHLY_01";
			trackConditions: [
				{
					track: "FREE";
					trackTitleKey: "season_pass_base_track_title_dec";
				},
				{
					badge: "BADGE_EVENT_0255";
					track: "PREMIUM";
					trackTitleKey: "season_pass_premium_track_title_dec";
				},
			];
		}
	>
>;
export type EventPassSettingsLiveOps2026WinterHolidays = S<
	EventPassSettings<
		"EVENT_PASS_LIVE_OPS_2026_WINTER_HOLIDAYS",
		{
			additionalBonusTiersLevel: 31;
			eventPassDisplaySettings: {
				eventPassTitleKey: "live_ops_event_pass_winter_holiday_base_track_title";
				eventPassTrackUpgradeDescriptions: [
					{
						detailsLinkKey: "live_ops_event_pass_2026_winter_holidays_details_link";
						eventDurationKey: "live_ops_event_pass_2026_winter_holidays_event_duration";
						eventPassTrackToUpgradeTo: "PREMIUM";
						passTrackUpgradeHeaderDescription: "live_ops_event_pass_2026_winter_holidays_track_upgrade_header_description";
						ranksToHighlightRewards: [6, 15, 30];
						trackUnlockImageUrl: "https://storage.googleapis.com/prod-public-images/ic_eventpass_deluxe.png";
						trackUnlockPlusPointsImageUrl: "https://storage.googleapis.com/prod-public-images/ic_eventpass_deluxe_plus.png";
						trackUnlockPlusPointsSkuId: "pgorelease.december3_2026_deluxe_event_pass_track_unlock_plus_points";
						trackUnlockSkuId: "pgorelease.december3_2026_deluxe_event_pass_track_unlock";
						upgradeDescriptionKey: "live_ops_event_pass_2026_winter_holidays_upgrade_description";
					},
				];
				premiumRewardBannerBottom: "live_ops_event_pass_2026_winter_holidays_premium_banner_bottom";
				premiumRewardBannerImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff1297c70_PGO_S25_Logo_512x512.png";
				premiumRewardBannerMiddle: "live_ops_event_pass_2026_winter_holidays_premium_banner_middle";
				sectionDisplayPriority: 50;
			};
			expirationTime: "2026-12-28T20:00:00";
			gracePeriodEndTime: "2026-12-30T20:00:00";
			maxTierLevel: 60;
			pointsItemId: "ITEM_EVENT_PASS_POINT_LIVE_OPS_03";
			trackConditions: [
				{
					track: "FREE";
					trackTitleKey: "live_ops_event_pass_winter_holiday_base_track_title";
				},
				{
					badge: "BADGE_EVENT_0264";
					track: "PREMIUM";
					trackTitleKey: "live_ops_event_pass_winter_holiday_deluxe_track_title";
				},
			];
		}
	>
>;

export type EventPassSettingsMasterfileEntry = EventPassSettingsDecember2026Season | EventPassSettingsLiveOps2026WinterHolidays;

export type EventPassSettingsTemplateID = EventPassSettingsMasterfileEntry["templateId"];
