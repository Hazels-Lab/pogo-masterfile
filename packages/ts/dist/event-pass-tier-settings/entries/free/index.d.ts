// Generated from Pokémon GO masterfile — group "eventPassTierSettings free" entries barrel.

import type { EventPassTierSettingsFreeDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsFreeLiveMasterfileEntry } from "./live";
import type { EventPassTierSettingsFreeNovember2026MasterfileEntry } from "./november2026";
import type { EventPassTierSettingsFreeTwilightMasterfileEntry } from "./twilight";

export type * from "./december2026";
export type * from "./live";
export type * from "./november2026";
export type * from "./twilight";

export type EventPassTierSettingsFreeMasterfileEntry =
	| EventPassTierSettingsFreeDecember2026MasterfileEntry
	| EventPassTierSettingsFreeLiveMasterfileEntry
	| EventPassTierSettingsFreeNovember2026MasterfileEntry
	| EventPassTierSettingsFreeTwilightMasterfileEntry;

export type EventPassTierSettingsFreeTemplateID = EventPassTierSettingsFreeMasterfileEntry["templateId"];
