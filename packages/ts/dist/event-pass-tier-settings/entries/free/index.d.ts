// Generated from Pokémon GO masterfile — group "eventPassTierSettings free" entries barrel.

import type { EventPassTierSettingsFreeDecember2026MasterfileEntry } from "./december2026";
import type { EventPassTierSettingsFreeLiveMasterfileEntry } from "./live";

export type * from "./december2026";
export type * from "./live";

export type EventPassTierSettingsFreeMasterfileEntry = EventPassTierSettingsFreeDecember2026MasterfileEntry | EventPassTierSettingsFreeLiveMasterfileEntry;

export type EventPassTierSettingsFreeTemplateID = EventPassTierSettingsFreeMasterfileEntry["templateId"];
