// Generated from Pokémon GO masterfile — group "iapItemDisplay", split "global-event-ticket", 5 entries.

import type { S } from "../../_utils";
import type { IapItemDisplay } from "../types";

export type IapItemDisplayGeneral1Ticket5 = S<
	IapItemDisplay<
		"general1.ticket.5",
		{
			category: "IAP_CATEGORY_GLOBAL_EVENT_TICKET";
			description: "item_event_ticket_gray_desc_ArmoredMewtwoRaidDay";
			imageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fa4370ef9_PGO-MCS_Armored-Mewtwo-Clones_v3-1024x576.jpg";
			sku: "pgorelease.general1.ticket.5";
			skuDisableTime: "2026-12-19T23:59:00";
			skuDisableTimeUtcMs: "1797724740000";
			skuEnableTime: "2019-03-14T08:00:00";
			skuEnableTimeUtcMs: "1552550400000";
			sortOrder: 2;
			spriteId: "general2.ticket.9";
			title: "general1.ticket.5_ArmoredMewtwoRaidDay";
			useEnvironmentPrefix: true;
		}
	>
>;
export type IapItemDisplayGeneral2Ticket3 = S<
	IapItemDisplay<
		"general2.ticket.3",
		{
			category: "IAP_CATEGORY_GLOBAL_EVENT_TICKET";
			hidden: true;
			imageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff0183154_PGO_MCS_CD_KeyArt_Pawniard_v2_1024x576_nologo.jpg";
			sku: "pgorelease.general2.ticket.3";
			skuDisableTime: "2026-11-21T17:00:00";
			skuDisableTimeUtcMs: "1795280400000";
			skuEnableTime: "2019-03-14T08:00:00";
			skuEnableTimeUtcMs: "1552550400000";
			sortOrder: 2;
			spriteId: "general1.ticket.2";
			title: "general1.ticket_CD_Pawniard26_title";
			useEnvironmentPrefix: true;
		}
	>
>;
export type IapItemDisplayGeneral2Ticket11 = S<
	IapItemDisplay<
		"general2.ticket.11",
		{
			category: "IAP_CATEGORY_GLOBAL_EVENT_TICKET";
			hidden: true;
			imageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F833d6091_PGO_GOWA-2026-Global-KeyArt_1024x512_sku.png";
			sku: "general2.ticket.11";
			skuDisableTime: "2026-11-15T20:00:00";
			skuDisableTimeUtcMs: "1794772800000";
			skuEnableTime: "2020-01-01T00:00:00";
			skuEnableTimeUtcMs: "1577836800000";
			sortOrder: 1;
			spriteId: "general1.ticket.4";
			title: "general2.ticket._GOWA26_title";
			webstoreSkuId: "web-gowa-global-2026-ticket";
			webstoreSkuPriceE6: 11990000;
		}
	>
>;
export type IapItemDisplayGotourticket1 = S<
	IapItemDisplay<
		"gotourticket.1",
		{
			category: "IAP_CATEGORY_GLOBAL_EVENT_TICKET";
			description: "item_global_event_ticket_desc_GOTour2027";
			imageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F19ec3f96_PGO-MCS_GO_Tour_2027_Shiny_Poipole_v2-1025x512.jpg";
			sku: "pgorelease.gotourticket.1";
			sortOrder: 1;
			spriteId: "general2.ticket.5";
			title: "GOTour_2027_ticket_title";
			useEnvironmentPrefix: true;
		}
	>
>;
export type IapItemDisplayMonth1DeluxeEventPassTrackRedirect = S<
	IapItemDisplay<
		"month1_deluxe_event_pass_track_redirect",
		{
			category: "IAP_CATEGORY_GLOBAL_EVENT_TICKET";
			description: "deluxe_event_pass_track_unlock_description";
			imageUrl: "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F913b0f4f_PGO-MCS_GO_Pass_December_2026_Timed_Incubator_1024x576.jpg";
			sku: "pgorelease.month1_deluxe_event_pass_track_redirect";
			skuDisableTime: "2027-01-07T20:00:00";
			skuDisableTimeUtcMs: "1799352000000";
			skuEnableTime: "2025-12-01T10:00:00";
			skuEnableTimeUtcMs: "1764583200000";
			sortOrder: 1;
			title: "season_pass_premium_track_title_dec";
			useEnvironmentPrefix: true;
		}
	>
>;

export type IapItemDisplayGlobalEventTicketMasterfileEntry =
	| IapItemDisplayGeneral1Ticket5
	| IapItemDisplayGeneral2Ticket3
	| IapItemDisplayGeneral2Ticket11
	| IapItemDisplayGotourticket1
	| IapItemDisplayMonth1DeluxeEventPassTrackRedirect;
