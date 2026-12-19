use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LootItem {
    pub count: u64,
    pub stardust: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsolationItems {
    pub loot_item: [LootItem; 1],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnabledTimePeriods {
    pub enabled_end_time: String,
    pub enabled_start_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemEnablementSettings {
    pub enabled_time_periods: [EnabledTimePeriods; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemExpirationSettings {
    pub consolation_items: Option<ConsolationItems>,
    pub emergency_expiration_enabled: Option<bool>,
    pub emergency_expiration_time: Option<String>,
    pub expiration_time: String,
    pub item: String,
    pub item_enablement_settings: Option<ItemEnablementSettings>,
}

crate::masterfile_entry!(ItemExpirationSettingsEntry, ItemExpirationSettingsEntryData, item_expiration_settings: ItemExpirationSettings);
