// Generated from Pokémon GO masterfile — group "friendshipMilestoneSettings", 6 entries (variant aliases).

import type { S } from "../../_utils";
import type { FriendshipMilestoneSettings } from "../types";

export type FriendshipMilestoneSettings0 = S<
	FriendshipMilestoneSettings<
		"FRIENDSHIP_LEVEL_0",
		{
			attackBonusPercentage: 1;
			milestoneXpReward: 1500;
			unlockedTrading: ["REGULAR_IN_POKEDEX"];
		}
	>
>;
export type FriendshipMilestoneSettings1 = S<
	FriendshipMilestoneSettings<
		"FRIENDSHIP_LEVEL_1",
		{
			attackBonusPercentage: 1.06;
			milestoneXpReward: 4500;
			minPointsToReach: 1;
			unlockedTrading: [
				"REGULAR_IN_POKEDEX",
				"SPECIAL_IN_POKEDEX",
				"REGULAR_NON_POKEDEX",
				"REGIONAL_NON_POKEDEX",
				"FORM_NON_POKEDEX",
				"LEGENDARY_NON_POKEDEX",
				"SHINY_NON_POKEDEX",
				"GMAX_NON_POKEDEX",
				"GMAX_IN_POKEDEX",
			];
		}
	>
>;
export type FriendshipMilestoneSettings2 = S<
	FriendshipMilestoneSettings<
		"FRIENDSHIP_LEVEL_2",
		{
			attackBonusPercentage: 1.1;
			milestoneXpReward: 15000;
			minPointsToReach: 7;
			raidBallBonus: 1;
			tradingDiscount: 0.2;
			unlockedLuckyFriendApplicator: true;
			unlockedTrading: [
				"REGULAR_IN_POKEDEX",
				"SPECIAL_IN_POKEDEX",
				"REGULAR_NON_POKEDEX",
				"REGIONAL_NON_POKEDEX",
				"FORM_NON_POKEDEX",
				"LEGENDARY_NON_POKEDEX",
				"SHINY_NON_POKEDEX",
				"GMAX_NON_POKEDEX",
				"GMAX_IN_POKEDEX",
			];
		}
	>
>;
export type FriendshipMilestoneSettings3 = S<
	FriendshipMilestoneSettings<
		"FRIENDSHIP_LEVEL_3",
		{
			attackBonusPercentage: 1.14;
			milestoneXpReward: 75000;
			minPointsToReach: 30;
			raidBallBonus: 2;
			tradingDiscount: 0.92;
			unlockedLuckyFriendApplicator: true;
			unlockedTrading: [
				"REGULAR_IN_POKEDEX",
				"SPECIAL_IN_POKEDEX",
				"REGULAR_NON_POKEDEX",
				"REGIONAL_NON_POKEDEX",
				"FORM_NON_POKEDEX",
				"LEGENDARY_NON_POKEDEX",
				"SHINY_NON_POKEDEX",
				"GMAX_NON_POKEDEX",
				"GMAX_IN_POKEDEX",
			];
		}
	>
>;
export type FriendshipMilestoneSettings4 = S<
	FriendshipMilestoneSettings<
		"FRIENDSHIP_LEVEL_4",
		{
			attackBonusPercentage: 1.2;
			milestoneXpReward: 150000;
			minPointsToReach: 90;
			raidBallBonus: 4;
			tradingDiscount: 0.96;
			unlockedLuckyFriendApplicator: true;
			unlockedTrading: [
				"REGULAR_IN_POKEDEX",
				"SPECIAL_IN_POKEDEX",
				"REGULAR_NON_POKEDEX",
				"REGIONAL_NON_POKEDEX",
				"FORM_NON_POKEDEX",
				"LEGENDARY_NON_POKEDEX",
				"SHINY_NON_POKEDEX",
				"GMAX_NON_POKEDEX",
				"GMAX_IN_POKEDEX",
			];
		}
	>
>;
export type FriendshipMilestoneSettings5 = S<
	FriendshipMilestoneSettings<
		"FRIENDSHIP_LEVEL_5",
		{
			attackBonusPercentage: 1.24;
			milestoneXpReward: 225000;
			minPointsToReach: 90;
			raidBallBonus: 4;
			relativePointsToReach: 90;
			tradingDiscount: 0.96;
			unlockedLuckyFriendApplicator: true;
			unlockedTrading: [
				"REGULAR_IN_POKEDEX",
				"SPECIAL_IN_POKEDEX",
				"REGULAR_NON_POKEDEX",
				"REGIONAL_NON_POKEDEX",
				"FORM_NON_POKEDEX",
				"LEGENDARY_NON_POKEDEX",
				"SHINY_NON_POKEDEX",
				"GMAX_NON_POKEDEX",
				"GMAX_IN_POKEDEX",
			];
		}
	>
>;

export type FriendshipMilestoneSettingsMasterfileEntry =
	| FriendshipMilestoneSettings0
	| FriendshipMilestoneSettings1
	| FriendshipMilestoneSettings2
	| FriendshipMilestoneSettings3
	| FriendshipMilestoneSettings4
	| FriendshipMilestoneSettings5;

export type FriendshipMilestoneSettingsTemplateID = FriendshipMilestoneSettingsMasterfileEntry["templateId"];
