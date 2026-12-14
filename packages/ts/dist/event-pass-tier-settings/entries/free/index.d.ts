// Generated from Pokémon GO masterfile — group "eventPassTierSettings free" entries barrel.

import type { EventPassTierSettingsFreeDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsFreeSynapseMasterfileEntry } from "./synapse";

export type * from "./december2026";
export type * from "./synapse";

export type EventPassTierSettingsFreeMasterfileEntry = EventPassTierSettingsFreeDecember2026MasterfileEntry | EventPassTierSettingsFreeSynapseMasterfileEntry;

export type EventPassTierSettingsFreeTemplateID = EventPassTierSettingsFreeMasterfileEntry["templateId"];
