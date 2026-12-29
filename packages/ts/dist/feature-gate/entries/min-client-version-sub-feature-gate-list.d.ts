// Generated from Pokémon GO masterfile — group "featureGate", split "min-client-version-sub-feature-gate-list", 1 entry.

import type { S } from "../../_utils";
import type { FeatureGate } from "../types";

export type FeatureGateMepBattleDurability = S<
	FeatureGate<
		"MEP_BATTLE_DURABILITY_FEATURE_GATE",
		{
			minClientVersion: "0.437.0";
			rolloutPercentage: 100;
			status: 1;
			subFeatureGateList: [
				{
					name: "MEP_RAID_BATTLE_SUB_GATE";
					rolloutPercentage: 100;
					status: 1;
				},
			];
		}
	>
>;

export type FeatureGateMinClientVersionSubFeatureGateListMasterfileEntry = FeatureGateMepBattleDurability;
