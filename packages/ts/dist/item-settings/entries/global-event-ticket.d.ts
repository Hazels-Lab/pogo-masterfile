// Generated from Pokémon GO masterfile — group "itemSettings", split "global-event-ticket", 70 entries.

import type { S } from "../../_utils";
import type { ItemSettings } from "../types";

export type ItemSettingsItemBattlePassTicket = S<
	ItemSettings<
		"ITEM_BATTLE_PASS_TICKET",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1797422400000";
				clientEventStartTimeUtcMs: "1796112000000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F58392656_PGO_MCS_S25_GBL_v1-1024x576.jpg";
				eventEndTime: "2026-12-16T12:00:00";
				eventStartTime: "2026-12-01T08:00:00";
				itemBagDescriptionKey: "item_battle_pass_ticket_desc";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicket02 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_02",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_02_details_CATCH_MASTERY_ORICORIO";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F20260113_pgo_s22_oricorio_1024x576_nologo.jpg";
				clientEventEndTimeUtcMs: "1770494400000";
				clientEventStartTimeUtcMs: "1770458400000";
				detailsLinkKey: "details_link_key_ORICORIO_MASTERY_FEB2026";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F20260113_pgo_s22_oricorio_1024x576_nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CATCH_MASTERY_ORICORIO";
				eventEndTime: "2026-02-07T20:00:00";
				eventStartTime: "2026-02-07T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_02_TO_GIFT";
				iconRewards: [
					{
						exp: 12000;
						type: "EXPERIENCE";
					},
					{
						stardust: 3000;
						type: "STARDUST";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_02_desc_CATCH_MASTERY_ORICORIO";
				textRewardsKey: "text_rewards_key_CATCH_MASTERY_ORICORIO";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket2.CATCH_MASTERY_ORICORIO";
		}
	>
>;
export type ItemSettingsItemEventTicket02ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_02_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_02_details_CATCH_MASTERY_ORICORIO";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1770494400000";
				clientEventStartTimeUtcMs: "1770458400000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F20260113_pgo_s22_oricorio_1024x576_nologo.jpg";
				eventEndTime: "2026-02-07T20:00:00";
				eventStartTime: "2026-02-07T10:00:00";
				itemBagDescriptionKey: "item_event_ticket_02_desc_CATCH_MASTERY_ORICORIO";
				ticketItem: "ITEM_EVENT_TICKET_02";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket2.CATCH_MASTERY_ORICORIO";
		}
	>
>;
export type ItemSettingsItemEventTicket03 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_03",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CDC_Deino26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-deino-community-day-classic-2026-nologo.jpg";
				clientEventEndTimeUtcMs: "1778950800000";
				clientEventStartTimeUtcMs: "1778940000000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-deino-community-day-classic-2026-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CDC_Deino26";
				eventEndTime: "2026-05-16T17:00:00";
				eventStartTime: "2026-05-16T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_03_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "HYDREIGON_NORMAL";
							};
							pokemonId: "HYDREIGON";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_LUCKY_EGG";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CDC_Deino26";
				textRewardsKey: "text_rewards_key_CDC_Deino26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CDC_Deino26_title";
		}
	>
>;
export type ItemSettingsItemEventTicket03ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_03_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CDC_Deino26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1778950800000";
				clientEventStartTimeUtcMs: "1778940000000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-deino-community-day-classic-2026-nologo.jpg";
				eventEndTime: "2026-05-16T17:00:00";
				eventStartTime: "2026-05-16T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CDC_Deino26";
				ticketItem: "ITEM_EVENT_TICKET_03";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CDC_Deino26_title";
		}
	>
>;
export type ItemSettingsItemEventTicket04 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_04",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_WaterRRD26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-replay-water-research-day-2026-nologo.jpg";
				clientEventEndTimeUtcMs: "1774112400000";
				clientEventStartTimeUtcMs: "1774101600000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-replay-water-research-day-2026-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_WaterRRD26";
				eventEndTime: "2026-03-21T17:00:00";
				eventStartTime: "2026-03-21T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_04_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "FEEBAS_NORMAL";
							};
							pokemonId: "FEEBAS";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "LOTAD_NORMAL";
							};
							pokemonId: "LOTAD";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "CLAMPERL_NORMAL";
							};
							pokemonId: "CLAMPERL";
						};
						type: "POKEMON_ENCOUNTER";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_WaterRRD26";
				textRewardsKey: "text_rewards_key_WaterRRD26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.2_WaterRRD26_title";
		}
	>
>;
export type ItemSettingsItemEventTicket04ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_04_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_WaterRRD26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1774112400000";
				clientEventStartTimeUtcMs: "1774101600000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-replay-water-research-day-2026-nologo.jpg";
				eventEndTime: "2026-03-21T17:00:00";
				eventStartTime: "2026-03-21T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_WaterRRD26";
				ticketItem: "ITEM_EVENT_TICKET_04";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicket05 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_05",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaFalinksRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Mega_Falinks_Raid_Day_v3-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1779555600000";
				clientEventStartTimeUtcMs: "1779544800000";
				detailsLinkKey: "details_link_key_mega_falinks_raid_day";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Mega_Falinks_Raid_Day_v3-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaFalinksRaidDay";
				eventEndTime: "2026-05-23T17:00:00";
				eventStartTime: "2026-05-23T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_05_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_desc_MegaFalinksRaidDay";
				textRewardsKey: "text_rewards_key_MegaFalinksRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaFalinksRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicket05ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_05_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaFalinksRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Mega_Falinks_Raid_Day_v3-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1779555600000";
				clientEventStartTimeUtcMs: "1779544800000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Mega_Falinks_Raid_Day_v3-1024x576-nologo.jpg";
				eventEndTime: "2026-05-23T17:00:00";
				eventStartTime: "2026-05-23T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_gray_desc_MegaFalinksRaidDay";
				ticketItem: "ITEM_EVENT_TICKET_05";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaFalinksRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicket06 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_06",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_06_desc_REPLAY_GO_BIGGER";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-gmax-kanto-max-battle-day-2026-nologo.jpg";
				clientEventEndTimeUtcMs: "1777136400000";
				clientEventStartTimeUtcMs: "1777125600000";
				detailsLinkKey: "details_link_key_REPLAY_GO_BIGGER_MAX_BATTLE";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-gmax-kanto-max-battle-day-2026-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_REPLAY_GO_BIGGER";
				eventEndTime: "2026-04-25T17:00:00";
				eventStartTime: "2026-04-25T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_06_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MAX_BOOST";
						};
						type: "ITEM";
					},
					{
						exp: 25000;
						type: "EXPERIENCE";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_06_details_REPLAY_GO_BIGGER";
				textRewardsKey: "text_rewards_key_REPLAY_GO_BIGGER";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.6.REPLAY_GO_BIGGER";
		}
	>
>;
export type ItemSettingsItemEventTicket06ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_06_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_06_desc_REPLAY_GO_BIGGER";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1777136400000";
				clientEventStartTimeUtcMs: "1777125600000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-gmax-kanto-max-battle-day-2026-nologo.jpg";
				eventEndTime: "2026-04-25T17:00:00";
				eventStartTime: "2026-04-25T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_06_details_REPLAY_GO_BIGGER";
				ticketItem: "ITEM_EVENT_TICKET_06";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.6.REPLAY_GO_BIGGER";
		}
	>
>;
export type ItemSettingsItemEventTicket07 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_07",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_07_desc_masterball25";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/masterball-keyart.png";
				clientEventEndTimeUtcMs: "1771790400000";
				clientEventStartTimeUtcMs: "1764669600000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO_MCS_MasterBall_KeyArt_TK_GP_V2_S14_1024x512_nologo.jpg";
				eventEndTime: "2026-02-22T20:00:00";
				eventStartTime: "2025-12-02T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_07_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MASTER_BALL";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_07_desc_masterball25";
				textRewardsKey: "text_rewards_key_masterball25";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.7_masterball25_title";
		}
	>
>;
export type ItemSettingsItemEventTicket07ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_07_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_07_details_masterball25";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1771790400000";
				clientEventStartTimeUtcMs: "1764669600000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO_MCS_MasterBall_KeyArt_TK_GP_V2_S14_1024x512_nologo.jpg";
				eventEndTime: "2026-02-22T20:00:00";
				eventStartTime: "2025-12-02T10:00:00";
				itemBagDescriptionKey: "item_event_ticket_07_details_masterball25";
				ticketItem: "ITEM_EVENT_TICKET_07";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicket08 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_08",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_FinalJustice2025";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Shiny_Keldeo_KeyArt_v1-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1764532800000";
				clientEventStartTimeUtcMs: "1764064800000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Shiny_Keldeo_KeyArt_v1-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_FinalJustice2025";
				eventEndTime: "2025-11-30T20:00:00";
				eventStartTime: "2025-11-25T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_08_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "KELDEO_ORDINARY";
								shiny: true;
							};
							pokemonId: "KELDEO";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						candy: {
							amount: 30;
							pokemonId: "KELDEO";
						};
						type: "CANDY";
					},
					{
						neutralAvatarItemTemplate: {
							displayTemplateId: "N_DISPLAY_n_shirt_shinykeldeoshirt_0";
						};
						type: "AVATAR_CLOTHING";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_desc_FinalJustice2025";
				textRewardsKey: "text_rewards_key_FinalJustice2025";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicket08ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_08_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_FinalJustice2025";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1764532800000";
				clientEventStartTimeUtcMs: "1764064800000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Shiny_Keldeo_KeyArt_v1-1024x576-nologo.jpg";
				eventEndTime: "2025-11-30T20:00:00";
				eventStartTime: "2025-11-25T10:00:00";
				itemBagDescriptionKey: "item_event_ticket_gray_desc_FinalJustice2025";
				ticketItem: "ITEM_EVENT_TICKET_08";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicket09 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_09",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "ITEM_EVENT_TICKET_09_desc_fashionRaidDay26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-fashion-raid-day-2026-nologo.jpg";
				clientEventEndTimeUtcMs: "1775322000000";
				clientEventStartTimeUtcMs: "1775311200000";
				detailsLinkKey: "details_link_key_fashion_raid_day";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-fashion-raid-day-2026-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_fashionRaidDay_s22";
				eventEndTime: "2026-04-04T17:00:00";
				eventStartTime: "2026-04-04T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_09_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "ITEM_EVENT_TICKET_09_desc_fashionRaidDay26";
				textRewardsKey: "text_rewards_key_fashionRaidDay26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.9_fashionRaidDay26_title";
		}
	>
>;
export type ItemSettingsItemEventTicket09ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_09_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "ITEM_EVENT_TICKET_09_details_fashionRaidDay26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1775322000000";
				clientEventStartTimeUtcMs: "1775311200000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-fashion-raid-day-2026-nologo.jpg";
				eventEndTime: "2026-04-04T17:00:00";
				eventStartTime: "2026-04-04T14:00:00";
				itemBagDescriptionKey: "ITEM_EVENT_TICKET_09_details_fashionRaidDay26";
				ticketItem: "ITEM_EVENT_TICKET_09";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.9_fashionRaidDay26_title";
		}
	>
>;
export type ItemSettingsItemEventTicket10 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_10",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_global_event_ticket_details_GOTour2026";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fgo_tour_kalos_1024x512_logoless.jpg";
				clientEventEndTimeUtcMs: "1772409599000";
				clientEventStartTimeUtcMs: "1772236800000";
				detailsLinkKey: "item_global_event_ticket_details_GOTour2026";
				displayV2Enabled: true;
				eventBadge: "BADGE_GO_TOUR_2026_GLOBAL";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fgo_tour_kalos_1024x512.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_GOTour2026";
				eventEndTime: "2026-03-01T23:59:59";
				eventStartTime: "2026-02-28T00:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_10_TO_GIFT";
				grantBadgeBeforeEventStartMs: "1769904000000";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "DIANCIE_NORMAL";
								shiny: true;
							};
							pokemonId: "DIANCIE";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "LATIAS_NORMAL";
							};
							pokemonId: "LATIAS";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "LATIOS_NORMAL";
							};
							pokemonId: "LATIOS";
						};
						type: "POKEMON_ENCOUNTER";
					},
				];
				itemBagDescriptionKey: "item_global_event_ticket_details_GOTour2026";
				textRewardsKey: "text_rewards_key_GOTour2026";
				titleImageUrl: "https://storage.googleapis.com/prod-public-images/gotourlogo_1914247967.png";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "GOTour_2026_ticket_title";
		}
	>
>;
export type ItemSettingsItemEventTicket10ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_10_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_global_event_ticket_details_GOTour2026";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1772409599000";
				clientEventStartTimeUtcMs: "1772236800000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fgo_tour_kalos_1024x512.jpg";
				eventEndTime: "2026-03-01T23:59:59";
				eventStartTime: "2026-02-28T00:00:00";
				itemBagDescriptionKey: "item_global_event_ticket_details_GOTour2026";
				ticketItem: "ITEM_EVENT_TICKET_10";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "GOTour_2026_ticket_title";
		}
	>
>;
export type ItemSettingsItemEventTicketGray = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_GRAY",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_06_desc_ENTEI_SHADOW_RAID_DAY";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/1054x512.jpg";
				clientEventEndTimeUtcMs: "1777741200000";
				clientEventStartTimeUtcMs: "1777730400000";
				detailsLinkKey: "details_link_key_ENTEI_SHADOW_RAID_DAY";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-entei-shadow-raid-day-2026-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_ENTEI_SHADOW_RAID_DAY";
				eventEndTime: "2026-05-02T17:00:00";
				eventStartTime: "2026-05-02T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_GRAY_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						stardust: 2;
						type: "STARDUST";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_details_ENTEI_SHADOW_RAID_DAY";
				textRewardsKey: "text_rewards_key_ENTEI_SHADOW_RAID_DAY";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.5.ENTEI_SHADOW_RAID_DAY";
		}
	>
>;
export type ItemSettingsItemEventTicketGrayToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_GRAY_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_06_desc_ENTEI_SHADOW_RAID_DAY";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/1054x512.jpg";
				clientEventEndTimeUtcMs: "1777741200000";
				clientEventStartTimeUtcMs: "1777730400000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-entei-shadow-raid-day-2026-nologo.jpg";
				eventEndTime: "2026-05-02T17:00:00";
				eventStartTime: "2026-05-02T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_gray_details_ENTEI_SHADOW_RAID_DAY";
				ticketItem: "ITEM_EVENT_TICKET_GRAY";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.5.ENTEI_SHADOW_RAID_DAY";
		}
	>
>;
export type ItemSettingsItemEventTicketPink = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_PINK",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_desc_PawPrint_20250620";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-yampers-paw-prints-ticket-nologo-2025.jpg";
				clientEventEndTimeUtcMs: "1750636799000";
				clientEventStartTimeUtcMs: "1750377600000";
				detailsLinkKey: "item_event_ticket_evergreen_details_PawPrint_20250620";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-yampers-paw-prints-ticket-nologo-2025.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_PawPrint_20250620";
				eventEndTime: "2025-06-22T23:59:59";
				eventStartTime: "2025-06-20T00:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_PINK_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonId: "YAMPER";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "ROCKRUFF_NORMAL";
							};
							pokemonId: "ROCKRUFF";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 4;
							item: "ITEM_INCENSE_ORDINARY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_evergreen_details_PawPrint_20250620";
				textRewardsKey: "text_rewards_key_PawPrint_20250620";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicketPinkToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_PINK_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_desc_PawPrint_20250620";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1750636799000";
				clientEventStartTimeUtcMs: "1750377600000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-yampers-paw-prints-ticket-nologo-2025.jpg";
				eventEndTime: "2025-06-22T23:59:59";
				eventStartTime: "2025-06-20T00:00:00";
				itemBagDescriptionKey: "item_event_ticket_evergreen_details_PawPrint_20250620";
				ticketItem: "ITEM_EVENT_TICKET_PINK";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202601 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_01",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Frigibax26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO_MCS_CD_KeyArt_Frigibax_v1-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1781974800000";
				clientEventStartTimeUtcMs: "1781964000000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO_MCS_CD_KeyArt_Frigibax_v1-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CD_Frigibax26";
				eventEndTime: "2026-06-20T17:00:00";
				eventStartTime: "2026-06-20T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_01_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "BAXCALIBUR_NORMAL";
							};
							pokemonId: "BAXCALIBUR";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_STAR_PIECE";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Frigibax26";
				textRewardsKey: "text_rewards_key_CD_Frigibax26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Frigibax26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202601ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_01_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Frigibax26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1781974800000";
				clientEventStartTimeUtcMs: "1781964000000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO_MCS_CD_KeyArt_Frigibax_v1-1024x576-nologo.jpg";
				eventEndTime: "2026-06-20T17:00:00";
				eventStartTime: "2026-06-20T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Frigibax26";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_01";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Frigibax26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202602 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_02",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Sobble26";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/pink-ticket-generic1024x512.jpg";
				clientEventEndTimeUtcMs: "1783184400000";
				clientEventStartTimeUtcMs: "1783173600000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://storage.googleapis.com/prod-public-images/1024x512.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CD_Sobble26";
				eventEndTime: "2026-07-04T17:00:00";
				eventStartTime: "2026-07-04T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_02_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "INTELEON_NORMAL";
							};
							pokemonId: "INTELEON";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_INCUBATOR_BASIC";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Sobble26";
				textRewardsKey: "text_rewards_key_CD_Sobble26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Sobble26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202602ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_02_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Sobble26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1783184400000";
				clientEventStartTimeUtcMs: "1783173600000";
				eventBannerUrl: "https://storage.googleapis.com/prod-public-images/1024x512.jpg";
				eventEndTime: "2026-07-04T17:00:00";
				eventStartTime: "2026-07-04T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Sobble26";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_02";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Sobble26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202603 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_03",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaSkarmoryRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F9398cb22_PGO-MCS_Skarmory_Super_Mega_Raid_Day_v4-1024x576.jpg";
				clientEventEndTimeUtcMs: "1782579600000";
				clientEventStartTimeUtcMs: "1782568800000";
				detailsLinkKey: "details_link_key_mega_skarmory_raid_day";
				displayV2Enabled: true;
				eventBannerUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F9398cb22_PGO-MCS_Skarmory_Super_Mega_Raid_Day_v4-1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaSkarmoryRaidDay";
				eventEndTime: "2026-06-27T17:00:00";
				eventStartTime: "2026-06-27T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_03_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_details_MegaSkarmoryRaidDay";
				textRewardsKey: "text_rewards_key_MegaSkarmoryRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaSkarmoryRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202604 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_04",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaRaichuRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F97c2eaee_PGO-MCS_Raichu_Super_Mega_Raid_Day_v3-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1784394000000";
				clientEventStartTimeUtcMs: "1784383200000";
				detailsLinkKey: "details_link_key_MegaRaichuRaidDay";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F97c2eaee_PGO-MCS_Raichu_Super_Mega_Raid_Day_v3-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaRaichuRaidDay";
				eventEndTime: "2026-07-18T17:00:00";
				eventStartTime: "2026-07-18T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_04_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_details_MegaRaichuRaidDay";
				textRewardsKey: "text_rewards_key_RaichuRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaRaichuRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202604ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_04_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaRaichuRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F97c2eaee_PGO-MCS_Raichu_Super_Mega_Raid_Day_v3-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1784394000000";
				clientEventStartTimeUtcMs: "1784383200000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F97c2eaee_PGO-MCS_Raichu_Super_Mega_Raid_Day_v3-1024x576-nologo.jpg";
				eventEndTime: "2026-07-18T17:00:00";
				eventStartTime: "2026-07-18T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_gray_desc_MegaRaichuRaidDay";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_04";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaRaichuRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202606 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_06",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_shayminmasterworkrerun";
			globalEventTicket: {
				backgroundImageUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2Fe2400534_20260511_pgo_s23_ShinyShaymin_1024x576_nologo.jpg";
				clientEventEndTimeUtcMs: "1785182400000";
				clientEventStartTimeUtcMs: "1784628000000";
				conflictStoryQuestIds: ["RERUN_MASTERWORK_SHINY_SHAYMIN_SET_0_HEADER", "MASTERWORK_SHINY_SHAYMIN_SET_0_HEADER"];
				detailsLinkKey: "details_link_key_shayminmasterworkrerun";
				displayV2Enabled: true;
				eventBannerUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2Fe2400534_20260511_pgo_s23_ShinyShaymin_1024x576_nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_shayminmasterworkrerun";
				eventEndTime: "2026-07-27T20:00:00";
				eventStartTime: "2026-07-21T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_06_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "SHAYMIN_LAND";
								shiny: true;
							};
							pokemonId: "SHAYMIN";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						candy: {
							amount: 30;
							pokemonId: "SHAYMIN";
						};
						type: "CANDY";
					},
					{
						item: {
							amount: 3;
							item: "ITEM_LEADER_MAP";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_details_shayminmasterworkrerun";
				textRewardsKey: "text_rewards_key_shayminmasterworkrerun";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_shayminmasterworkrerun";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202607 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_07",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_MegaRayquaza26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F0ba8ff0a_20260508_pgo_s23_megarayquaza_1024x576_nologo.jpg";
				clientEventEndTimeUtcMs: "1785096000000";
				clientEventStartTimeUtcMs: "1784973600000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F0ba8ff0a_20260508_pgo_s23_megarayquaza_1024x576_nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaRayquaza26";
				eventEndTime: "2026-07-26T20:00:00";
				eventStartTime: "2026-07-25T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_07_TO_GIFT";
				iconRewards: [
					{
						item: {
							item: "ITEM_MOVE_REROLL_OTHER_SPECIAL_ATTACK_A";
						};
						type: "ITEM";
					},
					{
						pokemonEncounter: {
							pokemonId: "RAYQUAZA";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						stardust: 3840;
						type: "STARDUST";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_MegaRayquaza26";
				textRewardsKey: "text_rewards_key_MegaRayquaza26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.2_MegaRayquaza_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202607ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_07_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_MegaRayquaza26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F0ba8ff0a_20260508_pgo_s23_megarayquaza_1024x576_nologo.jpg";
				clientEventEndTimeUtcMs: "1785096000000";
				clientEventStartTimeUtcMs: "1784973600000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F0ba8ff0a_20260508_pgo_s23_megarayquaza_1024x576_nologo.jpg";
				eventEndTime: "2026-07-26T20:00:00";
				eventStartTime: "2026-07-25T10:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_details_MegaRayquaza26";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_07";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.2_MegaRayquaza_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202608 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_08",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "ITEM_EVENT_TICKET_05_details_gmaxRillaboom26";
			globalEventTicket: {
				backgroundImageUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F871eef71_PGO-MCS_GMAX_Rillaboom_Max_Battle_Day_v1-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1785603600000";
				clientEventStartTimeUtcMs: "1785592800000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F871eef71_PGO-MCS_GMAX_Rillaboom_Max_Battle_Day_v1-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_gmaxRillaboom26";
				eventEndTime: "2026-08-01T17:00:00";
				eventStartTime: "2026-08-01T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_08_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MAX_BOOST";
						};
						type: "ITEM";
					},
					{
						exp: 25000;
						type: "EXPERIENCE";
					},
					{
						item: {
							amount: 6400;
							item: "ITEM_MP";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "ITEM_EVENT_TICKET_05_desc_gmaxRillaboom26";
				textRewardsKey: "text_rewards_key_gmaxRillaboom26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.4_gmaxRillaboom26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202608ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_08_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "ITEM_EVENT_TICKET_05_details_gmaxRillaboom26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1785603600000";
				clientEventStartTimeUtcMs: "1785592800000";
				eventBannerUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F871eef71_PGO-MCS_GMAX_Rillaboom_Max_Battle_Day_v1-1024x576-nologo.jpg";
				eventEndTime: "2026-08-01T17:00:00";
				eventStartTime: "2026-08-01T14:00:00";
				itemBagDescriptionKey: "ITEM_EVENT_TICKET_05_desc_gmaxRillaboom26";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_08";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202609 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_09",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_desc_10THPARTY0726";
			globalEventTicket: {
				backgroundImageUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F3b085206_PGO-MCS_10th_Anniversary_Celebration_TICKET_v2-1024x576.jpg";
				clientEventEndTimeUtcMs: "1783368000000";
				clientEventStartTimeUtcMs: "1783159200000";
				detailsLinkKey: "details_link_key_10th_anniversary";
				displayV2Enabled: true;
				eventBannerUrl: "https://pgorelease-assets.nianticstatic.com/GameDesignAssets%2F3b085206_PGO-MCS_10th_Anniversary_Celebration_TICKET_v2-1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_10THPARTY0726";
				eventEndTime: "2026-07-06T20:00:00";
				eventStartTime: "2026-07-04T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_09_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "GIMMIGHOUL_COIN_A2_2026";
							};
							pokemonId: "GIMMIGHOUL";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_PAID_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_INCUBATOR_SUPER";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_evergreen_desc_10THPARTY0726";
				textRewardsKey: "text_rewards_key_10THPARTY0726";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.1_10THPARTY0726_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202610 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_10",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Nickit26";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/pink-ticket-generic1024x512.jpg";
				clientEventEndTimeUtcMs: "1786899600000";
				clientEventStartTimeUtcMs: "1786888800000";
				detailsLinkKey: "nickit_website_link";
				displayV2Enabled: true;
				eventBannerUrl: "https://storage.googleapis.com/prod-public-images/1024x512.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CD_Nickit26";
				eventEndTime: "2026-08-16T17:00:00";
				eventStartTime: "2026-08-16T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_10_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "THIEVUL_NORMAL";
							};
							pokemonId: "THIEVUL";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_STAR_PIECE";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Nickit26";
				textRewardsKey: "text_rewards_key_CD_Nickit26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Nickit26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202610ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_10_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Nickit26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1786899600000";
				clientEventStartTimeUtcMs: "1786888800000";
				eventBannerUrl: "https://storage.googleapis.com/prod-public-images/1024x512.jpg";
				eventEndTime: "2026-08-16T17:00:00";
				eventStartTime: "2026-08-16T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Nickit26";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_10";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Nickit26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202612 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_12",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_desc_MegaStarmieRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F4988f5ae_PGO-MCS_Mega_Starmie_Mega_Raid_Day_v1-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1787418000000";
				clientEventStartTimeUtcMs: "1787396400000";
				detailsLinkKey: "details_link_key_MegaStarmieRaidDay";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F4988f5ae_PGO-MCS_Mega_Starmie_Mega_Raid_Day_v1-1024x576-nologo.jpg";
				eventEndTime: "2026-08-22T17:00:00";
				eventStartTime: "2026-08-22T11:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S23_2026_12_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_details_MegaStarmieRaidDay";
				textRewardsKey: "text_rewards_key_StarmieRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaStarmieRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS23202612ToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S23_2026_12_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_desc_MegaStarmieRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F4988f5ae_PGO-MCS_Mega_Starmie_Mega_Raid_Day_v1-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1787418000000";
				clientEventStartTimeUtcMs: "1787396400000";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F4988f5ae_PGO-MCS_Mega_Starmie_Mega_Raid_Day_v1-1024x576-nologo.jpg";
				eventEndTime: "2026-08-22T17:00:00";
				eventStartTime: "2026-08-22T11:00:00";
				itemBagDescriptionKey: "item_event_ticket_details_MegaStarmieRaidDay";
				ticketItem: "ITEM_EVENT_TICKET_S23_2026_12";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaStarmieRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Nov9Gowaol = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_NOV9_GOWAOL",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_global_event_ticket_details_GOWA26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F833d6091_PGO_GOWA-2026-Global-KeyArt_1024x512_sku.png";
				clientEventEndTimeUtcMs: "1794765600000";
				clientEventStartTimeUtcMs: "1794650400000";
				displayV2Enabled: true;
				eventBadge: "BADGE_GOWA_2026_GLOBAL";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F833d6091_PGO_GOWA-2026-Global-KeyArt_1024x512_sku.png";
				eventDatetimeRangeKey: "event_datetime_range_key_GOWA26";
				eventEndTime: "2026-11-15T18:00:00";
				eventStartTime: "2026-11-14T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_NOV9_GOWAOL_TO_GIFT";
				grantBadgeBeforeEventStartMs: "640800000";
				iconRewards: [
					{
						item: {
							amount: 6;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								breadModeEnum: "BREAD_DOUGH_MODE";
								form: "DURALUDON_NORMAL";
							};
							pokemonId: "DURALUDON";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "MACHAMP_WILDAREA_2026_01";
							};
							pokemonId: "MACHAMP";
						};
						type: "POKEMON_ENCOUNTER";
					},
				];
				itemBagDescriptionKey: "item_global_event_ticket_details_GOWA26";
				textRewardsKey: "text_rewards_key_GOWA26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket._GOWA26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Nov21Community = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_NOV21_COMMUNITY",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Pawniard26";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/pink-ticket-generic1024x512.jpg";
				clientEventEndTimeUtcMs: "1795280400000";
				clientEventStartTimeUtcMs: "1795269600000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff0183154_PGO_MCS_CD_KeyArt_Pawniard_v2_1024x576_nologo.jpg";
				eventEndTime: "2026-11-21T17:00:00";
				eventStartTime: "2026-11-21T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_NOV21_COMMUNITY_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "KINGAMBIT_NORMAL";
							};
							pokemonId: "KINGAMBIT";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_INCUBATOR_BASIC";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Pawniard26";
				textRewardsKey: "text_rewards_key_CD_Pawniard26";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Pawniard26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Nov21CommunityToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_NOV21_COMMUNITY_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Pawniard26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1795280400000";
				clientEventStartTimeUtcMs: "1795269600000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff0183154_PGO_MCS_CD_KeyArt_Pawniard_v2_1024x576_nologo.jpg";
				eventEndTime: "2026-11-21T17:00:00";
				eventStartTime: "2026-11-21T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Pawniard26";
				ticketItem: "ITEM_EVENT_TICKET_S24_NOV21_COMMUNITY";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Pawniard26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Nov28Megaraid = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_NOV28_MEGARAID",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaClefableRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F93565839_PGO-MCS_Clefable_Super_Mega_Raid_Day_v1-1024x576.jpg";
				clientEventEndTimeUtcMs: "1795885200000";
				clientEventStartTimeUtcMs: "1795874400000";
				detailsLinkKey: "details_link_key_MegaClefableRaidDay";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F93565839_PGO-MCS_Clefable_Super_Mega_Raid_Day_v1-1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaClefableRaidDay";
				eventEndTime: "2026-11-28T17:00:00";
				eventStartTime: "2026-11-28T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_NOV28_MEGARAID_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_desc_MegaClefableRaidDay";
				textRewardsKey: "text_rewards_key_MegaClefableRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaClefableRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Oct3Maxbattle = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_OCT_3_MAXBATTLE",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "ITEM_EVENT_TICKET_S24_OCT_3_MAXBATTLE_desc_gmaxCinderace26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1791046800000";
				clientEventStartTimeUtcMs: "1791036000000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventDatetimeRangeKey: "event_datetime_range_key_gmaxCinderace26";
				eventEndTime: "2026-10-03T17:00:00";
				eventStartTime: "2026-10-03T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_OCT_3_MAXBATTLE_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MAX_BOOST";
						};
						type: "ITEM";
					},
					{
						exp: 25000;
						type: "EXPERIENCE";
					},
					{
						item: {
							amount: 6400;
							item: "ITEM_MP";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "ITEM_EVENT_TICKET_S24_OCT_3_MAXBATTLE_desc_gmaxCinderace26";
				textRewardsKey: "text_rewards_key_gmaxCinderace26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.4_gmaxCinderace26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Oct10Community = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_OCT_10_COMMUNITY",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Zorua26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F7278ea4f_PGO_MCS_CD_KeyArt_Zorua_v3-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1791651600000";
				clientEventStartTimeUtcMs: "1791640800000";
				detailsLinkKey: "zorua_website_link";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F7278ea4f_PGO_MCS_CD_KeyArt_Zorua_v3-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CD_Zorua26";
				eventEndTime: "2026-10-10T17:00:00";
				eventStartTime: "2026-10-10T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_OCT_10_COMMUNITY_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "ZOROARK_NORMAL";
							};
							pokemonId: "ZOROARK";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_LUCKY_EGG";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Zorua26";
				textRewardsKey: "text_rewards_key_CD_Zorua26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Zorua26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Oct10CommunityToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_OCT_10_COMMUNITY_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Zorua26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1791651600000";
				clientEventStartTimeUtcMs: "1791640800000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F7278ea4f_PGO_MCS_CD_KeyArt_Zorua_v3-1024x576-nologo.jpg";
				eventEndTime: "2026-10-10T17:00:00";
				eventStartTime: "2026-10-10T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Zorua26";
				ticketItem: "ITEM_EVENT_TICKET_S24_OCT_10_COMMUNITY";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Zorua26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Oct17Hatch = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_OCT_17_HATCH",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_details_SandileHatchDay26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F440cb25d_PGO-MCS_Sandile_Hatch_Day_v1-1024x576%20No%20Logo.png";
				clientEventEndTimeUtcMs: "1792256400000";
				clientEventStartTimeUtcMs: "1792234800000";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F440cb25d_PGO-MCS_Sandile_Hatch_Day_v1-1024x576%20No%20Logo.png";
				eventDatetimeRangeKey: "event_datetime_range_key_SandileHatchDay26";
				eventEndTime: "2026-10-17T17:00:00";
				eventStartTime: "2026-10-17T11:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_OCT_17_HATCH_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 2;
							item: "ITEM_INCUBATOR_SUPER";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_STAR_PIECE";
						};
						type: "ITEM";
					},
					{
						exp: 10000;
						type: "EXPERIENCE";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_desc_SandileHatchDay26";
				textRewardsKey: "text_rewards_key_SandileHatchDay26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.2_SandileHatchDay26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Oct24Maxbattle = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_OCT_24_MAXBATTLE",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "ITEM_EVENT_TICKET_S24_OCT_24_MAXBATTLE_desc";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fafa245c1_PGO-MCS_Lake_Guardians_Max_Battle_Day_v1-1025x576.jpg";
				clientEventEndTimeUtcMs: "1792861200000";
				clientEventStartTimeUtcMs: "1792850400000";
				detailsLinkKey: "details_link_key_dmax_sinnoh_lake_max_battle";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fafa245c1_PGO-MCS_Lake_Guardians_Max_Battle_Day_v1-1025x576.jpg";
				eventEndTime: "2026-10-24T17:00:00";
				eventStartTime: "2026-10-24T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_OCT_24_MAXBATTLE_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MAX_BOOST";
						};
						type: "ITEM";
					},
					{
						exp: 25000;
						type: "EXPERIENCE";
					},
				];
				itemBagDescriptionKey: "ITEM_EVENT_TICKET_S24_OCT_24_MAXBATTLE_details";
				textRewardsKey: "text_rewards_key_dmaxSinnohLakeMaxBattle26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.6.DMAX_SINNOH_LAKE_MAX_BATTLE";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Oct31Megaraid = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_OCT31_MEGARAID",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaChandelureRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F452fd1a0_PGO-MCS_Chandelure_Super_Mega_Raid_Day_v3_1024x576.jpg";
				clientEventEndTimeUtcMs: "1793466000000";
				clientEventStartTimeUtcMs: "1793455200000";
				detailsLinkKey: "details_link_key_MegaChandelureRaidDay";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F452fd1a0_PGO-MCS_Chandelure_Super_Mega_Raid_Day_v3_1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaChandelureRaidDay";
				eventEndTime: "2026-10-31T17:00:00";
				eventStartTime: "2026-10-31T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_OCT31_MEGARAID_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_desc_MegaChandelureRaidDay";
				textRewardsKey: "text_rewards_key_ChandelureRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket.5_MegaChandelureRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Sep12Community = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_SEP_12_COMMUNITY",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CDC_Gible26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fdaa6a9dd_PGO_MCS_CD_Classic_KeyArt_Gible_v1-1024x576.jpg";
				clientEventEndTimeUtcMs: "1789232400000";
				clientEventStartTimeUtcMs: "1789221600000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://storage.googleapis.com/prod-public-images/1024x512.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_CDC_Gible26";
				eventEndTime: "2026-09-12T17:00:00";
				eventStartTime: "2026-09-12T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_SEP_12_COMMUNITY_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "GARCHOMP_NORMAL";
							};
							pokemonId: "GARCHOMP";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_LUCKY_EGG";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CDC_Gible26";
				textRewardsKey: "text_rewards_key_CDC_Gible26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CDC_Gible26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Sep12CommunityToGift = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_SEP_12_COMMUNITY_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CDC_Gible26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1789232400000";
				clientEventStartTimeUtcMs: "1789221600000";
				eventBannerUrl: "https://storage.googleapis.com/prod-public-images/1024x512.jpg";
				eventEndTime: "2026-09-12T17:00:00";
				eventStartTime: "2026-09-12T14:00:00";
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CDC_Gible26";
				ticketItem: "ITEM_EVENT_TICKET_S24_SEP_12_COMMUNITY";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CDC_Gible26_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Sep19Megaraid = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_SEP_19_MEGARAID",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_MegaStaraptorRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fc397eb56_PGO-MCS_Staraptor_Super_Mega_Raid_Day_v1-1024x576.jpg";
				clientEventEndTimeUtcMs: "1789837200000";
				clientEventStartTimeUtcMs: "1789826400000";
				detailsLinkKey: "details_link_key_mega_staraptor_raid_day";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fc397eb56_PGO-MCS_Staraptor_Super_Mega_Raid_Day_v1-1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_MegaStaraptorRaidDay";
				eventEndTime: "2026-09-19T17:00:00";
				eventStartTime: "2026-09-19T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_SEP_19_MEGARAID_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						item: {
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_desc_MegaStaraptorRaidDay";
				textRewardsKey: "text_rewards_key_MegaStaraptorRaidDay";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.5_MegaStaraptorRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS24Sep26Catch = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S24_SEP_26_CATCH",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_02_desc_catch_mastery_Phantump";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fe4d25391_PGO-MCS_Phantump_Catch_Mastery_v1-1024x576.jpg";
				clientEventEndTimeUtcMs: "1790452800000";
				clientEventStartTimeUtcMs: "1790416800000";
				detailsLinkKey: "details_link_key_Phantump_MASTERY_SEP2026";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fe4d25391_PGO-MCS_Phantump_Catch_Mastery_v1-1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_catch_mastery_Phantump";
				eventEndTime: "2026-09-26T20:00:00";
				eventStartTime: "2026-09-26T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S24_SEP_26_CATCH_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "PHANTUMP_NORMAL";
							};
							pokemonId: "PHANTUMP";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						exp: 12000;
						type: "EXPERIENCE";
					},
					{
						stardust: 3000;
						type: "STARDUST";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_02_desc_catch_mastery_Phantump";
				textRewardsKey: "text_rewards_key_catch_mastery_Phantump";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general2.ticket4.catch_mastery_Phantump";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202601 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_01",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "inteleon_gmax_2026_ticket_description";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fbda72c6e_PGO-MCS_GMAX_Inteleon_v1_1024x576.jpg";
				clientEventEndTimeUtcMs: "1796490000000";
				clientEventStartTimeUtcMs: "1796479200000";
				cnnkfighcfj: "inteleon_gmax_2026_event_title";
				detailsLinkKey: "inteleon_gmax_2026_details_link";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fbda72c6e_PGO-MCS_GMAX_Inteleon_v1_1024x576.jpg";
				eventEndTime: "2026-12-05T17:00:00";
				eventStartTime: "2026-12-05T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_01_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MAX_BOOST";
						};
						type: "ITEM";
					},
					{
						exp: 25000;
						type: "EXPERIENCE";
					},
					{
						item: {
							amount: 6400;
							item: "ITEM_MP";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "inteleon_gmax_2026_ticket_details";
				textRewardsKey: "inteleon_gmax_2026_ticket_rewards";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "inteleon_gmax_2026_ticket_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202602 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_02",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_details_CD_Dec2026";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/pink-ticket-generic1024x512.jpg";
				clientEventEndTimeUtcMs: "1797195600000";
				clientEventStartTimeUtcMs: "1797066000000";
				cnnkfighcfj: "community_day_Dec2026_event_name";
				detailsLinkKey: "details_link_key_CD_Dec2026";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F31e2d68a_PGO-MCS_CD_December_Recap_2026_v5-1024x576.jpg";
				eventEndTime: "2026-12-13T21:00:00";
				eventStartTime: "2026-12-12T09:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_02_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_MOVE_REROLL_ELITE_SPECIAL_ATTACK";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_MOVE_REROLL_ELITE_FAST_ATTACK";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 2;
							item: "ITEM_INCUBATOR_BASIC";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_desc_CD_Dec2026";
				textRewardsKey: "text_rewards_key_CD_Dec2026";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CD_Dec2026_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202603 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_03",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_gray_desc_ArmoredMewtwoRaidDay";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fa4370ef9_PGO-MCS_Armored-Mewtwo-Clones_v3-1024x576.jpg";
				clientEventEndTimeUtcMs: "1797724740000";
				clientEventStartTimeUtcMs: "1797638400000";
				cnnkfighcfj: "armored_mewtwo_raid_day_event_name";
				detailsLinkKey: "details_link_key_armored_mewtwo_raid_day";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fa4370ef9_PGO-MCS_Armored-Mewtwo-Clones_v3-1024x576.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_ArmoredMewtwoRaidDay";
				eventEndTime: "2026-12-19T23:59:00";
				eventStartTime: "2026-12-19T00:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_03_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						stardust: 2;
						type: "STARDUST";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_details_ArmoredMewtwoRaidDay";
				textRewardsKey: "text_rewards_key_ArmoredMewtwoRaidDay";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.5_ArmoredMewtwoRaidDay";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202604 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_04",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "chingling_hatch_day_ticket_description";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F22d3d834_PGO-MCS_Chingling_Hatch_Day_v3_1024x576.jpg";
				clientEventEndTimeUtcMs: "1798304400000";
				clientEventStartTimeUtcMs: "1798282800000";
				cnnkfighcfj: "chingling_hatch_day_event_name";
				detailsLinkKey: "details_link_key_chingling_hatch_day_2026Dec";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F22d3d834_PGO-MCS_Chingling_Hatch_Day_v3_1024x576.jpg";
				eventEndTime: "2026-12-26T17:00:00";
				eventStartTime: "2026-12-26T11:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_04_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 2;
							item: "ITEM_INCUBATOR_SUPER";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_STAR_PIECE";
						};
						type: "ITEM";
					},
					{
						exp: 10000;
						type: "EXPERIENCE";
					},
				];
				itemBagDescriptionKey: "chingling_hatch_day_ticket_details";
				textRewardsKey: "chingling_hatch_day_ticket_rewards";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "chingling_hatch_day_ticket_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202605 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_05",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_pink_desc_CDC_Treecko27";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ffc026f82_PGO_MCS_CD_Classic_KeyArt_Treecko_v1-1024x576.jpg";
				clientEventEndTimeUtcMs: "1798909200000";
				clientEventStartTimeUtcMs: "1798898400000";
				cnnkfighcfj: "community_day_treecko_event_name_cdc";
				detailsLinkKey: "treecko_website_link";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ffc026f82_PGO_MCS_CD_Classic_KeyArt_Treecko_v1-1024x576.jpg";
				eventEndTime: "2027-01-02T17:00:00";
				eventStartTime: "2027-01-02T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_05_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "SCEPTILE_NORMAL";
							};
							pokemonId: "SCEPTILE";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_LUCKY_EGG";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_pink_details_CDC_Treecko27";
				textRewardsKey: "text_rewards_key_CDC_Treecko27";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket_CDC_Treecko27_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202606 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_06",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "mega_froslass_raid_day_2027_ticket_description";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F70a95a27_PGO-MCS_Froslass_Super_Mega_Raid_Day_v3-1024x576.jpg";
				clientEventEndTimeUtcMs: "1799514000000";
				clientEventStartTimeUtcMs: "1799503200000";
				cnnkfighcfj: "mega_froslass_raid_day_event_name";
				detailsLinkKey: "details_link_key_mega_froslass_raid_day_2027Jan9";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F70a95a27_PGO-MCS_Froslass_Super_Mega_Raid_Day_v3-1024x576.jpg";
				eventEndTime: "2027-01-09T17:00:00";
				eventStartTime: "2027-01-09T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_06_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 8;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						stardust: 5000;
						type: "STARDUST";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_gray_details_MegaFroslassRaidDay";
				textRewardsKey: "mega_froslass_raid_day_2027_ticket_rewards";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "mega_froslass_raid_day_2027_ticket_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202607 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_07",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "charcadet_cd_2027_ticket_description";
			globalEventTicket: {
				backgroundImageUrl: "https://storage.googleapis.com/prod-public-images/pink-ticket-generic1024x512.jpg";
				clientEventEndTimeUtcMs: "1800118800000";
				clientEventStartTimeUtcMs: "1800108000000";
				cnnkfighcfj: "community_day_charcadet_event_name";
				detailsLinkKey: "charcadet_website_link";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fa3c44524_PGO_MCS_CD_KeyArt_Charcadet_v1_1024x576-nologo.jpg";
				eventEndTime: "2027-01-16T17:00:00";
				eventStartTime: "2027-01-16T14:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_07_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "CERULEDGE_NORMAL";
							};
							pokemonId: "CERULEDGE";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_LUCKY_EGG";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 1;
							item: "ITEM_XL_RARE_CANDY";
						};
						type: "ITEM";
					},
				];
				itemBagDescriptionKey: "charcadet_cd_2027_ticket_details";
				textRewardsKey: "charcadet_cd_2027_ticket_rewards";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "charcadet_cd_2027_ticket_title";
		}
	>
>;
export type ItemSettingsItemEventTicketS25202616 = S<
	ItemSettings<
		"ITEM_EVENT_TICKET_S25_2026_16",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_global_event_ticket_details_GOTour2027";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F19ec3f96_PGO-MCS_GO_Tour_2027_Shiny_Poipole_v2-1025x512.jpg";
				clientEventEndTimeUtcMs: "1803837600000";
				clientEventStartTimeUtcMs: "1803722400000";
				detailsLinkKey: "details_link_key_GOTour2026";
				displayV2Enabled: true;
				eventBadge: "BADGE_GO_TOUR_2027_GLOBAL";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F19ec3f96_PGO-MCS_GO_Tour_2027_Shiny_Poipole_v2-1025x512.jpg";
				eventEndTime: "2027-02-28T18:00:00";
				eventStartTime: "2027-02-27T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVENT_TICKET_S25_2026_16_TO_GIFT";
				grantBadgeBeforeEventStartMs: "36000000";
				iconRewards: [
					{
						item: {
							amount: 9;
							item: "ITEM_FREE_RAID_TICKET";
						};
						type: "ITEM";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								shiny: true;
							};
							pokemonId: "POIPOLE";
							shinyProbability: 1;
						};
						type: "POKEMON_ENCOUNTER";
					},
				];
				itemBagDescriptionKey: "item_global_event_ticket_details_GOTour2027";
				textRewardsKey: "text_rewards_key_GOTour2027";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "GOTour_2027_ticket_title";
		}
	>
>;
export type ItemSettingsItemEvergreenTicket = S<
	ItemSettings<
		"ITEM_EVERGREEN_TICKET",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_desc_IntoTDepths26";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Into_The_Depths_LiveOp_2026_v3-1024x576-nologo.jpg";
				clientEventEndTimeUtcMs: "1769976000000";
				clientEventStartTimeUtcMs: "1769508000000";
				detailsLinkKey: "details_link_key";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Into_The_Depths_LiveOp_2026_v3-1024x576-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_IntoTDepths26";
				eventEndTime: "2026-02-01T20:00:00";
				eventStartTime: "2026-01-27T10:00:00";
				giftable: true;
				giftItem: "ITEM_EVERGREEN_TICKET_TO_GIFT";
				iconRewards: [
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "GLIMMET_NORMAL";
							};
							pokemonId: "GLIMMET";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "YUNGOOS_NORMAL";
							};
							pokemonId: "YUNGOOS";
						};
						type: "POKEMON_ENCOUNTER";
					},
					{
						pokemonEncounter: {
							pokemonDisplay: {
								form: "DIGLETT_NORMAL";
							};
							pokemonId: "DIGLETT";
						};
						type: "POKEMON_ENCOUNTER";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_evergreen_desc_IntoTDepths26";
				textRewardsKey: "text_rewards_key_IntoTDepths26";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.5_IntoTDepths26_title";
		}
	>
>;
export type ItemSettingsItemEvergreenTicketToGift = S<
	ItemSettings<
		"ITEM_EVERGREEN_TICKET_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_details_IntoTDepths26";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1769976000000";
				clientEventStartTimeUtcMs: "1769508000000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2FPGO-MCS_Into_The_Depths_LiveOp_2026_v3-1024x576-nologo.jpg";
				eventEndTime: "2026-02-01T20:00:00";
				eventStartTime: "2026-01-27T10:00:00";
				itemBagDescriptionKey: "item_event_ticket_evergreen_details_IntoTDepths26";
				ticketItem: "ITEM_EVERGREEN_TICKET";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemGlobalEventTicket = S<
	ItemSettings<
		"ITEM_GLOBAL_EVENT_TICKET",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_desc_Riolu0426";
			globalEventTicket: {
				backgroundImageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-riolu-hatch-day-2026-nologo.jpg";
				clientEventEndTimeUtcMs: "1776531600000";
				clientEventStartTimeUtcMs: "1776510000000";
				detailsLinkKey: "details_link_key_Riolu_Hatch0426";
				displayV2Enabled: true;
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-riolu-hatch-day-2026-nologo.jpg";
				eventDatetimeRangeKey: "event_datetime_range_key_Riolu0426";
				eventEndTime: "2026-04-18T17:00:00";
				eventStartTime: "2026-04-18T11:00:00";
				giftable: true;
				giftItem: "ITEM_GLOBAL_EVENT_TICKET_TO_GIFT";
				iconRewards: [
					{
						item: {
							amount: 1;
							item: "ITEM_STAR_PIECE";
						};
						type: "ITEM";
					},
					{
						item: {
							amount: 2;
							item: "ITEM_INCUBATOR_SUPER";
						};
						type: "ITEM";
					},
					{
						exp: 10000;
						type: "EXPERIENCE";
					},
				];
				itemBagDescriptionKey: "item_event_ticket_evergreen_desc_Riolu0426";
				textRewardsKey: "text_rewards_key_Riolu0426";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.4_Riolu0426_title";
		}
	>
>;
export type ItemSettingsItemGlobalEventTicketToGift = S<
	ItemSettings<
		"ITEM_GLOBAL_EVENT_TICKET_TO_GIFT",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_details_Riolu0426";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1776531600000";
				clientEventStartTimeUtcMs: "1776510000000";
				eventBannerUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-riolu-hatch-day-2026-nologo.jpg";
				eventEndTime: "2026-04-18T17:00:00";
				eventStartTime: "2026-04-18T11:00:00";
				itemBagDescriptionKey: "item_event_ticket_evergreen_details_Riolu0426";
				ticketItem: "ITEM_GLOBAL_EVENT_TICKET";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket.4_Riolu0426_title";
		}
	>
>;
export type ItemSettingsItemTicketCitySafari00 = S<
	ItemSettings<
		"ITEM_TICKET_CITY_SAFARI_00",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1728424800000";
				clientEventStartTimeUtcMs: "1696845600000";
				eventEndTime: "2024-10-08T22:00:00";
				eventStartTime: "2023-10-09T10:00:00";
				itemBagDescriptionKey: "item_ticket_city_safari_00_desc";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemTicketCitySafari01 = S<
	ItemSettings<
		"ITEM_TICKET_CITY_SAFARI_01",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1728943200000";
				clientEventStartTimeUtcMs: "1697364000000";
				eventEndTime: "2024-10-14T22:00:00";
				eventStartTime: "2023-10-15T10:00:00";
				itemBagDescriptionKey: "item_ticket_city_safari_01_desc";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemTicketCitySafari02 = S<
	ItemSettings<
		"ITEM_TICKET_CITY_SAFARI_02",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1730844000000";
				clientEventStartTimeUtcMs: "1699264800000";
				eventEndTime: "2024-11-05T22:00:00";
				eventStartTime: "2023-11-06T10:00:00";
				itemBagDescriptionKey: "item_ticket_city_safari_02_desc";
			};
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
		}
	>
>;
export type ItemSettingsItemTicketCitySafari04 = S<
	ItemSettings<
		"ITEM_TICKET_CITY_SAFARI_04",
		{
			category: "ITEM_CATEGORY_GLOBAL_EVENT_TICKET";
			descriptionOverride: "item_event_ticket_evergreen_details_GOWA2024GSBEA";
			globalEventTicket: {
				clientEventEndTimeUtcMs: "1732472100000";
				clientEventStartTimeUtcMs: "1732356000000";
				eventEndTime: "2024-11-24T18:15:00";
				eventStartTime: "2024-11-23T10:00:00";
				itemBagDescriptionKey: "item_event_ticket_evergreen_desc_GOWA2024GSBEA";
			};
			ignoreInventorySpace: true;
			itemType: "ITEM_TYPE_GLOBAL_EVENT_TICKET";
			nameOverride: "general1.ticket._GOWA2024GSBEA_title";
		}
	>
>;

export type ItemSettingsGlobalEventTicketMasterfileEntry =
	| ItemSettingsItemBattlePassTicket
	| ItemSettingsItemEventTicket02
	| ItemSettingsItemEventTicket02ToGift
	| ItemSettingsItemEventTicket03
	| ItemSettingsItemEventTicket03ToGift
	| ItemSettingsItemEventTicket04
	| ItemSettingsItemEventTicket04ToGift
	| ItemSettingsItemEventTicket05
	| ItemSettingsItemEventTicket05ToGift
	| ItemSettingsItemEventTicket06
	| ItemSettingsItemEventTicket06ToGift
	| ItemSettingsItemEventTicket07
	| ItemSettingsItemEventTicket07ToGift
	| ItemSettingsItemEventTicket08
	| ItemSettingsItemEventTicket08ToGift
	| ItemSettingsItemEventTicket09
	| ItemSettingsItemEventTicket09ToGift
	| ItemSettingsItemEventTicket10
	| ItemSettingsItemEventTicket10ToGift
	| ItemSettingsItemEventTicketGray
	| ItemSettingsItemEventTicketGrayToGift
	| ItemSettingsItemEventTicketPink
	| ItemSettingsItemEventTicketPinkToGift
	| ItemSettingsItemEventTicketS23202601
	| ItemSettingsItemEventTicketS23202601ToGift
	| ItemSettingsItemEventTicketS23202602
	| ItemSettingsItemEventTicketS23202602ToGift
	| ItemSettingsItemEventTicketS23202603
	| ItemSettingsItemEventTicketS23202604
	| ItemSettingsItemEventTicketS23202604ToGift
	| ItemSettingsItemEventTicketS23202606
	| ItemSettingsItemEventTicketS23202607
	| ItemSettingsItemEventTicketS23202607ToGift
	| ItemSettingsItemEventTicketS23202608
	| ItemSettingsItemEventTicketS23202608ToGift
	| ItemSettingsItemEventTicketS23202609
	| ItemSettingsItemEventTicketS23202610
	| ItemSettingsItemEventTicketS23202610ToGift
	| ItemSettingsItemEventTicketS23202612
	| ItemSettingsItemEventTicketS23202612ToGift
	| ItemSettingsItemEventTicketS24Nov9Gowaol
	| ItemSettingsItemEventTicketS24Nov21Community
	| ItemSettingsItemEventTicketS24Nov21CommunityToGift
	| ItemSettingsItemEventTicketS24Nov28Megaraid
	| ItemSettingsItemEventTicketS24Oct3Maxbattle
	| ItemSettingsItemEventTicketS24Oct10Community
	| ItemSettingsItemEventTicketS24Oct10CommunityToGift
	| ItemSettingsItemEventTicketS24Oct17Hatch
	| ItemSettingsItemEventTicketS24Oct24Maxbattle
	| ItemSettingsItemEventTicketS24Oct31Megaraid
	| ItemSettingsItemEventTicketS24Sep12Community
	| ItemSettingsItemEventTicketS24Sep12CommunityToGift
	| ItemSettingsItemEventTicketS24Sep19Megaraid
	| ItemSettingsItemEventTicketS24Sep26Catch
	| ItemSettingsItemEventTicketS25202601
	| ItemSettingsItemEventTicketS25202602
	| ItemSettingsItemEventTicketS25202603
	| ItemSettingsItemEventTicketS25202604
	| ItemSettingsItemEventTicketS25202605
	| ItemSettingsItemEventTicketS25202606
	| ItemSettingsItemEventTicketS25202607
	| ItemSettingsItemEventTicketS25202616
	| ItemSettingsItemEvergreenTicket
	| ItemSettingsItemEvergreenTicketToGift
	| ItemSettingsItemGlobalEventTicket
	| ItemSettingsItemGlobalEventTicketToGift
	| ItemSettingsItemTicketCitySafari00
	| ItemSettingsItemTicketCitySafari01
	| ItemSettingsItemTicketCitySafari02
	| ItemSettingsItemTicketCitySafari04;
