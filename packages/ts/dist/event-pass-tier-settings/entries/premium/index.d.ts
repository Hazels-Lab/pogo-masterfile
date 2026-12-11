// Generated from Pokémon GO masterfile — group "eventPassTierSettings premium" entries barrel.

import type { EventPassTierSettingsPremiumDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsPremiumLiveMasterfileEntry } from "./live";
import type { EventPassTierSettingsPremiumSynapseMasterfileEntry } from "./synapse";

export type * from "./december2026";
export type * from "./live";
export type * from "./synapse";

export type EventPassTierSettingsPremiumMasterfileEntry =
	| EventPassTierSettingsPremiumDecember2026MasterfileEntry
	| EventPassTierSettingsPremiumLiveMasterfileEntry
	| EventPassTierSettingsPremiumSynapseMasterfileEntry;

export type EventPassTierSettingsPremiumTemplateID = EventPassTierSettingsPremiumMasterfileEntry["templateId"];
