// Generated from Pokémon GO masterfile — group "combatMove", split "rock", 13 entries.

import type { S } from "../../_utils";
import type { CombatMove } from "../types";

export type CombatMoveV0032MoveStoneEdge = S<
	CombatMove<
		"COMBAT_V0032_MOVE_STONE_EDGE",
		{
			energyDelta: -55;
			power: 100;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "STONE_EDGE";
			vfxName: "stone_edge";
		}
	>
>;
export type CombatMoveV0062MoveAncientPower = S<
	CombatMove<
		"COMBAT_V0062_MOVE_ANCIENT_POWER",
		{
			buffs: {
				attackerAttackStatStageChange: 1;
				attackerDefenseStatStageChange: 1;
				buffActivationChance: 0.1;
			};
			energyDelta: -45;
			power: 60;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ANCIENT_POWER";
			vfxName: "ancient_power";
		}
	>
>;
export type CombatMoveV0063MoveRockTomb = S<
	CombatMove<
		"COMBAT_V0063_MOVE_ROCK_TOMB",
		{
			buffs: {
				buffActivationChance: 1;
				targetAttackStatStageChange: -1;
			};
			energyDelta: -50;
			power: 75;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ROCK_TOMB";
			vfxName: "rock_tomb";
		}
	>
>;
export type CombatMoveV0064MoveRockSlide = S<
	CombatMove<
		"COMBAT_V0064_MOVE_ROCK_SLIDE",
		{
			energyDelta: -40;
			power: 70;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ROCK_SLIDE";
			vfxName: "rock_slide";
		}
	>
>;
export type CombatMoveV0065MovePowerGem = S<
	CombatMove<
		"COMBAT_V0065_MOVE_POWER_GEM",
		{
			energyDelta: -50;
			power: 85;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "POWER_GEM";
			vfxName: "power_gem";
		}
	>
>;
export type CombatMoveV0227MoveRockThrowFast = S<
	CombatMove<
		"COMBAT_V0227_MOVE_ROCK_THROW_FAST",
		{
			durationTurns: 1;
			energyDelta: 4;
			power: 8;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ROCK_THROW_FAST";
			vfxName: "rock_throw_fast";
		}
	>
>;
export type CombatMoveV0259MoveRockBlast = S<
	CombatMove<
		"COMBAT_V0259_MOVE_ROCK_BLAST",
		{
			energyDelta: -40;
			power: 50;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ROCK_BLAST";
			vfxName: "rock_blast";
		}
	>
>;
export type CombatMoveV0294MoveWeatherBallRock = S<
	CombatMove<
		"COMBAT_V0294_MOVE_WEATHER_BALL_ROCK",
		{
			energyDelta: -35;
			power: 60;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "WEATHER_BALL_ROCK";
			vfxName: "weather_ball_rock";
		}
	>
>;
export type CombatMoveV0297MoveSmackDownFast = S<
	CombatMove<
		"COMBAT_V0297_MOVE_SMACK_DOWN_FAST",
		{
			durationTurns: 2;
			energyDelta: 8;
			power: 11;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "SMACK_DOWN_FAST";
			vfxName: "smack_down_fast";
		}
	>
>;
export type CombatMoveV0334MoveRockWrecker = S<
	CombatMove<
		"COMBAT_V0334_MOVE_ROCK_WRECKER",
		{
			energyDelta: -50;
			power: 110;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ROCK_WRECKER";
			vfxName: "rock_wrecker";
		}
	>
>;
export type CombatMoveV0368MoveRolloutFast = S<
	CombatMove<
		"COMBAT_V0368_MOVE_ROLLOUT_FAST",
		{
			durationTurns: 2;
			energyDelta: 13;
			power: 7;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "ROLLOUT_FAST";
			vfxName: "rollout_fast";
		}
	>
>;
export type CombatMoveV0372MoveMeteorBeam = S<
	CombatMove<
		"COMBAT_V0372_MOVE_METEOR_BEAM",
		{
			buffs: {
				attackerAttackStatStageChange: 1;
				buffActivationChance: 1;
			};
			energyDelta: -60;
			power: 120;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "METEOR_BEAM";
			vfxName: "meteor_beam";
		}
	>
>;
export type CombatMoveV0602MoveMultiAttackRock = S<
	CombatMove<
		"COMBAT_V0602_MOVE_MULTI_ATTACK_ROCK",
		{
			energyDelta: -40;
			power: 75;
			type: "POKEMON_TYPE_ROCK";
			uniqueId: "MULTI_ATTACK_ROCK";
			vfxName: "techno_blast_normal";
		}
	>
>;

export type CombatMoveRockMasterfileEntry =
	| CombatMoveV0032MoveStoneEdge
	| CombatMoveV0062MoveAncientPower
	| CombatMoveV0063MoveRockTomb
	| CombatMoveV0064MoveRockSlide
	| CombatMoveV0065MovePowerGem
	| CombatMoveV0227MoveRockThrowFast
	| CombatMoveV0259MoveRockBlast
	| CombatMoveV0294MoveWeatherBallRock
	| CombatMoveV0297MoveSmackDownFast
	| CombatMoveV0334MoveRockWrecker
	| CombatMoveV0368MoveRolloutFast
	| CombatMoveV0372MoveMeteorBeam
	| CombatMoveV0602MoveMultiAttackRock;
