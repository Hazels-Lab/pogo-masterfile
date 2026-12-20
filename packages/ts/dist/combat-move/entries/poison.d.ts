// Generated from Pokémon GO masterfile — group "combatMove", split "poison", 12 entries.

import type { S } from "../../_utils";
import type { CombatMove } from "../types";

export type CombatMoveV0018MoveSludge = S<
	CombatMove<
		"COMBAT_V0018_MOVE_SLUDGE",
		{
			energyDelta: -40;
			power: 70;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "SLUDGE";
			vfxName: "sludge";
		}
	>
>;
export type CombatMoveV0050MovePoisonFang = S<
	CombatMove<
		"COMBAT_V0050_MOVE_POISON_FANG",
		{
			buffs: {
				buffActivationChance: 1;
				targetDefenseStatStageChange: -1;
			};
			energyDelta: -40;
			power: 50;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "POISON_FANG";
			vfxName: "poison_fang";
		}
	>
>;
export type CombatMoveV0089MoveCrossPoison = S<
	CombatMove<
		"COMBAT_V0089_MOVE_CROSS_POISON",
		{
			buffs: {
				attackerAttackStatStageChange: 2;
				buffActivationChance: 0.125;
			};
			energyDelta: -35;
			power: 50;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "CROSS_POISON";
			vfxName: "cross_poison";
		}
	>
>;
export type CombatMoveV0090MoveSludgeBomb = S<
	CombatMove<
		"COMBAT_V0090_MOVE_SLUDGE_BOMB",
		{
			energyDelta: -50;
			power: 80;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "SLUDGE_BOMB";
			vfxName: "sludge_bomb";
		}
	>
>;
export type CombatMoveV0091MoveSludgeWave = S<
	CombatMove<
		"COMBAT_V0091_MOVE_SLUDGE_WAVE",
		{
			energyDelta: -65;
			power: 110;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "SLUDGE_WAVE";
			vfxName: "sludge_wave";
		}
	>
>;
export type CombatMoveV0092MoveGunkShot = S<
	CombatMove<
		"COMBAT_V0092_MOVE_GUNK_SHOT",
		{
			energyDelta: -75;
			power: 130;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "GUNK_SHOT";
			vfxName: "gunk_shot";
		}
	>
>;
export type CombatMoveV0224MovePoisonJabFast = S<
	CombatMove<
		"COMBAT_V0224_MOVE_POISON_JAB_FAST",
		{
			durationTurns: 1;
			energyDelta: 7;
			power: 7;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "POISON_JAB_FAST";
			vfxName: "poison_jab_fast";
		}
	>
>;
export type CombatMoveV0225MoveAcidFast = S<
	CombatMove<
		"COMBAT_V0225_MOVE_ACID_FAST",
		{
			durationTurns: 1;
			energyDelta: 8;
			power: 6;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "ACID_FAST";
			vfxName: "acid_fast";
		}
	>
>;
export type CombatMoveV0236MovePoisonStingFast = S<
	CombatMove<
		"COMBAT_V0236_MOVE_POISON_STING_FAST",
		{
			durationTurns: 1;
			energyDelta: 9;
			power: 4;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "POISON_STING_FAST";
			vfxName: "poison_sting_fast";
		}
	>
>;
export type CombatMoveV0303MoveAcidSpray = S<
	CombatMove<
		"COMBAT_V0303_MOVE_ACID_SPRAY",
		{
			buffs: {
				buffActivationChance: 1;
				targetDefenseStatStageChange: -2;
			};
			energyDelta: -45;
			power: 20;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "ACID_SPRAY";
			vfxName: "acid_spray";
		}
	>
>;
export type CombatMoveV0600MoveMultiAttackPoison = S<
	CombatMove<
		"COMBAT_V0600_MOVE_MULTI_ATTACK_POISON",
		{
			energyDelta: -40;
			power: 75;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "MULTI_ATTACK_POISON";
			vfxName: "techno_blast_normal";
		}
	>
>;
export type CombatMoveVmMoveTempEvolutionMegaV0071PokemonVictreebel = S<
	CombatMove<
		"COMBAT_VM_MOVE_TEMP_EVOLUTION_MEGA_V0071_POKEMON_VICTREEBEL",
		{
			buffs: {
				buffActivationChance: 1;
				targetDefenseStatStageChange: -2;
			};
			energyDelta: -40;
			power: 20;
			type: "POKEMON_TYPE_POISON";
			uniqueId: "TEMP_EVOLUTION_MEGA_V0071_POKEMON_VICTREEBEL";
			vfxName: "acid_spray";
		}
	>
>;

export type CombatMovePoisonMasterfileEntry =
	| CombatMoveV0018MoveSludge
	| CombatMoveV0050MovePoisonFang
	| CombatMoveV0089MoveCrossPoison
	| CombatMoveV0090MoveSludgeBomb
	| CombatMoveV0091MoveSludgeWave
	| CombatMoveV0092MoveGunkShot
	| CombatMoveV0224MovePoisonJabFast
	| CombatMoveV0225MoveAcidFast
	| CombatMoveV0236MovePoisonStingFast
	| CombatMoveV0303MoveAcidSpray
	| CombatMoveV0600MoveMultiAttackPoison
	| CombatMoveVmMoveTempEvolutionMegaV0071PokemonVictreebel;
