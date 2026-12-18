// Generated from Pokémon GO masterfile — group "itemExpirationSettings", 24 entries (structural types).

import type { W } from "../_utils";

export interface ItemExpirationSettings<TemplateID extends string = string, TData extends ItemExpirationSettingsData = ItemExpirationSettingsData> {
	templateId: TemplateID;
	data: {
		templateId: TemplateID;
		itemExpirationSettings: TData & {
			item: TemplateID extends `ITEM_EXPIRATION_${infer Rest}` ? Rest : string;
		};
	};
}
export type ItemExpirationSettingsType = W<ItemExpirationSettings>;

export interface ItemExpirationSettingsData {
	consolationItems?: {
		lootItem: [
			{
				count: number;
				stardust: boolean;
			},
		];
	};
	emergencyExpirationEnabled?: boolean;
	emergencyExpirationTime?:
		| "2026-08-01T10:00:00"
		| "2026-08-15T10:00:00"
		| "2026-09-04T10:00:00"
		| "2026-09-21T10:00:00"
		| "2026-11-10T10:00:00"
		| "2026-11-15T18:00:00"
		| "2026-11-25T20:00:00"
		| "2026-12-02T20:00:00"
		| "2026-12-05T10:00:00"
		| "2026-12-10T10:00:00"
		| "2026-12-17T10:00:00"
		| "2027-01-01T20:00:00"
		| "2027-01-09T10:00:00"
		| "2027-01-15T20:00:00"
		| "2027-02-06T10:00:00";
	expirationTime:
		| "2026-02-22T17:00:00"
		| "2026-03-03T18:00:00"
		| "2026-07-14T23:59:59"
		| "2026-07-19T23:59:59"
		| "2026-07-31T20:00:00"
		| "2026-08-14T20:00:00"
		| "2026-08-31T20:00:00"
		| "2026-09-03T20:00:00"
		| "2026-09-08T23:59:59"
		| "2026-09-20T23:59:59"
		| "2026-11-09T20:00:00"
		| "2026-11-15T18:00:00"
		| "2026-11-17T23:59:59"
		| "2026-11-22T23:59:59"
		| "2026-11-25T20:00:00"
		| "2026-12-02T20:00:00"
		| "2026-12-03T10:00:00"
		| "2026-12-09T20:00:00"
		| "2026-12-16T20:00:00"
		| "2026-12-30T20:00:00"
		| "2027-01-07T10:00:00"
		| "2027-01-12T10:00:00"
		| "2027-01-13T20:00:00"
		| "2027-02-04T10:00:00";
	itemEnablementSettings?: {
		enabledTimePeriods: [
			{
				enabledEndTime: "2026-11-14T18:00:00";
				enabledStartTime: "2026-11-14T10:00:00";
			},
			{
				enabledEndTime: "2026-11-15T18:00:00";
				enabledStartTime: "2026-11-15T10:00:00";
			},
		];
	};
}
