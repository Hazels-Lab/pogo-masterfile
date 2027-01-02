//! Generated from Pokémon GO masterfile — group "featureGate" templateIds.

use crate::{AllVariants, AsStr, FromStrEnum};
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, AllVariants, AsStr, FromStrEnum,
)]
pub enum FeatureGateTemplateId {
    #[serde(rename = "AC_FOREGROUND_CATCH_ENCOUNTER_FEATURE_GATE")]
    AcForegroundCatchEncounterFeatureGate,
    #[serde(rename = "AC_FOREGROUND_CATCH_MAP_FOCUS_FEATURE_GATE")]
    AcForegroundCatchMapFocusFeatureGate,
    #[serde(rename = "AC_FOREGROUND_CATCH_POI_FOCUS_FEATURE_GATE")]
    AcForegroundCatchPoiFocusFeatureGate,
    #[serde(rename = "AC_FOREGROUND_HIDDEN_ICON_FEATURE_GATE_CR")]
    AcForegroundHiddenIconFeatureGateCr,
    #[serde(rename = "AC_LO_BREAD_CHECKS_FEATURE_GATE")]
    AcLoBreadChecksFeatureGate,
    #[serde(rename = "AC_LO_SOC_CHECKS_FEATURE_GATE")]
    AcLoSocChecksFeatureGate,
    #[serde(rename = "ADDRESSABLES_ASSET_LIFETIME_FIX_FEATURE_GATE")]
    AddressablesAssetLifetimeFixFeatureGate,
    #[serde(rename = "ADMIN_GM_NIA_OPS_ONLY_FILTER_AMS_FEATURE_GATE")]
    AdminGmNiaOpsOnlyFilterAmsFeatureGate,
    #[serde(rename = "ADV_SYNC_TWO_FEATURE_GATE")]
    AdvSyncTwoFeatureGate,
    #[serde(rename = "ADVENTURE_EFFECTS_IN_LOBBY_FEATURE_GATE")]
    AdventureEffectsInLobbyFeatureGate,
    #[serde(rename = "ALWAYS_UPDATE_CP_LIMITER_CACHE_FEATURE_GATE_CR")]
    AlwaysUpdateCpLimiterCacheFeatureGateCr,
    #[serde(rename = "AMS_FEATURE_GATE")]
    AmsFeatureGate,
    #[serde(rename = "AMS_FRONTEND_FEATURE_GATE")]
    AmsFrontendFeatureGate,
    #[serde(rename = "APPRAISAL_FEATURE_GATE")]
    AppraisalFeatureGate,
    #[serde(rename = "AR_PHOTO_EMPTY_GROUND_CAPTURE_FEATURE_GATE_CR")]
    ArPhotoEmptyGroundCaptureFeatureGateCr,
    #[serde(rename = "AUTOMATIC_DEVICE_SAFE_ZONE_FEATURE_GATE_CR")]
    AutomaticDeviceSafeZoneFeatureGateCr,
    #[serde(rename = "AVATAR_GLOWING_ARTICLES_OPTIMIZATION_FEATURE_GATE")]
    AvatarGlowingArticlesOptimizationFeatureGate,
    #[serde(rename = "AVATAR_PROP_OPTIMIZATION_FEATURE_GATE")]
    AvatarPropOptimizationFeatureGate,
    #[serde(rename = "AVATAR_STAGE_QUEUED_BUDDY_FEATURE_GATE_CR")]
    AvatarStageQueuedBuddyFeatureGateCr,
    #[serde(rename = "AVATAR_SUBCATEGORY_HEADER_FORCE_REBUILD_OPTIMIZATION_FEATURE_GATE")]
    AvatarSubcategoryHeaderForceRebuildOptimizationFeatureGate,
    #[serde(rename = "BABY_BUDDY_CARRY_POSE_FEATURE_GATE_CR")]
    BabyBuddyCarryPoseFeatureGateCr,
    #[serde(rename = "BADGE_SERVICE_FEATURE_GATE")]
    BadgeServiceFeatureGate,
    #[serde(rename = "BREAD_BATTLE_PREP_UI_FORCE_REBUILD_OPTIMIZATION_FEATURE_GATE")]
    BreadBattlePrepUiForceRebuildOptimizationFeatureGate,
    #[serde(rename = "BUDDY_CANDY_QUEST_PROGRESS_AGGREGATION_FEATURE_GATE_SR")]
    BuddyCandyQuestProgressAggregationFeatureGateSr,
    #[serde(rename = "BUDDY_SCREEN_RENDERER_SLOT_FEATURE_GATE_CR")]
    BuddyScreenRendererSlotFeatureGateCr,
    #[serde(rename = "BUDDY_SWAP_PLAYER_SNAPSHOT_FEATURE_GATE")]
    BuddySwapPlayerSnapshotFeatureGate,
    #[serde(rename = "BULK_HEAL_QUEST_PROGRESS_AGGREGATION_FEATURE_GATE_SR")]
    BulkHealQuestProgressAggregationFeatureGateSr,
    #[serde(rename = "CATCH_LOCATION_PRIVACY_DISPLAY_FEATURE_GATE_CR")]
    CatchLocationPrivacyDisplayFeatureGateCr,
    #[serde(rename = "COMBAT_ACCEPTED_TURN_SWAP_SUPPRESSION_FEATURE_GATE_CR")]
    CombatAcceptedTurnSwapSuppressionFeatureGateCr,
    #[serde(rename = "COMBAT_RANK_BADGE_CURRENT_SEASON_CHECK_FEATURE_GATE_CR")]
    CombatRankBadgeCurrentSeasonCheckFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_ALLOW_LATE_SIMULTANEOUS_IBFC_FEATURE_GATE_CR")]
    CombatVnextAllowLateSimultaneousIbfcFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_CLEAR_INPUT_BUFFER_ON_FAINTS_FEATURE_GATE_CR")]
    CombatVnextClearInputBufferOnFaintsFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_FIX_FLASHING_CM_BUTTONS_FEATURE_GATE_CR")]
    CombatVnextFixFlashingCmButtonsFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_HIDE_CHARGE_MOVE_ICONS_ON_FORM_CHANGE_FEATURE_GATE_CR")]
    CombatVnextHideChargeMoveIconsOnFormChangeFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_INITIALIZE_BD_LAST_FEATURE_GATE")]
    CombatVnextInitializeBdLastFeatureGate,
    #[serde(rename = "COMBAT_VNEXT_PLAY_MISSED_FM_FEATURE_GATE")]
    CombatVnextPlayMissedFmFeatureGate,
    #[serde(rename = "COMBAT_VNEXT_PRESERVE_ADDRESSABLE_DIRT_MATERIAL_BUG_FIX_FEATURE_GATE")]
    CombatVnextPreserveAddressableDirtMaterialBugFixFeatureGate,
    #[serde(rename = "COMBAT_VNEXT_PRESERVE_PENDING_ACTIONS_ON_FORCE_SWAP_FEATURE_GATE_CR")]
    CombatVnextPreservePendingActionsOnForceSwapFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_REACT_TO_SHIELD_ACTION_RESPONSE_FEATURE_GATE_CR")]
    CombatVnextReactToShieldActionResponseFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_RECOVER_SAME_POKEMON_AFTER_PREDICTED_KO_FEATURE_GATE_CR")]
    CombatVnextRecoverSamePokemonAfterPredictedKoFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_RELOAD_NAMEPLATE_ON_CP_CHANGE_FEATURE_GATE_CR")]
    CombatVnextReloadNameplateOnCpChangeFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_SHOW_MINIOR_IBFC_TOASTS_FEATURE_GATE")]
    CombatVnextShowMiniorIbfcToastsFeatureGate,
    #[serde(rename = "COMBAT_VNEXT_STAT_CHANGE_BATCHING_FEATURE_GATE")]
    CombatVnextStatChangeBatchingFeatureGate,
    #[serde(rename = "COMBAT_VNEXT_SUPPRESS_FM_AT_CM_SCREEN_POINT_FIX_FEATURE_GATE_CR")]
    CombatVnextSuppressFmAtCmScreenPointFixFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_TRIGGER_SIMULTANEOUS_IBFC_ON_LATE_CINEMATIC_FEATURE_GATE_CR")]
    CombatVnextTriggerSimultaneousIbfcOnLateCinematicFeatureGateCr,
    #[serde(rename = "COMBAT_VNEXT_USE_NON_BLOCKING_PARAM_FOR_CINEMATICS")]
    CombatVnextUseNonBlockingParamForCinematics,
    #[serde(rename = "COMBAT_VNEXT_USE_SYNCHRONIZED_FORM_FOR_CAMERA_SCALE_FEATURE_GATE")]
    CombatVnextUseSynchronizedFormForCameraScaleFeatureGate,
    #[serde(rename = "COMPASS_CLICKABLE_FIX_FEATURE_GATE_CR")]
    CompassClickableFixFeatureGateCr,
    #[serde(rename = "COMPASS_SORTING_ORDER_FIX_FEATURE_GATE")]
    CompassSortingOrderFixFeatureGate,
    #[serde(rename = "CONDITION_STRING_FEATURE_GATE_CR")]
    ConditionStringFeatureGateCr,
    #[serde(rename = "CUTSCENE_DISMISS_WAITS_FOR_PLAYED_STATE_FEATURE_GATE_CR")]
    CutsceneDismissWaitsForPlayedStateFeatureGateCr,
    #[serde(rename = "DAILY_ENCOUNTER_GENERATION_CONTEXT_FEATURE_GATE")]
    DailyEncounterGenerationContextFeatureGate,
    #[serde(rename = "DELETE_LEGACY_BATTLE_LOGS_FEATURE_GATE_CR")]
    DeleteLegacyBattleLogsFeatureGateCr,
    #[serde(rename = "DEPRECATE_VERIFY_ELIGIBILITY_FEATURE_GATE")]
    DeprecateVerifyEligibilityFeatureGate,
    #[serde(rename = "DERIVED_CULLING_MASK_FEATURE_GATE_CR")]
    DerivedCullingMaskFeatureGateCr,
    #[serde(rename = "DETAIL_RENDERER_DUPLICATE_MODELS_FEATURE_GATE")]
    DetailRendererDuplicateModelsFeatureGate,
    #[serde(rename = "DISABLE_LEGACY_NEARBY_POKEMON_FEATURE_GATE")]
    DisableLegacyNearbyPokemonFeatureGate,
    #[serde(rename = "DISABLE_SHADOW_FUSE_FEATURE_GATE_SR")]
    DisableShadowFuseFeatureGateSr,
    #[serde(rename = "DISABLED_CAM_REUSE_DEPTH_TEXTURE_FEATURE_GATE")]
    DisabledCamReuseDepthTextureFeatureGate,
    #[serde(rename = "DISMISS_POKEDEX_ON_ADVENTURE_EFFECT_FEATURE_GATE")]
    DismissPokedexOnAdventureEffectFeatureGate,
    #[serde(rename = "DMAX_GACHA_SYSTEM_REMOVAL_FEATURE_GATE")]
    DmaxGachaSystemRemovalFeatureGate,
    #[serde(rename = "DYNAMIC_REWARD_ARROW_PADDING_FEATURE_GATE_CR")]
    DynamicRewardArrowPaddingFeatureGateCr,
    #[serde(rename = "EGAD_STORAGE_UPGRADE_CHECKMARK_FEATURE_GATE_CR")]
    EgadStorageUpgradeCheckmarkFeatureGateCr,
    #[serde(rename = "ENABLE_NEARBY_POKEMON_SNAPSHOT_FEATURE_GATE")]
    EnableNearbyPokemonSnapshotFeatureGate,
    #[serde(rename = "ENABLE_NEARBY_POKEMON_SNAPSHOT_REQUEST_FEATURE_GATE")]
    EnableNearbyPokemonSnapshotRequestFeatureGate,
    #[serde(rename = "ENABLE_PVP_CHALLENGE_SPANNER_FEATURE_GATE")]
    EnablePvpChallengeSpannerFeatureGate,
    #[serde(rename = "ENHANCED_CURRENCY_OVERFLOW_STARDUST_FEATURE_GATE")]
    EnhancedCurrencyOverflowStardustFeatureGate,
    #[serde(rename = "EVENT_PASS_BONUS_MILESTONE_SEPARATION_FEATURE_GATE")]
    EventPassBonusMilestoneSeparationFeatureGate,
    #[serde(rename = "EVENT_PASS_BONUS_QUEST_NO_COLLAPSE_FEATURE_GATE_CR")]
    EventPassBonusQuestNoCollapseFeatureGateCr,
    #[serde(rename = "EVENT_PASS_BUSH_FEATURE_GATE_CR")]
    EventPassBushFeatureGateCr,
    #[serde(rename = "EVENT_PASS_ENCOUNTER_LOAD_TRANSITION_FEATURE_GATE_CR")]
    EventPassEncounterLoadTransitionFeatureGateCr,
    #[serde(rename = "EVENT_PASS_ENCOUNTER_RETENTION_FEATURE_GATE_SR")]
    EventPassEncounterRetentionFeatureGateSr,
    #[serde(rename = "EVENT_PASS_MISSING_TIER_PROTECTION_FEATURE_GATE_SR")]
    EventPassMissingTierProtectionFeatureGateSr,
    #[serde(rename = "EVENT_PASS_WIDGET_FORCE_REBUILD_OPTIMIZATION_FEATURE_GATE")]
    EventPassWidgetForceRebuildOptimizationFeatureGate,
    #[serde(rename = "EVENT_TICKET_DATETIME_RANGE_FEATURE_GATE")]
    EventTicketDatetimeRangeFeatureGate,
    #[serde(rename = "EXPIRE_MINUTE_STRING_FEATURE_GATE_CR")]
    ExpireMinuteStringFeatureGateCr,
    #[serde(rename = "FIX_EVENT_MAP_BLACK_FLASH_FEATURE_GATE_CR")]
    FixEventMapBlackFlashFeatureGateCr,
    #[serde(rename = "FORT_SEARCH_TIME_TRAVEL_FEATURE_GATE_SR")]
    FortSearchTimeTravelFeatureGateSr,
    #[serde(rename = "FORT_STABLE_DATA_DIFFING_FEATURE_GATE")]
    FortStableDataDiffingFeatureGate,
    #[serde(rename = "FRIEND_PAGE_BB_UI_FEATURE_GATE_CR")]
    FriendPageBbUiFeatureGateCr,
    #[serde(rename = "FRIENDSHIP_LEVEL_PAGE_REFRESH_FEATURE_GATE")]
    FriendshipLevelPageRefreshFeatureGate,
    #[serde(rename = "GARBAGE_COLLECT_INCREMENTAL_FEATURE_GATE")]
    GarbageCollectIncrementalFeatureGate,
    #[serde(rename = "GET_GMT_ANALYSIS_FOR_PLAYER_FEATURE_GATE")]
    GetGmtAnalysisForPlayerFeatureGate,
    #[serde(rename = "GIFT_RECIPIENT_EVENT_BADGE_OWNERSHIP_FEATURE_GATE_SR")]
    GiftRecipientEventBadgeOwnershipFeatureGateSr,
    #[serde(rename = "GLOBAL_CHALLENGE_BONUSES_MODAL_SHOWN_FEATURE_GATE_CR")]
    GlobalChallengeBonusesModalShownFeatureGateCr,
    #[serde(rename = "GMO_WILD_POKEMON_S2_LOCATION_FEATURE_GATE")]
    GmoWildPokemonS2LocationFeatureGate,
    #[serde(rename = "GMO_WILD_POKEMON_S2_LOCATION_SERVER_FEATURE_GATE")]
    GmoWildPokemonS2LocationServerFeatureGate,
    #[serde(rename = "GOOGLE_FIT_FEATURE_GATE")]
    GoogleFitFeatureGate,
    #[serde(rename = "GRANT_CHECK_IN_BADGE_WITHOUT_REWARDS_FEATURE_GATE")]
    GrantCheckInBadgeWithoutRewardsFeatureGate,
    #[serde(rename = "GYM_DEFAULT_RAID_LEVEL_FEATURE_GATE")]
    GymDefaultRaidLevelFeatureGate,
    #[serde(rename = "GYM_SPRITE_FIX_FEATURE_GATE")]
    GymSpriteFixFeatureGate,
    #[serde(rename = "HEALTH_CONNECT_FEATURE_GATE")]
    HealthConnectFeatureGate,
    #[serde(rename = "HIDE_UI_IN_MINIOR_IBFC_FEATURE_GATE")]
    HideUiInMiniorIbfcFeatureGate,
    #[serde(rename = "I18N_THROTTLE_REMOTE_LOADS_FEATURE_GATE_CR")]
    I18nThrottleRemoteLoadsFeatureGateCr,
    #[serde(rename = "IGNORE_DISPLAY_IBFC_STAT_MODIFIER_FEATURE_GATE")]
    IgnoreDisplayIbfcStatModifierFeatureGate,
    #[serde(rename = "IMMERSIVE_CATCH_SUMMARY_FEATURE_GATE")]
    ImmersiveCatchSummaryFeatureGate,
    #[serde(rename = "IMPERSONATION_STAT_SYNC_FEATURE_GATE_SR")]
    ImpersonationStatSyncFeatureGateSr,
    #[serde(rename = "INCIDENT_VICTORY_MARK_COMPLETE_FEATURE_GATE_CR")]
    IncidentVictoryMarkCompleteFeatureGateCr,
    #[serde(rename = "ITEM_USE_SORT_CONTEXT_FEATURE_GATE")]
    ItemUseSortContextFeatureGate,
    #[serde(rename = "LEGACY_TAPPABLE_QUEST_PROGRESS_AGGREGATION_FEATURE_GATE_SR")]
    LegacyTappableQuestProgressAggregationFeatureGateSr,
    #[serde(rename = "LOCATION_CARD_BACKGROUNDS_FEATURE_GATE")]
    LocationCardBackgroundsFeatureGate,
    #[serde(rename = "LOCATION_CARD_BACKGROUNDS_RENDERER_FEATURE_GATE")]
    LocationCardBackgroundsRendererFeatureGate,
    #[serde(rename = "LOCATION_CARD_ROLL_FEATURE_GATE")]
    LocationCardRollFeatureGate,
    #[serde(rename = "LUCKY_TRADE_NEW_STRINGS_FEATURE_GATE")]
    LuckyTradeNewStringsFeatureGate,
    #[serde(rename = "MAP_BACKGROUND_THREAD_PROCESSING_FEATURE_GATE")]
    MapBackgroundThreadProcessingFeatureGate,
    #[serde(rename = "MAP_EFFECT_PRIORITY_FEATURE_GATE_CR")]
    MapEffectPriorityFeatureGateCr,
    #[serde(rename = "MAP_HOTSPOT_OPTIMIZATIONS_FEATURE_GATE_CR")]
    MapHotspotOptimizationsFeatureGateCr,
    #[serde(rename = "MAP_POKEMON_DISPOSE_CLEANUP_FEATURE_GATE_CR")]
    MapPokemonDisposeCleanupFeatureGateCr,
    #[serde(rename = "MAP_POKEMON_RINGS_FEATURE_GATE")]
    MapPokemonRingsFeatureGate,
    #[serde(rename = "MASKED_GPU_PANEL_STYLE_FEATURE_GATE_CR")]
    MaskedGpuPanelStyleFeatureGateCr,
    #[serde(rename = "MATERIAL_OVERRIDE_ENTRY_CHECKER_CACHE_FEATURE_GATE_CR")]
    MaterialOverrideEntryCheckerCacheFeatureGateCr,
    #[serde(rename = "MAX_BATTLE_INVITE_BOSS_SPRITE_FIX_FEATURE_GATE_CR")]
    MaxBattleInviteBossSpriteFixFeatureGateCr,
    #[serde(rename = "MEETUP_REMINDER_NOTIFICATIONS_FEATURE_GATE")]
    MeetupReminderNotificationsFeatureGate,
    #[serde(rename = "MEMORY_CLEANUP_FEATURE_GATE")]
    MemoryCleanupFeatureGate,
    #[serde(rename = "MEP_BATTLE_DURABILITY_FEATURE_GATE")]
    MepBattleDurabilityFeatureGate,
    #[serde(rename = "MEP_BATTLE_DURABILITY_TRACKING_RECORD_FEATURE_GATE")]
    MepBattleDurabilityTrackingRecordFeatureGate,
    #[serde(rename = "MICHELIN_MAP_GYM_HEART_REMOVAL_FEATURE_GATE")]
    MichelinMapGymHeartRemovalFeatureGate,
    #[serde(rename = "MICHELIN_MAP_LURE_BOTTOM_RING_REMOVAL_FEATURE_GATE")]
    MichelinMapLureBottomRingRemovalFeatureGate,
    #[serde(rename = "MICHELIN_MAP_NEW_BATTLE_TOPPER_FEATURE_GATE")]
    MichelinMapNewBattleTopperFeatureGate,
    #[serde(rename = "MICHELIN_MAP_POKEMON_ATTRACTANT_FOG_FEATURE_GATE")]
    MichelinMapPokemonAttractantFogFeatureGate,
    #[serde(rename = "MICHELIN_MAP_POKESTOP_SPUN_CONTRAST_UP_FEATURE_GATE")]
    MichelinMapPokestopSpunContrastUpFeatureGate,
    #[serde(rename = "MICHELIN_MAP_ZYGARDE_CELL_REWARD_FEATURE_GATE")]
    MichelinMapZygardeCellRewardFeatureGate,
    #[serde(rename = "MICHELIN_NEW_WEATHER_BOOST_RING_FEATURE_GATE")]
    MichelinNewWeatherBoostRingFeatureGate,
    #[serde(rename = "MICHELIN_WEATHER_BOOST_QUEST_TUTORIAL_FEATURE_GATE")]
    MichelinWeatherBoostQuestTutorialFeatureGate,
    #[serde(rename = "NEARBY_MENU_RSVP_ROUTE_FIX_FEATURE_GATE_CR")]
    NearbyMenuRsvpRouteFixFeatureGateCr,
    #[serde(rename = "NEARBY_SILHOUTTE_FORM_FEATURE_GATE_SR")]
    NearbySilhoutteFormFeatureGateSr,
    #[serde(rename = "NEUTRAL_AVATAR_SHOP_ITEM_FORCE_REBUILD_OPTIMIZATION_FEATURE_GATE")]
    NeutralAvatarShopItemForceRebuildOptimizationFeatureGate,
    #[serde(rename = "NPC_GIFT_AUTO_CLAIM_FEATURE_GATE")]
    NpcGiftAutoClaimFeatureGate,
    #[serde(rename = "PAIRED_DEVICE_HELP_FEATURE_GATE")]
    PairedDeviceHelpFeatureGate,
    #[serde(rename = "PERSISTED_INVENTORY_SNAPSHOT")]
    PersistedInventorySnapshot,
    #[serde(rename = "PHONE_BOOTH_LATE_SPAWN_FEATURE_GATE_CR")]
    PhoneBoothLateSpawnFeatureGateCr,
    #[serde(rename = "PHOTOBOMB_TIME_PORTAL_FUTURE_FEATURE_GATE_SR")]
    PhotobombTimePortalFutureFeatureGateSr,
    #[serde(rename = "PHOTOBOMB_TIME_TRAVEL_FEATURE_GATE_SR")]
    PhotobombTimeTravelFeatureGateSr,
    #[serde(rename = "PLAY_POKEMON_POOL_REUSE_FEATURE_GATE_CR")]
    PlayPokemonPoolReuseFeatureGateCr,
    #[serde(rename = "PLAYER_ENCOUNTER_RANDOMIZATION_SALT_FEATURE_GATE")]
    PlayerEncounterRandomizationSaltFeatureGate,
    #[serde(rename = "PLAYER_PROFILE_SCALE_FEATURE_GATE_CR")]
    PlayerProfileScaleFeatureGateCr,
    #[serde(rename = "POKEDEX_DEFENDER_GYM_FIX_FEATURE_GATE")]
    PokedexDefenderGymFixFeatureGate,
    #[serde(rename = "POKEDEX_GENDER_FORM_CAPTURE_FIX_FEATURE_GATE_CR")]
    PokedexGenderFormCaptureFixFeatureGateCr,
    #[serde(rename = "POKEDEX_REGION_MATERIAL_MEMORY_LEAK_FIX_FEATURE_GATE_CR")]
    PokedexRegionMaterialMemoryLeakFixFeatureGateCr,
    #[serde(rename = "POKEDEX_SCROLLING_FIX_FEATURE_GATE")]
    PokedexScrollingFixFeatureGate,
    #[serde(rename = "POKEMON_INVENTORY_BULK_SCROLL_ANCHOR_FEATURE_GATE_CR")]
    PokemonInventoryBulkScrollAnchorFeatureGateCr,
    #[serde(rename = "POKEMON_INVENTORY_LONG_HOLD_DUPLICATE_FAVORITE_FEATURE_GATE_CR")]
    PokemonInventoryLongHoldDuplicateFavoriteFeatureGateCr,
    #[serde(rename = "POKEMON_NAME_CHIP_FEATURE_GATE")]
    PokemonNameChipFeatureGate,
    #[serde(rename = "POLL_SPAWNABLE_POKEMON_WAIT_FOR_LOCATION_FEATURE_GATE_CR")]
    PollSpawnablePokemonWaitForLocationFeatureGateCr,
    #[serde(rename = "POOL_TRIMMER_FEATURE_GATE")]
    PoolTrimmerFeatureGate,
    #[serde(rename = "POWER_SPOT_TOPPER_HEIGHT_FIX_FEATURE_GATE_CR")]
    PowerSpotTopperHeightFixFeatureGateCr,
    #[serde(rename = "PRIVATE_MAX_LOBBIES_FEATURE_GATE")]
    PrivateMaxLobbiesFeatureGate,
    #[serde(rename = "PROFILE_BACKGROUND_STATE_ON_OPEN_FEATURE_GATE_CR")]
    ProfileBackgroundStateOnOpenFeatureGateCr,
    #[serde(rename = "PROFILE_FTUE_REWARDS_BANNER_RECHECK_FEATURE_GATE")]
    ProfileFtueRewardsBannerRecheckFeatureGate,
    #[serde(rename = "PROFILE_KEEP_SCROLL_ON_REFRESH_FEATURE_GATE_CR")]
    ProfileKeepScrollOnRefreshFeatureGateCr,
    #[serde(rename = "PVP_CHALLENGE_CONFIRMATION_LOCK_FEATURE_GATE_CR")]
    PvpChallengeConfirmationLockFeatureGateCr,
    #[serde(rename = "QUEST_DESC_OVERRIDE_FEATURE_GATE_CR")]
    QuestDescOverrideFeatureGateCr,
    #[serde(rename = "QUEST_PROGRESS_AGGREGATION_FEATURE_GATE_SR")]
    QuestProgressAggregationFeatureGateSr,
    #[serde(rename = "QUEST_TOTAL_DAYS_CATCH_RESULT_FIX_FEATURE_GATE")]
    QuestTotalDaysCatchResultFixFeatureGate,
    #[serde(rename = "QUICK_MEGA_CLOSE_POPUPS_WITH_FLOW_FEATURE_GATE_CR")]
    QuickMegaClosePopupsWithFlowFeatureGateCr,
    #[serde(rename = "QUICK_SHOP_MORE_OPENS_COINS_FEATURE_GATE_CR")]
    QuickShopMoreOpensCoinsFeatureGateCr,
    #[serde(rename = "QUICK_SHOP_SEPARATE_BUNDLE_SUPPORT_FEATURE_GATE_CR")]
    QuickShopSeparateBundleSupportFeatureGateCr,
    #[serde(rename = "RAID_DOUBLE_COMPLETION_FIX_FEATURE_GATE_CR")]
    RaidDoubleCompletionFixFeatureGateCr,
    #[serde(rename = "RAID_LOBBY_FULL_EARLY_START_CATCHUP_FEATURE_GATE")]
    RaidLobbyFullEarlyStartCatchupFeatureGate,
    #[serde(rename = "RAID_ORANGE_LOBBY_REWARDS_FLOW_FEATURE_GATE_CR")]
    RaidOrangeLobbyRewardsFlowFeatureGateCr,
    #[serde(rename = "RAID_RSVP_REMOTE_JOIN_FIX_FEATURE_GATE_CR")]
    RaidRsvpRemoteJoinFixFeatureGateCr,
    #[serde(rename = "RAIDCOIN_MATERIAL_MEMORY_LEAK_FIX_FEATURE_GATE_CR")]
    RaidcoinMaterialMemoryLeakFixFeatureGateCr,
    #[serde(rename = "RANDOM_OWNED_FEATURED_STICKER_ICON_FEATURE_GATE_CR")]
    RandomOwnedFeaturedStickerIconFeatureGateCr,
    #[serde(rename = "RARE_CANDY_CONVERSION_CURRENT_COUNTS_FEATURE_GATE_CR")]
    RareCandyConversionCurrentCountsFeatureGateCr,
    #[serde(rename = "REAPPLY_MATERIAL_STATE_DELEGATE_CACHE_FEATURE_GATE_CR")]
    ReapplyMaterialStateDelegateCacheFeatureGateCr,
    #[serde(rename = "REGISTER_DEVICE_FEATURE_GATE")]
    RegisterDeviceFeatureGate,
    #[serde(rename = "REMOTE_RAID_INVITE_NO_PASS_FIX_FEATURE_GATE_CR")]
    RemoteRaidInviteNoPassFixFeatureGateCr,
    #[serde(rename = "REMOTE_TRADE_IMPROVEMENTS_FEATURE_GATE")]
    RemoteTradeImprovementsFeatureGate,
    #[serde(rename = "REMOTE_TRADE_SPEED_GIFT_FIX_FEATURE_GATE")]
    RemoteTradeSpeedGiftFixFeatureGate,
    #[serde(rename = "REMOVE_UNUSED_ROCKET_HIDEOUT_DECORATIONS_FEATURE_GATE_CR")]
    RemoveUnusedRocketHideoutDecorationsFeatureGateCr,
    #[serde(rename = "REPLAY_SB_VFX_FEATURE_GATE_CR")]
    ReplaySbVfxFeatureGateCr,
    #[serde(rename = "ROUTE_DETAILS_RESTORE_GROUND_DISC_FEATURE_GATE_CR")]
    RouteDetailsRestoreGroundDiscFeatureGateCr,
    #[serde(rename = "ROUTE_TIME_TRAVEL_FEATURE_GATE_SR")]
    RouteTimeTravelFeatureGateSr,
    #[serde(rename = "ROUTE_TRAVEL_QUEST_PROGRESS_AGGREGATION_FEATURE_GATE_SR")]
    RouteTravelQuestProgressAggregationFeatureGateSr,
    #[serde(rename = "RUN_CELL_UPDATES_BACKGROUND_THREAD_PROCESSING_FEATURE_GATE")]
    RunCellUpdatesBackgroundThreadProcessingFeatureGate,
    #[serde(rename = "SANITIZE_ADVENTURE_EFFECT_SERVER_ONLY_FIELDS_FEATURE_GATE")]
    SanitizeAdventureEffectServerOnlyFieldsFeatureGate,
    #[serde(rename = "SAVE_PLAYER_SNAPSHOT_IMMEDIATE_REASON_FEATURE_GATE")]
    SavePlayerSnapshotImmediateReasonFeatureGate,
    #[serde(rename = "SAVED_PARTY_OWN_LEAGUE_FEATURE_GATE_CR")]
    SavedPartyOwnLeagueFeatureGateCr,
    #[serde(rename = "SCHEDULER_CALLBACK_ALLOCATIONS_FEATURE_GATE")]
    SchedulerCallbackAllocationsFeatureGate,
    #[serde(rename = "SCROLLABLE_MODAL_LAYOUT_FEATURE_GATE_CR")]
    ScrollableModalLayoutFeatureGateCr,
    #[serde(rename = "SKIP_ZERO_LEVEL_BADGES_FEATURE_GATE_SR")]
    SkipZeroLevelBadgesFeatureGateSr,
    #[serde(rename = "SOFT_SFIDA_ALERT_UPDATE_FEATURE_GATE")]
    SoftSfidaAlertUpdateFeatureGate,
    #[serde(rename = "SOFT_SFIDA_PAST_DAY_RECAP_FEATURE_GATE_CR")]
    SoftSfidaPastDayRecapFeatureGateCr,
    #[serde(rename = "SOFT_SFIDA_WIDGET_BACKGROUND_COLOR_FEATURE_GATE")]
    SoftSfidaWidgetBackgroundColorFeatureGate,
    #[serde(rename = "SPATIAL_DISCOVERY_FEATURE_GATE")]
    SpatialDiscoveryFeatureGate,
    #[serde(rename = "SPECIAL_BACKGROUND_RENDER_TEXTURE_FEATURE_GATE_CR")]
    SpecialBackgroundRenderTextureFeatureGateCr,
    #[serde(rename = "STAMP_RALLY_MINI_GAME_ANIMATION_LOCK_FIX_FEATURE_GATE")]
    StampRallyMiniGameAnimationLockFixFeatureGate,
    #[serde(rename = "STAMP_RALLY_MINI_GAME_COMPLETED_TEXT_FIX_FEATURE_GATE_CR")]
    StampRallyMiniGameCompletedTextFixFeatureGateCr,
    #[serde(rename = "STAMP_RALLY_TIME_TRAVEL_SERVER_FEATURE_GATE")]
    StampRallyTimeTravelServerFeatureGate,
    #[serde(rename = "TGR_NO_LOCATION_EXIT_FEATURE_GATE_CR")]
    TgrNoLocationExitFeatureGateCr,
    #[serde(rename = "THEME_CONFIG_CACHE_FEATURE_GATE_CR")]
    ThemeConfigCacheFeatureGateCr,
    #[serde(rename = "TIME_TRAVEL_POWERSPOT_SCHEDULING_FEATURE_GATE_SR")]
    TimeTravelPowerspotSchedulingFeatureGateSr,
    #[serde(rename = "TODAY_VIEW_INNER_TAB_EQUAL_WIDTH_FEATURE_GATE_CR")]
    TodayViewInnerTabEqualWidthFeatureGateCr,
    #[serde(rename = "TODAY_VIEW_INNER_TABS_HEADER_FEATURE_GATE")]
    TodayViewInnerTabsHeaderFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_CLAIM_RERENDER_FEATURE_GATE")]
    TodayViewV3ClaimRerenderFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_COLLAPSE_REDRAW_FEATURE_GATE")]
    TodayViewV3CollapseRedrawFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_DEFERRED_TAB_LOAD_FEATURE_GATE")]
    TodayViewV3DeferredTabLoadFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_GO_PASS_KEEP_SELECTED_PASS_FEATURE_GATE_CR")]
    TodayViewV3GoPassKeepSelectedPassFeatureGateCr,
    #[serde(rename = "TODAY_VIEW_V3_GO_PASS_NEIGHBOR_PRELOAD_FEATURE_GATE_CR")]
    TodayViewV3GoPassNeighborPreloadFeatureGateCr,
    #[serde(rename = "TODAY_VIEW_V3_IN_PLACE_REDRAW_FEATURE_GATE_CR")]
    TodayViewV3InPlaceRedrawFeatureGateCr,
    #[serde(rename = "TODAY_VIEW_V3_INCREMENTAL_CLEANUP_FEATURE_GATE")]
    TodayViewV3IncrementalCleanupFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_LAZY_PAGE_BUILD_FEATURE_GATE_CR")]
    TodayViewV3LazyPageBuildFeatureGateCr,
    #[serde(rename = "TODAY_VIEW_V3_LOAD_PRESENTATION_FEATURE_GATE")]
    TodayViewV3LoadPresentationFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_MULTI_PAGE_GO_PASS_FEATURE_GATE")]
    TodayViewV3MultiPageGoPassFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_SWIPE_GUARD_FEATURE_GATE")]
    TodayViewV3SwipeGuardFeatureGate,
    #[serde(rename = "TODAY_VIEW_V3_TAB_RESTORE_FEATURE_GATE")]
    TodayViewV3TabRestoreFeatureGate,
    #[serde(rename = "TRANSFER_FEATURE_GATE")]
    TransferFeatureGate,
    #[serde(rename = "TUTORIAL_COLLISION_FIXES_FEATURE_GATE")]
    TutorialCollisionFixesFeatureGate,
    #[serde(rename = "UNCOSTUMED_OVERRIDE_FEATURE_GATE_CR")]
    UncostumedOverrideFeatureGateCr,
    #[serde(rename = "UNEVEN_GROUND_SHADOW_PROJECTION_FEATURE_GATE_CR")]
    UnevenGroundShadowProjectionFeatureGateCr,
    #[serde(rename = "UNIFIED_SKU_FEATURE_GATE")]
    UnifiedSkuFeatureGate,
    #[serde(rename = "USE_ACCURATE_MODEL_SCALE_FEATURE_GATE_CR")]
    UseAccurateModelScaleFeatureGateCr,
    #[serde(rename = "USE_CURRENT_CP_FOR_DOWNSCALING_FEATURE_GATE_SR")]
    UseCurrentCpForDownscalingFeatureGateSr,
    #[serde(rename = "USE_DOWNSCALING_BY_DEFAULT_FEATURE_GATE_CR")]
    UseDownscalingByDefaultFeatureGateCr,
    #[serde(rename = "USE_HALF_LEVELS_FOR_CP_LIMITER_FEATURE_GATE")]
    UseHalfLevelsForCpLimiterFeatureGate,
    #[serde(rename = "USE_REWORKED_PVP_NAMEPLATE_FEATURE_GATE_CR")]
    UseReworkedPvpNameplateFeatureGateCr,
    #[serde(rename = "VNEXT_CAMERA_CONTROLLER_CACHE_FORM_FEATURE_GATE_CR")]
    VnextCameraControllerCacheFormFeatureGateCr,
    #[serde(rename = "VNEXT_COMPLETE_THE_BUFFERED_PROMISE_FEATURE_GATE_CR")]
    VnextCompleteTheBufferedPromiseFeatureGateCr,
    #[serde(rename = "VNEXT_FAST_ATTACK_INPUT_TYPE_FEATURE_GATE")]
    VnextFastAttackInputTypeFeatureGate,
    #[serde(rename = "VNEXT_FIX_HANGING_ERROR_PROMISES_FEATURE_GATE")]
    VnextFixHangingErrorPromisesFeatureGate,
    #[serde(rename = "VNEXT_RAPID_FIRE_FAST_ATTACK_EFFECTS_FEATURE_GATE_CR")]
    VnextRapidFireFastAttackEffectsFeatureGateCr,
    #[serde(rename = "WAIT_FOR_DOWNSCALED_STATS_BEFORE_ENTER_STATE_FEATURE_GATE")]
    WaitForDownscaledStatsBeforeEnterStateFeatureGate,
    #[serde(rename = "WAYFARER_SUBMIT_LINKOUT_FEATURE_GATE")]
    WayfarerSubmitLinkoutFeatureGate,
    #[serde(rename = "ZYGARDE_CELL_REWARD_CELL_CAP_FEATURE_GATE_SR")]
    ZygardeCellRewardCellCapFeatureGateSr,
    #[serde(rename = "ZYGARDE_CELL_REWARD_QUEST_FIX_FEATURE_GATE_SR")]
    ZygardeCellRewardQuestFixFeatureGateSr,
}
