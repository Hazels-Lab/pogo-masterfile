// Generated from Pokémon GO masterfile — group "eventPassTierSettings free" entries barrel.

import type { EventPassTierSettingsFreeDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsFreeLiveMasterfileEntry } from "./live";
import type { EventPassTierSettingsFreeSynapseMasterfileEntry } from "./synapse";

export type * from "./december2026";
export type * from "./live";
export type * from "./synapse";

export type EventPassTierSettingsFreeMasterfileEntry =
	| EventPassTierSettingsFreeDecember2026MasterfileEntry
	| EventPassTierSettingsFreeLiveMasterfileEntry
	| EventPassTierSettingsFreeSynapseMasterfileEntry;

export type EventPassTierSettingsFreeTemplateID = EventPassTierSettingsFreeMasterfileEntry["templateId"];
