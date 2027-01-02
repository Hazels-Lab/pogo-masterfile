// Generated from Pokémon GO masterfile — group "featureGate", split "min-client-version", 3 entries.

import type { S } from "../../_utils";
import type { FeatureGate } from "../types";

export type FeatureGateAdvSyncTwo = S<
	FeatureGate<
		"ADV_SYNC_TWO_FEATURE_GATE",
		{
			minClientVersion: "0.429.0";
			rolloutPercentage: 100;
			status: 952347117;
		}
	>
>;
export type FeatureGateGoogleFit = S<
	FeatureGate<
		"GOOGLE_FIT_FEATURE_GATE",
		{
			minClientVersion: "0.439.0";
			rolloutPercentage: 100;
			status: 1989234233;
		}
	>
>;
export type FeatureGateHealthConnect = S<
	FeatureGate<
		"HEALTH_CONNECT_FEATURE_GATE",
		{
			minClientVersion: "0.439.0";
			rolloutPercentage: 100;
			status: 114567190;
		}
	>
>;

export type FeatureGateMinClientVersionMasterfileEntry = FeatureGateAdvSyncTwo | FeatureGateGoogleFit | FeatureGateHealthConnect;
