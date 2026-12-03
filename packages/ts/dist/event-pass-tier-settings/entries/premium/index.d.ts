// Generated from Pokémon GO masterfile — group "eventPassTierSettings premium" entries barrel.

import type { EventPassTierSettingsPremiumDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsPremiumLiveMasterfileEntry } from "./live";
import type { EventPassTierSettingsPremiumNovember2026MasterfileEntry } from "./november2026";
import type { EventPassTierSettingsPremiumTwilightMasterfileEntry } from "./twilight";

export type * from "./december2026";
export type * from "./live";
export type * from "./november2026";
export type * from "./twilight";

export type EventPassTierSettingsPremiumMasterfileEntry =
	| EventPassTierSettingsPremiumDecember2026MasterfileEntry
	| EventPassTierSettingsPremiumLiveMasterfileEntry
	| EventPassTierSettingsPremiumNovember2026MasterfileEntry
	| EventPassTierSettingsPremiumTwilightMasterfileEntry;

export type EventPassTierSettingsPremiumTemplateID = EventPassTierSettingsPremiumMasterfileEntry["templateId"];
