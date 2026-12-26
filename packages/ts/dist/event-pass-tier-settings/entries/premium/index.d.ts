// Generated from Pokémon GO masterfile — group "eventPassTierSettings premium" entries barrel.

import type { EventPassTierSettingsPremiumDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsPremiumLiveMasterfileEntry } from "./live";

export type * from "./december2026";
export type * from "./live";

export type EventPassTierSettingsPremiumMasterfileEntry =
	| EventPassTierSettingsPremiumDecember2026MasterfileEntry
	| EventPassTierSettingsPremiumLiveMasterfileEntry;

export type EventPassTierSettingsPremiumTemplateID = EventPassTierSettingsPremiumMasterfileEntry["templateId"];
