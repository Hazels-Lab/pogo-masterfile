// Generated from Pokémon GO masterfile — group "iapItemDisplay", 1105 entries (structural types).

import type { W } from "../_utils";

export interface IapItemDisplay<TemplateID extends string = string, TData extends IapItemDisplayData = IapItemDisplayData> {
	templateId: TemplateID;
	data: {
		templateId: TemplateID;
		iapItemDisplay: TData;
	};
}
export type IapItemDisplayType = W<IapItemDisplay>;

export interface IapItemDisplayData {
	category?:
		| "IAP_CATEGORY_BUNDLE"
		| "IAP_CATEGORY_FLAIR_BUNDLE"
		| "IAP_CATEGORY_FREE"
		| "IAP_CATEGORY_GLOBAL_EVENT_TICKET"
		| "IAP_CATEGORY_ITEMS"
		| "IAP_CATEGORY_POKECOINS"
		| "IAP_CATEGORY_STICKER"
		| "IAP_CATEGORY_TRANSPORTER_ENERGY"
		| "IAP_CATEGORY_UPGRADES";
	description?:
		| "battle_pass_ticket_IAP_description"
		| "deluxe_event_pass_track_unlock_description"
		| "deluxe_event_pass_track_unlock_plus_points_description"
		| "event_pass_plus_points_6_ranks_description"
		| "gosafariball.10_description"
		| "gosafariball.25_description"
		| "gosafariball.50_description"
		| "gotour_2025_deluxe_event_pass_track_unlock_description"
		| "iris_flair_free_description"
		| "item_global_event_ticket_desc_GOTour2027"
		| "MAXPOTION.5_DESCRIPTION"
		| "MAXREVIVE.3_DESCRIPTION"
		| "POSTCARD_EXPANSION_1_description";
	hidden?: boolean;
	imageUrl?:
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F3b514292_PGO-MCS_S24_Finale_Key_Art_TICKET_v4_1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F3cd7734c_PGO-MCS_Harvest_Festival_2026_TICKET_v1-1024x512_nologo.png"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F13d4dacd_PGO-MCS_Avatar_Maschiff_Top_v2-1024x576%20no%20logo.png"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F19ec3f96_PGO-MCS_GO_Tour_2027_Shiny_Poipole_v2-1025x512.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F25acca32_PGO-MCS_Ticket%20Art_Poke%CC%81Coin_1024x576.png"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F833d6091_PGO_GOWA-2026-Global-KeyArt_1024x512_sku.png"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F913b0f4f_PGO-MCS_GO_Pass_December_2026_Timed_Incubator_1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F9272deab_PGO-MCS_Fall_Marathon_Buddy_Trek_TICKET_v1-1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2F58392656_PGO_MCS_S25_GBL_v1-1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fa04832af_PGO-MCS_Tropical_Paradise_Pyukumuku_TICKET_v1-1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fb8786503_PGO-MCS_GO_Pass_September_2026_TICKET_v1-1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fec63551c_PGO-MCS_Horizon_Celebration_2026_TICKET_v1-1024x576.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Ff0183154_PGO_MCS_CD_KeyArt_Pawniard_v2_1024x576_nologo.jpg"
		| "https://asset-cdn-rel.nianticstatic.com/GameDesignAssets%2Fpgo-entei-shadow-raid-day-2026-nologo.jpg";
	maxLevel?: number;
	sale?: boolean;
	showDiscountTag?: boolean;
	showStrikethroughPrice?: boolean;
	sku: string;
	skuDisableTime?:
		| "2024-11-30T20:00:00"
		| "2025-09-16T20:00:00"
		| "2025-10-07T20:00:00"
		| "2025-10-21T20:00:00"
		| "2026-01-25T23:59:00"
		| "2026-05-02T17:00:00"
		| "2026-09-24T20:00:00"
		| "2026-10-08T10:00:00"
		| "2026-11-15T20:00:00"
		| "2026-11-21T17:00:00"
		| "2026-12-02T20:00:00"
		| "2026-12-03T10:00:00"
		| "2026-12-09T20:00:00"
		| "2027-01-07T20:00:00";
	skuDisableTimeUtcMs?:
		| "1732996800000"
		| "1758052800000"
		| "1759867200000"
		| "1761076800000"
		| "1769385540000"
		| "1777741200000"
		| "1790280000000"
		| "1791453600000"
		| "1794772800000"
		| "1795280400000"
		| "1796241600000"
		| "1796292000000"
		| "1796846400000"
		| "1799352000000";
	skuEnableTime?:
		| "2019-03-14T08:00:00"
		| "2019-10-31T21:00:00"
		| "2020-01-01T00:00:00"
		| "2023-10-10T11:00:00"
		| "2025-06-02T10:00:00"
		| "2025-09-08T10:00:00"
		| "2025-09-16T10:00:00"
		| "2025-09-29T10:00:00"
		| "2025-10-13T10:00:00"
		| "2025-11-03T10:00:00"
		| "2025-11-24T10:00:00"
		| "2025-12-01T10:00:00"
		| "2026-09-01T00:00:00";
	skuEnableTimeUtcMs?:
		| "1552550400000"
		| "1572555600000"
		| "1577836800000"
		| "1696935600000"
		| "1748858400000"
		| "1757325600000"
		| "1758016800000"
		| "1759140000000"
		| "1760349600000"
		| "1762164000000"
		| "1763978400000"
		| "1764583200000"
		| "1788220800000";
	sortOrder?: number;
	spriteId?: string;
	title?: string;
	totalValue?: number;
	useEnvironmentPrefix?: boolean;
	webstoreSkuId?: "web-gowa-global-2026-ticket" | "web-shadow-entei-raid-box-ultra";
	webstoreSkuPriceE6?: number;
}
