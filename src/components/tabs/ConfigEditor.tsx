import React, { useEffect, useState, useImperativeHandle, useMemo, useRef } from 'react';
import { tauriCommands } from '../../lib/tauri';
import { useAppStore } from '../../stores/useAppStore';
import { CustomSelect } from '../ui/CustomSelect';

export interface ConfigField {
  key: string;
  label: string;
  type: 'number' | 'boolean' | 'string' | 'select';
  category: 'Gameplay' | 'Combat' | 'Survival' | 'World & Building' | 'Server Settings' | 'REST API' | 'Performance';
  options?: string[];
  min?: number;
  max?: number;
  step?: number;
  defaultValue: any;
  unit?: string;
  description: string;
  purpose: string;
  higherValueEffect?: string;
  lowerValueEffect?: string;
  recommendedRange?: string;
  impactTag?: 'Performance' | 'Progression' | 'Gameplay' | 'Combat' | 'Survival' | 'World' | 'Server';
  performanceWarningThreshold?: number;
  performanceWarningMessage?: string;
  isImportant?: boolean;
}

export const configFields: ConfigField[] = [
  // ─── GAMEPLAY ─────────────────────────────────────────────────────────────
  {
    key: 'difficulty',
    label: 'Difficulty Mode',
    type: 'select',
    category: 'Gameplay',
    options: ['None', 'Normal', 'Difficult'],
    defaultValue: 'None',
    description: 'Pre-set difficulty baseline for the server.',
    purpose: 'Sets default global game balance rules for wild Pals, catch rates, and environmental damage.',
    higherValueEffect: 'Selecting "Difficult" increases enemy strength and lowers resource yield.',
    lowerValueEffect: 'Selecting "None" or "Normal" provides standard or customizable baseline gameplay.',
    recommendedRange: 'Normal for general servers, Difficult for hardcore communities.',
    impactTag: 'Gameplay',
  },
  {
    key: 'dayTimeSpeedRate',
    label: 'Daytime Speed Rate',
    type: 'number',
    category: 'Gameplay',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Daytime progression speed multiplier.',
    purpose: 'Controls how fast daytime passes in real-world time.',
    higherValueEffect: 'Higher values make daytime pass faster (shorter daylight hours).',
    lowerValueEffect: 'Lower values make daytime last longer (more daylight time to explore).',
    recommendedRange: '0.5 - 1.5 (Default: 1.0)',
    impactTag: 'Gameplay',
  },
  {
    key: 'nightTimeSpeedRate',
    label: 'Nighttime Speed Rate',
    type: 'number',
    category: 'Gameplay',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Nighttime progression speed multiplier.',
    purpose: 'Controls how fast nighttime passes in real-world time.',
    higherValueEffect: 'Higher values make nights pass faster (skips night hazards quickly).',
    lowerValueEffect: 'Lower values make nights last longer (longer darkness & cold periods).',
    recommendedRange: '1.5 - 3.0 to skip dark hours faster, or 1.0 for realism.',
    impactTag: 'Gameplay',
  },
  {
    key: 'expRate',
    label: 'EXP Gain Multiplier',
    type: 'number',
    category: 'Gameplay',
    min: 0.1,
    max: 20,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Experience point gain multiplier for players and Pals.',
    purpose: 'Determines the speed at which players level up and unlock technology points.',
    higherValueEffect: 'Higher values increase EXP earned per kill, craft, or catch (reduces leveling grind).',
    lowerValueEffect: 'Lower values slow down player leveling for a longer progression journey.',
    recommendedRange: '1.0 for vanilla feel, 2.0 - 3.0 for casual fast leveling.',
    impactTag: 'Progression',
    isImportant: true,
  },
  {
    key: 'palCaptureRate',
    label: 'Pal Capture Rate',
    type: 'number',
    category: 'Gameplay',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Pal Sphere capture success probability multiplier.',
    purpose: 'Influences how easily wild Pals can be caught when throwing Pal Spheres.',
    higherValueEffect: 'Higher values boost capture rates, making rare/boss Pals significantly easier to catch.',
    lowerValueEffect: 'Lower values make captures harder, requiring better spheres and lower Pal HP.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'Gameplay',
  },
  {
    key: 'palSpawnNumRate',
    label: 'Pal Spawn Quantity Rate',
    type: 'number',
    category: 'Gameplay',
    min: 0.1,
    max: 5,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Multiplier for wild Pal group spawn counts across the map.',
    purpose: 'Controls how many Pals spawn simultaneously in wild encounters.',
    higherValueEffect: 'Higher values cause Pals to spawn in larger packs or herds.',
    lowerValueEffect: 'Lower values reduce total wild Pals on screen.',
    recommendedRange: '1.0 - 1.5',
    impactTag: 'Performance',
    performanceWarningThreshold: 2.0,
    performanceWarningMessage: 'Setting Pal Spawn Rate > 2.0 drastically multiplies entity ticks, which can cause heavy server CPU spikes and RAM usage.',
    isImportant: true,
  },
  {
    key: 'workSpeedRate',
    label: 'Base Pal Work Speed Rate',
    type: 'number',
    category: 'Gameplay',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Multiplier for Pal crafting, mining, and farming work output speed.',
    purpose: 'Determines how fast Pals complete tasks in base camps.',
    higherValueEffect: 'Higher values accelerate base automation, resource harvesting, and crafting.',
    lowerValueEffect: 'Lower values slow down base production.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'Progression',
  },
  {
    key: 'deathPenalty',
    label: 'Death Penalty Type',
    type: 'select',
    category: 'Gameplay',
    options: ['None', 'Item', 'ItemAndEquipment', 'All'],
    defaultValue: 'All',
    description: 'Penalty items/equipment dropped upon player death.',
    purpose: 'Defines what players lose when killed in combat or environment.',
    higherValueEffect: '"All" drops inventory, equipped armor, weapons, and currently summoned Pals.',
    lowerValueEffect: '"None" keeps all items on respawn, eliminating drop recovery stress.',
    recommendedRange: '"Item" for balanced survival, "None" for casual servers.',
    impactTag: 'Survival',
  },
  {
    key: 'isMultiplay',
    label: 'Multiplayer Synchronization',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: true,
    description: 'Enables multiplayer game session features.',
    purpose: 'Allows multiple client connections and guild interactions on the server.',
    higherValueEffect: 'True allows online multi-player hosting.',
    lowerValueEffect: 'False restricts session to local singleplayer behavior.',
    impactTag: 'Server',
  },
  {
    key: 'allowGlobalPalboxExport',
    label: 'Allow Global Palbox Export',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: true,
    description: 'Allows exporting character data to Global Palbox storage.',
    purpose: 'Enables cross-server character transfer exports.',
    higherValueEffect: 'Players can save character snapshots to global storage.',
    lowerValueEffect: 'Disables exporting character snapshots.',
    impactTag: 'Gameplay',
  },
  {
    key: 'allowGlobalPalboxImport',
    label: 'Allow Global Palbox Import',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: true,
    description: 'Allows importing character data from Global Palbox storage.',
    purpose: 'Enables importing external characters onto this server.',
    higherValueEffect: 'Players can load pre-existing global character profiles.',
    lowerValueEffect: 'Forces all players to start fresh on this server.',
    impactTag: 'Gameplay',
  },
  {
    key: 'randomizerType',
    label: 'Pal Spawn Randomizer Type',
    type: 'select',
    category: 'Gameplay',
    options: ['None', 'Region', 'All'],
    defaultValue: 'None',
    description: 'Randomizes wild Pal spawn locations across regions.',
    purpose: 'Shuffles which Pals appear in different areas for fresh gameplay runs.',
    higherValueEffect: '"All" completely shuffles wild spawns regardless of area level.',
    lowerValueEffect: '"None" keeps standard Pal geographical habitats.',
    recommendedRange: 'None for standard map, Region for variety.',
    impactTag: 'Gameplay',
  },
  {
    key: 'randomizerSeed',
    label: 'Randomizer Seed String',
    type: 'string',
    category: 'Gameplay',
    defaultValue: '',
    description: 'Custom seed text for spawn randomization consistency.',
    purpose: 'Ensures deterministic spawn shuffles across server restarts.',
    higherValueEffect: 'Different seed values create different spawn patterns.',
    lowerValueEffect: 'Empty seed generates a seed automatically.',
    impactTag: 'Gameplay',
  },
  {
    key: 'isRandomizerPalLevelRandom',
    label: 'Randomize Wild Pal Levels',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: false,
    description: 'Enables wild level randomization independent of habitat zone.',
    purpose: 'Allows high-level Pals to spawn in starter zones and vice versa.',
    higherValueEffect: 'Wild Pal levels are unpredictable everywhere.',
    lowerValueEffect: 'Pal levels strictly follow zone tier scaling.',
    impactTag: 'Gameplay',
  },
  {
    key: 'hardcore',
    label: 'Hardcore Mode',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: false,
    description: 'Enables permanent character death mode.',
    purpose: 'High-stakes mode where dying prevents standard respawning.',
    higherValueEffect: 'True activates permadeath rules for players.',
    lowerValueEffect: 'False enables standard respawn mechanics.',
    impactTag: 'Survival',
  },
  {
    key: 'palLost',
    label: 'Pal Permanently Lost on Death',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: false,
    description: 'Carried Pals are permanently deleted when the player dies.',
    purpose: 'Increases punishment for player death in Hardcore settings.',
    higherValueEffect: 'True permanently removes inventory Pals on death.',
    lowerValueEffect: 'False preserves Pals upon death.',
    impactTag: 'Survival',
  },
  {
    key: 'characterRecreateInHardcore',
    label: 'Recreate Hardcore Character',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: false,
    description: 'Allows dead Hardcore players to create a fresh character.',
    purpose: 'Controls whether dead hardcore players can rejoin the server under a new avatar.',
    higherValueEffect: 'Allows creating a new Level 1 character after permadeath.',
    lowerValueEffect: 'Bans dead hardcore accounts from re-creating characters.',
    impactTag: 'Survival',
  },
  {
    key: 'isStartLocationSelectByMap',
    label: 'Map Start Location Selection',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: true,
    description: 'Allows new players to select spawn location on the map.',
    purpose: 'Gives new players spawn point choices when joining.',
    higherValueEffect: 'True shows interactive spawn selection map on first join.',
    lowerValueEffect: 'False forces spawn at default Plateau of Beginnings.',
    impactTag: 'Gameplay',
  },
  {
    key: 'enablePredatorBossPal',
    label: 'Predator Boss Pal Behavior',
    type: 'boolean',
    category: 'Gameplay',
    defaultValue: true,
    description: 'Enables aggressive predator hunting behavior in Alpha/Boss Pals.',
    purpose: 'Controls whether wild Boss Pals actively hunt nearby wild prey.',
    higherValueEffect: 'Boss Pals attack other wild creatures dynamically.',
    lowerValueEffect: 'Boss Pals remain passive until attacked by players.',
    impactTag: 'Gameplay',
  },

  // ─── COMBAT ───────────────────────────────────────────────────────────────
  {
    key: 'playerDamageRateAttack',
    label: 'Player Damage Output Rate',
    type: 'number',
    category: 'Combat',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Damage multiplier for player attacks against enemies.',
    purpose: 'Adjusts how hard player weapons and melee attacks hit.',
    higherValueEffect: 'Higher values deal more damage, making combat faster and easier.',
    lowerValueEffect: 'Lower values reduce player damage, making fights longer.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'Combat',
  },
  {
    key: 'playerDamageRateDefense',
    label: 'Player Damage Taken Rate',
    type: 'number',
    category: 'Combat',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Damage multiplier for incoming damage received by players.',
    purpose: 'Controls player squishiness in battle.',
    higherValueEffect: 'Higher values mean players take MORE damage from attacks (harder survival).',
    lowerValueEffect: 'Lower values make players take LESS damage (tankier armor).',
    recommendedRange: '0.5 - 1.0 (0.5 makes players 50% tankier)',
    impactTag: 'Combat',
  },
  {
    key: 'palDamageRateAttack',
    label: 'Pal Damage Output Rate',
    type: 'number',
    category: 'Combat',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Damage multiplier for Pal active skills and attacks.',
    purpose: 'Adjusts combat power of summoned and wild Pals.',
    higherValueEffect: 'Higher values make Pal attacks hit significantly harder.',
    lowerValueEffect: 'Lower values reduce Pal attack power.',
    recommendedRange: '1.0 - 1.5',
    impactTag: 'Combat',
  },
  {
    key: 'palDamageRateDefense',
    label: 'Pal Damage Taken Rate',
    type: 'number',
    category: 'Combat',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Damage multiplier for incoming damage received by Pals.',
    purpose: 'Controls Pal durability in battle.',
    higherValueEffect: 'Higher values make Pals take more damage (faint faster).',
    lowerValueEffect: 'Lower values make Pals take less damage (tankier Pals).',
    recommendedRange: '0.5 - 1.0',
    impactTag: 'Combat',
  },
  {
    key: 'isPvp',
    label: 'PvP Enabled',
    type: 'boolean',
    category: 'Combat',
    defaultValue: false,
    description: 'Enables player vs player combat across the server.',
    purpose: 'Allows hostile combat between rival players and guilds.',
    higherValueEffect: 'True allows players to attack and raid each other.',
    lowerValueEffect: 'False enforces strict PvE safety rules.',
    impactTag: 'Combat',
  },
  {
    key: 'enablePlayerToPlayerDamage',
    label: 'Direct Player-to-Player Damage',
    type: 'boolean',
    category: 'Combat',
    defaultValue: false,
    description: 'Allows weapons and attacks to hit other players.',
    purpose: 'Fine-tunes player combat targeting.',
    higherValueEffect: 'Direct attacks register against other players.',
    lowerValueEffect: 'Player attacks pass through other players safely.',
    impactTag: 'Combat',
  },
  {
    key: 'enableFriendlyFire',
    label: 'Guild Friendly Fire',
    type: 'boolean',
    category: 'Combat',
    defaultValue: false,
    description: 'Enables damage between members of the same guild.',
    purpose: 'Controls whether teammates can accidentally hit each other.',
    higherValueEffect: 'Teammate attacks inflict damage on fellow guild members.',
    lowerValueEffect: 'Teammate attacks pass through guild members safely.',
    impactTag: 'Combat',
  },
  {
    key: 'enableDefenseOtherGuildPlayer',
    label: 'Base Defenses Target Rival Guilds',
    type: 'boolean',
    category: 'Combat',
    defaultValue: false,
    description: 'Automated base turrets target rival guild members.',
    purpose: 'Enables defensive perimeter turrets against intruders.',
    higherValueEffect: 'Base defenses attack non-guild players on sight.',
    lowerValueEffect: 'Base defenses ignore other players.',
    impactTag: 'Combat',
  },

  // ─── SURVIVAL ─────────────────────────────────────────────────────────────
  {
    key: 'playerStomachDecreaseRate',
    label: 'Player Hunger Depletion Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Speed multiplier for player hunger consumption.',
    purpose: 'Controls how often players need to eat food to avoid starving.',
    higherValueEffect: 'Higher values drain food bars faster (requires more food supply).',
    lowerValueEffect: 'Lower values reduce food consumption speed.',
    recommendedRange: '0.5 - 1.0 (0.5 cuts hunger rate in half)',
    impactTag: 'Survival',
  },
  {
    key: 'playerStaminaDecreaseRate',
    label: 'Player Stamina Drain Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Speed multiplier for stamina used when sprinting/climbing.',
    purpose: 'Controls how quickly endurance depletes during athletic actions.',
    higherValueEffect: 'Higher values drain stamina faster, limiting mobility.',
    lowerValueEffect: 'Lower values allow longer sprinting, climbing, and gliding.',
    recommendedRange: '0.5 - 1.0',
    impactTag: 'Survival',
  },
  {
    key: 'playerAutoHpRegenRate',
    label: 'Player HP Auto-Regen Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Natural health recovery speed multiplier while awake.',
    purpose: 'Determines how fast health regenerates outside of combat.',
    higherValueEffect: 'Higher values heal damage much faster automatically.',
    lowerValueEffect: 'Lower values make health recovery slow.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'Survival',
  },
  {
    key: 'playerAutoHpRegenRateInSleep',
    label: 'Player Sleeping HP Regen Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Health recovery multiplier when resting in a bed.',
    purpose: 'Controls bed healing efficiency during nighttime.',
    higherValueEffect: 'Higher values fully restore health almost instantly upon entering bed.',
    lowerValueEffect: 'Lower values require longer resting time.',
    recommendedRange: '1.0 - 3.0',
    impactTag: 'Survival',
  },
  {
    key: 'palStomachDecreaseRate',
    label: 'Pal Hunger Depletion Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Speed multiplier for Pal hunger consumption.',
    purpose: 'Determines feed box consumption rate at bases and for party Pals.',
    higherValueEffect: 'Higher values make Pals eat food much more frequently.',
    lowerValueEffect: 'Lower values save food supplies by slowing hunger drain.',
    recommendedRange: '0.5 - 1.0',
    impactTag: 'Survival',
  },
  {
    key: 'palStaminaDecreaseRate',
    label: 'Pal Stamina Drain Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Stamina consumption rate for mounted flying/sprinting Pals.',
    purpose: 'Governs flight duration and mount stamina capacity.',
    higherValueEffect: 'Higher values drain mount stamina quickly, forcing frequent ground rests.',
    lowerValueEffect: 'Lower values extend flight time and mount speed bursts.',
    recommendedRange: '0.5 - 1.0',
    impactTag: 'Survival',
  },
  {
    key: 'palAutoHpRegenRate',
    label: 'Pal HP Auto-Regen Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Natural health recovery rate for active Pals.',
    purpose: 'Controls passive healing when Pals are unsummoned or idle.',
    higherValueEffect: 'Pals recover health faster without needing Palbox slotting.',
    lowerValueEffect: 'Pals heal slowly when damaged.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'Survival',
  },
  {
    key: 'enableNonLoginPenalty',
    label: 'Offline Absence Penalty',
    type: 'boolean',
    category: 'Survival',
    defaultValue: true,
    description: 'Applies decay penalties to bases of inactive players.',
    purpose: 'Prevents abandoned player bases from clogging server space forever.',
    higherValueEffect: 'Bases of long-offline players gradually deteriorate.',
    lowerValueEffect: 'Bases remain permanently safe even if players leave for months.',
    recommendedRange: 'True for public servers, False for private friends servers.',
    impactTag: 'World',
    isImportant: true,
  },
  {
    key: 'enableFastTravel',
    label: 'Enable Fast Travel Network',
    type: 'boolean',
    category: 'Survival',
    defaultValue: true,
    description: 'Allows teleportation between unlocked Great Eagle statues.',
    purpose: 'Enables instant map traversal across discovered waypoints.',
    higherValueEffect: 'True allows fast travel.',
    lowerValueEffect: 'False disables teleporting, requiring physical travel across the map.',
    impactTag: 'Survival',
  },
  {
    key: 'itemWeightRate',
    label: 'Inventory Item Weight Multiplier',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Weight multiplier applied to items in player inventory.',
    purpose: 'Adjusts how easily players get encumbered by heavy ores/wood.',
    higherValueEffect: 'Higher values make items heavier (reduces effective carry capacity).',
    lowerValueEffect: 'Lower values make items lighter (allows carrying tons of raw materials).',
    recommendedRange: '0.1 - 1.0 (0.1 virtually eliminates encumbrance)',
    impactTag: 'Survival',
  },
  {
    key: 'equipmentDurabilityDamageRate',
    label: 'Equipment Durability Loss Rate',
    type: 'number',
    category: 'Survival',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Durability loss speed multiplier for armor and tools.',
    purpose: 'Controls repair cost frequency.',
    higherValueEffect: 'Weapons and armor break much faster during use.',
    lowerValueEffect: 'Items last much longer before needing repair workbench attention.',
    recommendedRange: '0.5 - 1.0',
    impactTag: 'Survival',
  },

  // ─── WORLD & BUILDING ─────────────────────────────────────────────────────
  {
    key: 'collectionDropRate',
    label: 'Resource Gather Yield Multiplier',
    type: 'number',
    category: 'World & Building',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Multiplier for wood, stone, ore, and fiber gathered from world nodes.',
    purpose: 'Boosts resource harvest output from trees, rocks, and mining nodes.',
    higherValueEffect: 'Higher values yield significantly more materials per node hit.',
    lowerValueEffect: 'Lower values yield fewer resources.',
    recommendedRange: '1.0 - 3.0',
    impactTag: 'Progression',
  },
  {
    key: 'collectionObjectHpRate',
    label: 'Resource Node Health Multiplier',
    type: 'number',
    category: 'World & Building',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Durability multiplier for trees, rocks, and ore veins.',
    purpose: 'Determines how many total hits a node can take before breaking.',
    higherValueEffect: 'Nodes take more hits to break, allowing longer harvesting at a single node.',
    lowerValueEffect: 'Nodes break rapidly.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'World',
  },
  {
    key: 'collectionObjectRespawnSpeedRate',
    label: 'Resource Respawn Speed Rate',
    type: 'number',
    category: 'World & Building',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Speed multiplier for depleted trees, rocks, and ore nodes to respawn.',
    purpose: 'Controls how fast mined-out resource nodes regenerate in the world.',
    higherValueEffect: 'Resource nodes respawn much quicker after being destroyed.',
    lowerValueEffect: 'Resource nodes take longer to reappear.',
    recommendedRange: '1.0 - 3.0',
    impactTag: 'World',
  },
  {
    key: 'enemyDropItemRate',
    label: 'Enemy Item Drop Multiplier',
    type: 'number',
    category: 'World & Building',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Quantity multiplier for loot items dropped by defeated enemies.',
    purpose: 'Boosts monster drops like Pal fluids, leather, bones, and schematics.',
    higherValueEffect: 'Higher values drop larger quantities of loot per defeated target.',
    lowerValueEffect: 'Lower values reduce enemy drop amounts.',
    recommendedRange: '1.0 - 3.0',
    impactTag: 'Progression',
  },
  {
    key: 'buildObjectDeteriorationDamageRate',
    label: 'Out-of-Base Structure Decay Rate',
    type: 'number',
    category: 'World & Building',
    min: 0,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Decay speed multiplier for structures built outside base camp borders.',
    purpose: 'Prevents random wilderness structure spam from persisting indefinitely.',
    higherValueEffect: 'Structures built outside base camps break down rapidly.',
    lowerValueEffect: 'Setting to 0 disables out-of-base decay completely (allows open-world bases everywhere).',
    recommendedRange: '0 to allow building anywhere, 1.0 for standard decay.',
    impactTag: 'World',
  },
  {
    key: 'palEggDefaultHatchingTime',
    label: 'Huge Egg Hatching Duration',
    type: 'number',
    category: 'World & Building',
    min: 0,
    max: 240,
    step: 0.5,
    defaultValue: 72,
    unit: 'hrs',
    description: 'Incubator timer in real-world hours required to hatch Huge Eggs.',
    purpose: 'Sets breeding incubator wait time.',
    higherValueEffect: 'Increases egg incubation time (e.g. 72h baseline for Huge Eggs).',
    lowerValueEffect: 'Setting to 0 makes all eggs hatch instantly upon placement into incubators.',
    recommendedRange: '0 for instant hatching, 1 - 12 for short timer, 72 for official standard.',
    impactTag: 'Progression',
  },
  {
    key: 'enableInvaderEnemy',
    label: 'Random Base Raids',
    type: 'boolean',
    category: 'World & Building',
    defaultValue: true,
    description: 'Enables periodic syndicate/pal raid attacks on player base camps.',
    purpose: 'Spawns hostile invasion waves attacking active base camps.',
    higherValueEffect: 'True allows raids to occur regularly.',
    lowerValueEffect: 'False disables base raids completely for peaceful base building.',
    impactTag: 'Gameplay',
  },
  {
    key: 'baseCampMaxNumInGuild',
    label: 'Max Bases Allowed Per Guild',
    type: 'number',
    category: 'World & Building',
    min: 1,
    max: 20,
    step: 1,
    defaultValue: 4,
    unit: 'bases',
    description: 'Maximum Palbox base camps a single guild can build.',
    purpose: 'Limits territorial expansion and base camp counts per guild.',
    higherValueEffect: 'Guilds can construct more separate base locations.',
    lowerValueEffect: 'Restricts total bases per guild.',
    recommendedRange: '3 - 6',
    impactTag: 'Performance',
    performanceWarningThreshold: 8,
    performanceWarningMessage: 'Allowing > 8 bases per guild multiplies active base tick loops, potentially causing server lag with high player counts.',
  },
  {
    key: 'baseCampWorkerMaxNum',
    label: 'Max Base Worker Pals',
    type: 'number',
    category: 'World & Building',
    min: 1,
    max: 50,
    step: 1,
    defaultValue: 15,
    unit: 'pals',
    description: 'Maximum active worker Pals assigned out of a single base Palbox.',
    purpose: 'Determines how many Pals can work simultaneously inside a single base camp.',
    higherValueEffect: 'More Pals work concurrently, dramatically increasing production and automation.',
    lowerValueEffect: 'Fewer Pals per base camp.',
    recommendedRange: '15 - 20',
    impactTag: 'Performance',
    performanceWarningThreshold: 25,
    performanceWarningMessage: 'Setting Max Base Workers > 25 significantly increases navmesh pathfinding calculations per base and can freeze server tick rates.',
    isImportant: true,
  },
  {
    key: 'dropItemMaxNum',
    label: 'Max Dropped Items on Ground',
    type: 'number',
    category: 'World & Building',
    min: 100,
    max: 10000,
    step: 100,
    defaultValue: 3000,
    unit: 'items',
    description: 'Server limit for loose items lying on the ground across the map.',
    purpose: 'Cap on dropped items before oldest loose items auto-despawn.',
    higherValueEffect: 'More items can lie on ground before despawning.',
    lowerValueEffect: 'Fewer dropped items stored in memory (cleans up lag fast).',
    recommendedRange: '1000 - 3000',
    impactTag: 'Performance',
    performanceWarningThreshold: 5000,
    performanceWarningMessage: 'Keeping > 5000 loose dropped items in server memory bloats save files and increases tick latency.',
    isImportant: true,
  },

  // ─── SERVER SETTINGS ──────────────────────────────────────────────────────
  {
    key: 'serverPlayerMaxNum',
    label: 'Max Player Capacity',
    type: 'number',
    category: 'Server Settings',
    min: 1,
    max: 128,
    step: 1,
    defaultValue: 32,
    unit: 'players',
    description: 'Maximum concurrent player connection limit.',
    purpose: 'Sets player slots available on the server.',
    higherValueEffect: 'Allows more simultaneous players on server.',
    lowerValueEffect: 'Restricts max player slots.',
    recommendedRange: '4 to 32 players based on server RAM/CPU capacity.',
    impactTag: 'Server',
    performanceWarningThreshold: 64,
    performanceWarningMessage: 'Hosting > 64 players requires top-tier dedicated CPU hardware and 32GB+ RAM.',
    isImportant: true,
  },
  {
    key: 'guildPlayerMaxNum',
    label: 'Max Players Per Guild',
    type: 'number',
    category: 'Server Settings',
    min: 1,
    max: 100,
    step: 1,
    defaultValue: 20,
    unit: 'players',
    description: 'Maximum player membership limit in a single guild.',
    purpose: 'Controls guild size limits.',
    higherValueEffect: 'Larger groups can join a single shared guild.',
    lowerValueEffect: 'Forces players into smaller separate guilds.',
    recommendedRange: '10 - 20',
    impactTag: 'Gameplay',
  },
  {
    key: 'serverName',
    label: 'Server Display Name',
    type: 'string',
    category: 'Server Settings',
    defaultValue: 'Palworld Server',
    description: 'Public name displayed in the server browser list.',
    purpose: 'Identifies your server to connecting players.',
    impactTag: 'Server',
  },
  {
    key: 'serverDescription',
    label: 'Server Description',
    type: 'string',
    category: 'Server Settings',
    defaultValue: '',
    description: 'Description text shown when selecting your server.',
    purpose: 'Provides server rules, Discord link, or community details.',
    impactTag: 'Server',
  },
  {
    key: 'adminPassword',
    label: 'Admin Password',
    type: 'string',
    category: 'Server Settings',
    defaultValue: '',
    description: 'Password used to authenticate `/AdminPassword` in game.',
    purpose: 'Grants admin operator commands in game and RCON.',
    higherValueEffect: 'Required for performing ban, kick, shutdown, and save commands.',
    impactTag: 'Server',
    isImportant: true,
  },
  {
    key: 'serverPassword',
    label: 'Server Access Password',
    type: 'string',
    category: 'Server Settings',
    defaultValue: '',
    description: 'Password required for players to log into the server.',
    purpose: 'Protects private servers from unauthorized player joins.',
    impactTag: 'Server',
  },
  {
    key: 'publicPort',
    label: 'Game Connection Port (UDP)',
    type: 'number',
    category: 'Server Settings',
    defaultValue: 8211,
    unit: 'port',
    description: 'Network port used by game clients to connect.',
    purpose: 'Primary UDP network listening port for Palworld clients.',
    recommendedRange: 'Default: 8211',
    impactTag: 'Server',
  },
  {
    key: 'queryPort',
    label: 'Steam Query Port (UDP)',
    type: 'number',
    category: 'Server Settings',
    defaultValue: 27015,
    unit: 'port',
    description: 'Port used for Steam Master Server listing queries.',
    purpose: 'Allows Steam client browser to discover server status.',
    recommendedRange: '27015 (Change to 27016+ if running multiple servers)',
    impactTag: 'Server',
    isImportant: true,
  },
  {
    key: 'rconEnabled',
    label: 'Enable RCON Remote Console',
    type: 'boolean',
    category: 'Server Settings',
    defaultValue: true,
    description: 'Enables remote RCON administrative access protocol.',
    purpose: 'Allows Palworld Server Manager and external bots to issue live commands.',
    impactTag: 'Server',
  },
  {
    key: 'rconPort',
    label: 'RCON Port',
    type: 'number',
    category: 'Server Settings',
    defaultValue: 25575,
    unit: 'port',
    description: 'Port used for RCON admin connections.',
    purpose: 'Target port for management command authentication.',
    recommendedRange: 'Default: 25575',
    impactTag: 'Server',
  },

  // ─── REST API ─────────────────────────────────────────────────────────────
  {
    key: 'restApiEnabled',
    label: 'Enable REST API Service',
    type: 'boolean',
    category: 'REST API',
    defaultValue: true,
    description: 'Enables embedded HTTP REST API endpoint service.',
    purpose: 'Provides HTTP web endpoints for server monitoring, player metrics, and external integrations.',
    impactTag: 'Server',
  },
  {
    key: 'restApiPort',
    label: 'REST API Service Port',
    type: 'number',
    category: 'REST API',
    defaultValue: 8212,
    unit: 'port',
    description: 'Network port listening for REST API HTTP requests.',
    purpose: 'Endpoint port for web management dashboards.',
    recommendedRange: 'Default: 8212',
    impactTag: 'Server',
  },

  // ─── PERFORMANCE ─────────────────────────────────────────────────────────
  {
    key: 'serverReplicatePawnCullDistance',
    label: 'Pawn Network Cull Distance',
    type: 'number',
    category: 'Performance',
    min: 1000,
    max: 50000,
    step: 500,
    defaultValue: 15000,
    unit: 'cm',
    description: 'Distance limit (in cm) around players for sync updates of distant Pals.',
    purpose: 'Optimizes network bandwidth by not syncing distant Pals players cannot see.',
    higherValueEffect: 'Syncs Pals further away (more visible detail across distance).',
    lowerValueEffect: 'Lower values (e.g. 10000) significantly save network bandwidth and CPU load on busy servers.',
    recommendedRange: '10000 - 15000',
    impactTag: 'Performance',
    isImportant: true,
  },
  {
    key: 'autoSaveSpan',
    label: 'Auto-Save Interval',
    type: 'number',
    category: 'World & Building',
    min: 10,
    max: 3600,
    step: 10,
    defaultValue: 300,
    unit: 'sec',
    description: 'Time interval in seconds between automatic disk save operations.',
    purpose: 'Frequency of world saving to disk.',
    higherValueEffect: 'Saves less frequently (reduces save disk hitching on huge save files).',
    lowerValueEffect: 'Saves more frequently (minimizes lost progress on unexpected crashes).',
    recommendedRange: '300 (5 mins) - 600 (10 mins)',
    impactTag: 'Performance',
    isImportant: true,
  },
  {
    key: 'physicsActiveDropItemMaxNum',
    label: 'Max Active Physics Item Drops',
    type: 'number',
    category: 'Performance',
    defaultValue: 100,
    unit: 'items',
    description: 'Limit for dropped items calculated with full active physics.',
    purpose: 'Limits Havok/PhysX rolling item calculations on the ground.',
    higherValueEffect: 'More items roll realistically down hills.',
    lowerValueEffect: 'Lower values prevent physics engine stutter when many items drop at once.',
    recommendedRange: '50 - 100',
    impactTag: 'Performance',
  },
  {
    key: 'maxBuildingLimitNum',
    label: 'Per-Player Structure Limit',
    type: 'number',
    category: 'Performance',
    min: 0,
    max: 100000,
    step: 100,
    defaultValue: 0,
    unit: 'pieces',
    description: 'Max building piece limit per player (0 = unlimited).',
    purpose: 'Prevents massive mega-structures that cause client FPS drops.',
    higherValueEffect: 'Allows mega-castles.',
    lowerValueEffect: 'Restricts building piece spam per player.',
    recommendedRange: '0 for casual servers, 2000 - 5000 for strict performance control.',
    impactTag: 'Performance',
  },
  {
    key: 'monsterFarmActionSpeedRate',
    label: 'Ranch Production Speed Rate',
    type: 'number',
    category: 'World & Building',
    min: 0.1,
    max: 10,
    step: 0.1,
    defaultValue: 1,
    unit: 'x',
    description: 'Production speed multiplier for Ranch Pals producing wool, eggs, milk, and honey.',
    purpose: 'Accelerates farm ranch item drop frequency.',
    higherValueEffect: 'Ranch Pals produce farm items much faster.',
    lowerValueEffect: 'Ranch Pals produce farm items slower.',
    recommendedRange: '1.0 - 2.0',
    impactTag: 'Progression',
    isImportant: true,
  },
];

// Presets definition
export interface ConfigPreset {
  id: string;
  name: string;
  badge: string;
  description: string;
  icon: string;
  settings: Record<string, any>;
}

export const CONFIG_PRESETS: ConfigPreset[] = [
  {
    id: 'vanilla',
    name: 'Vanilla Standard',
    badge: 'Baseline',
    icon: '⚖️',
    description: 'Official default Palworld server settings (1.0x multipliers).',
    settings: {
      expRate: 1.0,
      palCaptureRate: 1.0,
      palSpawnNumRate: 1.0,
      workSpeedRate: 1.0,
      playerDamageRateAttack: 1.0,
      playerDamageRateDefense: 1.0,
      palDamageRateAttack: 1.0,
      palDamageRateDefense: 1.0,
      playerStomachDecreaseRate: 1.0,
      playerStaminaDecreaseRate: 1.0,
      palStomachDecreaseRate: 1.0,
      palStaminaDecreaseRate: 1.0,
      collectionDropRate: 1.0,
      enemyDropItemRate: 1.0,
      palEggDefaultHatchingTime: 72,
      deathPenalty: 'All',
      enableInvaderEnemy: true,
      hardcore: false,
    },
  },
  {
    id: 'fast_progression',
    name: 'Fast Progression (2x EXP)',
    badge: 'Popular',
    icon: '🚀',
    description: '2x EXP, 2x Gathering, 2x Capture, instant egg hatching for faster fun.',
    settings: {
      expRate: 2.0,
      palCaptureRate: 2.0,
      workSpeedRate: 1.5,
      collectionDropRate: 2.0,
      enemyDropItemRate: 2.0,
      palEggDefaultHatchingTime: 0,
      itemWeightRate: 0.5,
      deathPenalty: 'Item',
      monsterFarmActionSpeedRate: 1.5,
    },
  },
  {
    id: 'casual',
    name: 'Relaxed & Casual',
    badge: 'Easy',
    icon: '☕',
    description: 'Reduced hunger/stamina drain, zero death penalty, no base raids.',
    settings: {
      expRate: 1.5,
      palCaptureRate: 1.5,
      playerStomachDecreaseRate: 0.5,
      playerStaminaDecreaseRate: 0.5,
      palStomachDecreaseRate: 0.5,
      palStaminaDecreaseRate: 0.5,
      playerDamageRateDefense: 0.5,
      deathPenalty: 'None',
      enableInvaderEnemy: false,
      palEggDefaultHatchingTime: 0,
      itemWeightRate: 0.2,
    },
  },
  {
    id: 'hardcore',
    name: 'Hardcore Survival',
    badge: 'Challenging',
    icon: '💀',
    description: 'Hardcore mode with full death penalty, reduced EXP, and 2x damage taken.',
    settings: {
      expRate: 0.8,
      palCaptureRate: 0.8,
      playerDamageRateDefense: 1.5,
      palDamageRateDefense: 1.2,
      deathPenalty: 'All',
      hardcore: true,
      palLost: true,
      enableInvaderEnemy: true,
      palEggDefaultHatchingTime: 72,
    },
  },
  {
    id: 'high_performance',
    name: 'High Performance / Anti-Lag',
    badge: 'Optimized',
    icon: '⚡',
    description: 'Optimized entity caps, item limits, and cull distances for smooth server fps.',
    settings: {
      palSpawnNumRate: 1.0,
      baseCampWorkerMaxNum: 15,
      dropItemMaxNum: 1000,
      serverReplicatePawnCullDistance: 10000,
      physicsActiveDropItemMaxNum: 50,
      autoSaveSpan: 300,
    },
  },
];

export interface ConfigEditorHandle {
  save: () => Promise<void>;
}

export const ConfigEditor = React.forwardRef<ConfigEditorHandle, { serverId: number }>(
  ({ serverId }, ref) => {
    const { showNotification, setServers } = useAppStore();

    useImperativeHandle(ref, () => ({
      save: handleSave,
    }));

    const [config, setConfig] = useState<any>(null);
    const [activeCategory, setActiveCategory] = useState<ConfigField['category']>('Gameplay');
    const [viewMode, setViewMode] = useState<'visual' | 'raw'>('visual');
    const [rawContent, setRawContent] = useState('');
    const [isDirty, setIsDirty] = useState(false);
    const [searchQuery, setSearchQuery] = useState('');
    const [filterType, setFilterType] = useState<'all' | 'modified' | 'important' | 'performance'>('all');
    const [expandedFields, setExpandedFields] = useState<Record<string, boolean>>({});
    const [isAllocatingPorts, setIsAllocatingPorts] = useState(false);
    const [selectedPresetId, setSelectedPresetId] = useState<string>('');
    const [isPresetsOpen, setIsPresetsOpen] = useState(false);
    const presetsRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
      const handleClickOutside = (event: MouseEvent) => {
        if (presetsRef.current && !presetsRef.current.contains(event.target as Node)) {
          setIsPresetsOpen(false);
        }
      };
      document.addEventListener('mousedown', handleClickOutside);
      return () => document.removeEventListener('mousedown', handleClickOutside);
    }, []);

    const categories: { name: ConfigField['category']; icon: string; desc: string }[] = [
      { name: 'Gameplay', icon: '🎮', desc: 'Rules for world difficulty, spawn rates, EXP, capture rates, and mechanics.' },
      { name: 'Combat', icon: '⚔️', desc: 'Damage multipliers for players, Pals, friendly fire, and PvP combat.' },
      { name: 'Survival', icon: '⛺', desc: 'Stamina, hunger, health regeneration, inventory weight, and penalties.' },
      { name: 'World & Building', icon: '🏰', desc: 'Resource gather yields, base camp worker limits, egg hatching, and raids.' },
      { name: 'Server Settings', icon: '🖥️', desc: 'Player capacity limits, server passwords, display name, ports, and RCON.' },
      { name: 'REST API', icon: '🔌', desc: 'Web REST API service state and HTTP listening ports.' },
      { name: 'Performance', icon: '⚡', desc: 'Cull distance, auto-save timers, physics drops, and server tick optimizations.' },
    ];

    useEffect(() => {
      loadConfig();
    }, [serverId]);

    const loadConfig = async () => {
      try {
        const cfg = await tauriCommands.getServerConfig(serverId);
        setConfig(cfg);
        setIsDirty(false);
      } catch (e: any) {
        showNotification('error', `Failed to load config: ${e}`);
      }
    };

    const loadRawConfig = async () => {
      try {
        const raw = await tauriCommands.getRawConfig(serverId);
        setRawContent(raw);
      } catch (e: any) {
        setRawContent(`# Failed to load: ${e}`);
      }
    };

    const handleFieldChange = (key: string, value: any) => {
      setConfig((prev: any) => ({ ...prev, [key]: value }));
      setIsDirty(true);
    };

    const handleIncrement = (field: ConfigField) => {
      const current = parseFloat(config[field.key] ?? field.defaultValue) || 0;
      const s = field.step || 0.1;
      const next = Math.min(field.max ?? Infinity, parseFloat((current + s).toFixed(2)));
      handleFieldChange(field.key, next);
    };

    const handleDecrement = (field: ConfigField) => {
      const current = parseFloat(config[field.key] ?? field.defaultValue) || 0;
      const s = field.step || 0.1;
      const next = Math.max(field.min ?? 0, parseFloat((current - s).toFixed(2)));
      handleFieldChange(field.key, next);
    };

    const handleResetField = (field: ConfigField) => {
      handleFieldChange(field.key, field.defaultValue);
    };

    const handleResetCategory = () => {
      if (!config) return;
      const updated = { ...config };
      configFields.filter((f) => f.category === activeCategory).forEach((f) => {
        updated[f.key] = f.defaultValue;
      });
      setConfig(updated);
      setIsDirty(true);
      showNotification('success', `Reset all ${activeCategory} settings to defaults`);
    };

    const handleResetAllModified = () => {
      if (!config) return;
      const updated = { ...config };
      configFields.forEach((f) => {
        updated[f.key] = f.defaultValue;
      });
      setConfig(updated);
      setIsDirty(true);
      setSelectedPresetId('vanilla');
      showNotification('success', 'Reset all modified settings to defaults');
    };

    const handleApplyPreset = (preset: ConfigPreset) => {
      if (!config) return;
      const updated = { ...config };
      Object.entries(preset.settings).forEach(([k, v]) => {
        updated[k] = v;
      });
      setConfig(updated);
      setIsDirty(true);
      setSelectedPresetId(preset.id);
      showNotification('success', `Applied preset: ${preset.name}`);
    };

    const handleAutoAllocatePorts = async () => {
      setIsAllocatingPorts(true);
      try {
        const ports = await tauriCommands.allocatePorts(serverId);
        setConfig((prev: any) => ({
          ...prev,
          publicPort: ports.gamePort,
          rconPort: ports.rconPort,
          restApiPort: ports.restApiPort,
        }));
        setIsDirty(true);
        showNotification(
          'success',
          `Ports allocated! Game: ${ports.gamePort}, RCON: ${ports.rconPort}, REST API: ${ports.restApiPort}`
        );
      } catch (e: any) {
        showNotification('error', `Failed to allocate ports: ${e}`);
      } finally {
        setIsAllocatingPorts(false);
      }
    };

    const handleAllocateIndividualPort = async (key: string) => {
      setIsAllocatingPorts(true);
      try {
        const ports = await tauriCommands.allocatePorts(serverId);
        let allocatedPort = 0;
        if (key === 'publicPort') allocatedPort = ports.gamePort;
        else if (key === 'rconPort') allocatedPort = ports.rconPort;
        else if (key === 'restApiPort') allocatedPort = ports.restApiPort;

        handleFieldChange(key, allocatedPort);
        showNotification('success', `Assigned available port: ${allocatedPort}`);
      } catch (e: any) {
        showNotification('error', `Failed to allocate port: ${e}`);
      } finally {
        setIsAllocatingPorts(false);
      }
    };

    const handleSave = async () => {
      try {
        if (viewMode === 'raw') {
          await tauriCommands.saveRawConfig(serverId, rawContent);
        } else {
          await tauriCommands.saveServerConfig(serverId, config);
        }
        showNotification('success', 'Configuration saved successfully');
        setIsDirty(false);

        // The global servers store (ports, slots, name, etc. shown everywhere from
        // the top bar to the Firewall tab) doesn't refresh on its own -- without this,
        // every other view keeps showing whatever was loaded when this page was first
        // opened until the user navigates away and back.
        const updatedServers = await tauriCommands.getServers();
        setServers(updatedServers);
      } catch (e: any) {
        showNotification('error', `Failed to save configuration: ${e}`);
      }
    };

    const toggleExpandField = (key: string) => {
      setExpandedFields((prev) => ({ ...prev, [key]: !prev[key] }));
    };

    // Calculate category modified stats
    const modifiedCount = useMemo(() => {
      if (!config) return 0;
      return configFields.filter((f) => config[f.key] !== undefined && config[f.key] !== f.defaultValue).length;
    }, [config]);

    const categoryStats = useMemo(() => {
      if (!config) return {};
      const map: Record<string, { total: number; modified: number }> = {};
      configFields.forEach((f) => {
        if (!map[f.category]) map[f.category] = { total: 0, modified: 0 };
        map[f.category].total += 1;
        if (config[f.key] !== undefined && config[f.key] !== f.defaultValue) {
          map[f.category].modified += 1;
        }
      });
      return map;
    }, [config]);

    const filteredFields = useMemo(() => {
      if (!config) return [];
      let list = configFields;

      // Filter by Search Query
      if (searchQuery.trim() !== '') {
        const q = searchQuery.toLowerCase();
        list = list.filter(
          (f) =>
            f.label.toLowerCase().includes(q) ||
            f.key.toLowerCase().includes(q) ||
            f.description.toLowerCase().includes(q) ||
            f.purpose.toLowerCase().includes(q)
        );
      } else {
        list = list.filter((f) => f.category === activeCategory);
      }

      // Filter by Tag pill
      if (filterType === 'modified') {
        list = list.filter((f) => config[f.key] !== undefined && config[f.key] !== f.defaultValue);
      } else if (filterType === 'important') {
        list = list.filter((f) => f.isImportant);
      } else if (filterType === 'performance') {
        list = list.filter((f) => f.impactTag === 'Performance' || f.performanceWarningThreshold !== undefined);
      }

      return list;
    }, [config, searchQuery, activeCategory, filterType]);

    if (!config) {
      return (
        <div className="flex items-center justify-center h-full">
          <div className="skeleton w-96 h-64 rounded-2xl" />
        </div>
      );
    }

    const currentCatMeta = categories.find((c) => c.name === activeCategory);

    return (
      <div className="flex flex-col h-full bg-dark-950/50 text-dark-100 font-sans">
        {/* ── Top Header Toolbar ────────────────────────────────────────── */}
        <div className="flex flex-wrap items-center justify-between gap-4 px-6 py-3.5 border-b border-dark-800/80 bg-dark-900/70 backdrop-blur-md shrink-0 relative z-30">
          {/* Mode Switcher & Presets */}
          <div className="flex items-center gap-3">
            <div className="flex p-0.5 rounded-xl bg-dark-950/90 border border-dark-800 shadow-inner">
              <button
                onClick={() => setViewMode('visual')}
                className={`px-3.5 py-1.5 text-xs font-semibold rounded-lg transition-all flex items-center gap-1.5 ${
                  viewMode === 'visual'
                    ? 'bg-primary-500/20 text-primary-300 border border-primary-500/40 shadow-sm'
                    : 'text-dark-400 hover:text-dark-200'
                }`}
              >
                <span>🎨 Visual Editor</span>
              </button>
              <button
                onClick={() => {
                  setViewMode('raw');
                  loadRawConfig();
                }}
                className={`px-3.5 py-1.5 text-xs font-semibold rounded-lg transition-all flex items-center gap-1.5 ${
                  viewMode === 'raw'
                    ? 'bg-primary-500/20 text-primary-300 border border-primary-500/40 shadow-sm'
                    : 'text-dark-400 hover:text-dark-200'
                }`}
              >
                <span>📝 Raw INI</span>
              </button>
            </div>

            {/* Presets Dropdown */}
            {viewMode === 'visual' && (
              <div className="relative group" ref={presetsRef}>
                <button
                  type="button"
                  onClick={() => setIsPresetsOpen((prev) => !prev)}
                  className="px-3.5 py-1.5 text-xs font-semibold rounded-xl bg-dark-800/90 hover:bg-dark-700/90 border border-dark-700/80 text-dark-200 flex items-center gap-2 transition-all shadow-sm focus:outline-none"
                >
                  <span>🎯 Server Presets</span>
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    className={`w-3.5 h-3.5 text-dark-400 transition-transform duration-200 ${isPresetsOpen ? 'rotate-180' : ''}`}
                    viewBox="0 0 20 20"
                    fill="currentColor"
                  >
                    <path fillRule="evenodd" d="M5.293 7.293a1 1 0 011.414 0L10 10.586l3.293-3.293a1 1 0 111.414 1.414l-4 4a1 1 0 01-1.414 0l-4-4a1 1 0 010-1.414z" clipRule="evenodd" />
                  </svg>
                </button>

                {/* Dropdown Menu */}
                <div className={`absolute left-0 top-full mt-2 ${isPresetsOpen ? 'block' : 'hidden group-hover:block'} w-80 p-2.5 bg-dark-900 border border-dark-700 rounded-2xl shadow-2xl z-50 animate-in fade-in slide-in-from-top-2`}>
                  <div className="px-2 py-1 mb-1 text-[10px] uppercase font-bold tracking-wider text-dark-400 border-b border-dark-800">
                    Apply 1-Click Server Presets
                  </div>
                  {CONFIG_PRESETS.map((p) => (
                    <button
                      key={p.id}
                      onClick={() => {
                        handleApplyPreset(p);
                        setIsPresetsOpen(false);
                      }}
                      className={`w-full text-left p-2.5 rounded-xl transition-all flex items-start gap-2.5 mb-1 border ${
                        selectedPresetId === p.id
                          ? 'bg-primary-500/15 border-primary-500/40 text-primary-300'
                          : 'hover:bg-dark-800/90 border-transparent text-dark-200'
                      }`}
                    >
                      <span className="text-lg leading-none mt-0.5">{p.icon}</span>
                      <div className="flex-1 min-w-0">
                        <div className="flex items-center justify-between">
                          <span className="text-xs font-bold text-dark-100">{p.name}</span>
                          <span className="text-[9px] px-1.5 py-0.3 rounded-md bg-dark-800 border border-dark-700 text-primary-400 font-mono font-bold">
                            {p.badge}
                          </span>
                        </div>
                        <p className="text-[10px] text-dark-400 mt-0.5 leading-relaxed">{p.description}</p>
                      </div>
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>

          {/* Action Buttons */}
          <div className="flex items-center gap-3">
            {isDirty && (
              <span className="text-xs text-warning-400 font-semibold flex items-center gap-1.5 animate-pulse bg-warning-500/10 px-2.5 py-1 rounded-lg border border-warning-500/30">
                <span className="w-2 h-2 rounded-full bg-warning-400"></span>
                Unsaved Changes
              </span>
            )}
            {viewMode === 'visual' && (
              <button
                onClick={handleAutoAllocatePorts}
                disabled={isAllocatingPorts}
                className="bg-primary-500/10 hover:bg-primary-500/20 text-primary-400 border border-primary-500/30 font-bold text-xs py-2 px-3.5 rounded-xl uppercase tracking-wider transition-all active:scale-95 disabled:opacity-50 flex items-center gap-1.5 shadow-sm"
              >
                <span>⚡ Auto-Allocate Ports</span>
              </button>
            )}
            <button onClick={handleSave} className="btn-success text-xs py-2 px-5 font-bold shadow-lg shadow-success-500/15 rounded-xl">
              Save Configuration
            </button>
          </div>
        </div>

        {/* ── Main Content Area ────────────────────────────────────────── */}
        {viewMode === 'visual' ? (
          <div className="flex flex-1 overflow-hidden">
            {/* Category Navigation Sidebar */}
            <div className="w-56 border-r border-dark-800/80 py-4 px-3 space-y-1.5 bg-dark-900/40 overflow-y-auto shrink-0 flex flex-col justify-between">
              <div className="space-y-1">
                <div className="px-2.5 py-1 text-[10px] uppercase font-bold tracking-wider text-dark-500">
                  Setting Categories
                </div>
                {categories.map((cat) => {
                  const stats = categoryStats[cat.name] || { total: 0, modified: 0 };
                  const isActive = activeCategory === cat.name && searchQuery.trim() === '';
                  return (
                    <button
                      key={cat.name}
                      onClick={() => {
                        setActiveCategory(cat.name);
                        setSearchQuery('');
                      }}
                      className={`w-full text-left px-3.5 py-2.5 rounded-xl text-xs font-semibold transition-all flex items-center justify-between group border ${
                        isActive
                          ? 'text-primary-300 bg-primary-500/15 border-primary-500/40 shadow-md'
                          : 'text-dark-400 hover:text-dark-100 hover:bg-dark-800/60 border-transparent'
                      }`}
                    >
                      <div className="flex items-center gap-2.5">
                        <span className="text-base leading-none">{cat.icon}</span>
                        <span>{cat.name}</span>
                      </div>
                      <div className="flex items-center gap-1.5">
                        {stats.modified > 0 && (
                          <span className="text-[9px] bg-warning-500/20 text-warning-400 border border-warning-500/40 px-1.5 py-0.2 rounded-full font-bold">
                            {stats.modified}
                          </span>
                        )}
                        <span className="text-[10px] text-dark-500 font-mono">({stats.total})</span>
                      </div>
                    </button>
                  );
                })}
              </div>

              {/* Total Modified Summary Card */}
              {modifiedCount > 0 && (
                <div className="mt-6 p-3.5 rounded-2xl bg-warning-500/10 border border-warning-500/30 text-warning-300 text-xs space-y-2">
                  <div className="font-bold flex items-center justify-between">
                    <span>Modified Settings</span>
                    <span className="font-mono text-base font-black px-2 py-0.5 bg-warning-500/20 rounded-md">
                      {modifiedCount}
                    </span>
                  </div>
                  <p className="text-[11px] text-warning-300/80 leading-relaxed">
                    {modifiedCount} settings differ from Palworld default values.
                  </p>
                  <button
                    onClick={handleResetAllModified}
                    className="w-full text-center py-1.5 px-2 text-[10px] font-bold rounded-lg bg-warning-500/20 hover:bg-warning-500/30 text-warning-300 border border-warning-500/40 transition-all uppercase tracking-wider"
                  >
                    Reset All to Default
                  </button>
                </div>
              )}
            </div>

            {/* Main Settings List */}
            <div className="flex-1 overflow-y-auto p-6 space-y-5">
              {/* Filter & Search Bar Panel */}
              <div className="flex flex-wrap items-center justify-between gap-3 p-3.5 rounded-2xl bg-dark-900/60 border border-dark-800/80 shadow-sm">
                {/* Search Bar */}
                <div className="relative flex-1 min-w-[260px]">
                  <input
                    type="text"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    className="w-full bg-dark-950/90 border border-dark-700/80 rounded-xl text-xs pl-9 pr-9 py-2 text-dark-100 placeholder-dark-500 focus:outline-none focus:border-primary-500/60 transition-all"
                    placeholder="Search by setting name, parameter, or keyword..."
                  />
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    className="w-4 h-4 text-dark-500 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none"
                    viewBox="0 0 20 20"
                    fill="currentColor"
                  >
                    <path fillRule="evenodd" d="M8 4a4 4 0 100 8 4 4 0 000-8zM2 8a6 6 0 1110.89 3.476l4.817 4.817a1 1 0 01-1.414 1.414l-4.816-4.816A6 6 0 012 8z" clipRule="evenodd" />
                  </svg>
                  {searchQuery && (
                    <button
                      onClick={() => setSearchQuery('')}
                      className="absolute right-3 top-1/2 -translate-y-1/2 text-dark-400 hover:text-dark-200 text-xs font-bold"
                    >
                      ✕
                    </button>
                  )}
                </div>

                {/* Filter Tag Pills */}
                <div className="flex items-center gap-1.5 bg-dark-950/90 p-1 rounded-xl border border-dark-800">
                  <button
                    onClick={() => setFilterType('all')}
                    className={`px-3 py-1.5 text-xs font-semibold rounded-lg transition-all ${
                      filterType === 'all' ? 'bg-primary-500/20 text-primary-300 border border-primary-500/30' : 'text-dark-400 hover:text-dark-200'
                    }`}
                  >
                    All Settings
                  </button>
                  <button
                    onClick={() => setFilterType('modified')}
                    className={`px-3 py-1.5 text-xs font-semibold rounded-lg transition-all flex items-center gap-1.5 ${
                      filterType === 'modified' ? 'bg-warning-500/20 text-warning-300 border border-warning-500/30' : 'text-dark-400 hover:text-dark-200'
                    }`}
                  >
                    <span>Modified</span>
                    {modifiedCount > 0 && (
                      <span className="px-1.5 py-0.2 bg-warning-500/30 text-warning-300 text-[10px] rounded-full font-bold">
                        {modifiedCount}
                      </span>
                    )}
                  </button>
                  <button
                    onClick={() => setFilterType('important')}
                    className={`px-3 py-1.5 text-xs font-semibold rounded-lg transition-all ${
                      filterType === 'important' ? 'bg-primary-500/20 text-primary-300 border border-primary-500/30' : 'text-dark-400 hover:text-dark-200'
                    }`}
                  >
                    ★ Important
                  </button>
                  <button
                    onClick={() => setFilterType('performance')}
                    className={`px-3 py-1.5 text-xs font-semibold rounded-lg transition-all ${
                      filterType === 'performance' ? 'bg-error-500/20 text-error-300 border border-error-500/30' : 'text-dark-400 hover:text-dark-200'
                    }`}
                  >
                    ⚡ Performance
                  </button>
                </div>
              </div>

              {/* Section Title Banner */}
              {searchQuery.trim() === '' ? (
                <div className="flex items-center justify-between pt-1 pb-2">
                  <div>
                    <div className="flex items-center gap-2.5">
                      <span className="text-2xl leading-none">{currentCatMeta?.icon}</span>
                      <h3 className="text-lg font-bold text-dark-100 tracking-wide">{activeCategory} Settings</h3>
                    </div>
                    <p className="text-xs text-dark-400 mt-1">{currentCatMeta?.desc}</p>
                  </div>
                  <button
                    onClick={handleResetCategory}
                    className="text-xs text-dark-400 hover:text-warning-400 px-3 py-1.5 rounded-xl border border-dark-800 hover:border-warning-500/40 bg-dark-900/80 transition-all font-semibold flex items-center gap-1.5"
                    title="Reset all settings in this category to default"
                  >
                    <span>🔄 Reset Category Defaults</span>
                  </button>
                </div>
              ) : (
                <div className="pt-1 pb-2 flex items-center justify-between">
                  <h3 className="text-base font-bold text-dark-100">
                    Search Results for <span className="text-primary-400">"{searchQuery}"</span>
                  </h3>
                  <span className="text-xs text-dark-400 font-mono">Found {filteredFields.length} settings</span>
                </div>
              )}

              {/* No results notice */}
              {filteredFields.length === 0 ? (
                <div className="text-center py-20 bg-dark-900/40 rounded-3xl border border-dark-800/60">
                  <div className="text-4xl mb-3">🔍</div>
                  <p className="text-base font-semibold text-dark-200">No settings match your current search or filter</p>
                  <p className="text-xs text-dark-400 mt-1">Try clearing your search text or switching to "All Settings".</p>
                </div>
              ) : (
                <div className="space-y-4">
                  {filteredFields.map((field) => {
                    const currentValue = config[field.key] ?? field.defaultValue;
                    const isModified = currentValue !== field.defaultValue;
                    const isExpanded = expandedFields[field.key];
                    const isPerfWarning =
                      field.performanceWarningThreshold !== undefined &&
                      typeof currentValue === 'number' &&
                      currentValue > field.performanceWarningThreshold;

                    return (
                      <div
                        key={field.key}
                        className={`p-5 rounded-2xl border transition-all duration-200 ${
                          isPerfWarning
                            ? 'bg-dark-900/90 border-error-500/50 shadow-xl shadow-error-500/5'
                            : isModified
                            ? 'bg-dark-900/80 border-warning-500/40 shadow-lg'
                            : 'bg-dark-900/50 border-dark-800/80 hover:border-dark-700/80 hover:bg-dark-900/70'
                        }`}
                      >
                        <div className="flex flex-col lg:flex-row lg:items-center justify-between gap-5">
                          {/* Left Column - Meta & Info */}
                          <div className="flex-1 min-w-0 pr-2">
                            <div className="flex items-center gap-2 flex-wrap">
                              <label className="text-sm font-bold text-dark-100 tracking-wide">
                                {field.label}
                              </label>

                              <span className="text-xs font-mono text-dark-500 font-semibold">
                                ({field.key})
                              </span>

                              {/* Unit Badge */}
                              {field.unit && (
                                <span className="text-[10px] font-mono px-1.5 py-0.3 rounded bg-dark-800 border border-dark-700 text-primary-400 font-bold">
                                  {field.unit}
                                </span>
                              )}

                              {/* Impact Badge */}
                              {field.impactTag && (
                                <span
                                  className={`text-[10px] px-2 py-0.3 rounded-md border font-bold tracking-wider uppercase ${
                                    field.impactTag === 'Performance'
                                      ? 'bg-error-500/15 text-error-400 border-error-500/40'
                                      : field.impactTag === 'Progression'
                                      ? 'bg-primary-500/15 text-primary-400 border-primary-500/40'
                                      : 'bg-dark-800 text-dark-300 border-dark-700'
                                  }`}
                                >
                                  {field.impactTag}
                                </span>
                              )}

                              {field.isImportant && (
                                <span className="text-[10px] bg-warning-500/20 text-warning-400 border border-warning-500/40 px-2 py-0.3 rounded-md font-bold uppercase tracking-wider">
                                  ★ Important
                                </span>
                              )}

                              {isModified && (
                                <span className="text-[10px] bg-warning-500/20 text-warning-300 border border-warning-500/40 px-2 py-0.3 rounded-md font-mono font-bold">
                                  Modified
                                </span>
                              )}

                              {searchQuery.trim() !== '' && (
                                <span className="text-[10px] bg-dark-800 text-dark-400 px-2 py-0.3 rounded border border-dark-700 uppercase tracking-wider font-semibold">
                                  {field.category}
                                </span>
                              )}
                            </div>

                            {/* Description text */}
                            <p className="text-xs text-dark-300 mt-1.5 leading-relaxed">{field.description}</p>

                            {/* Info Row */}
                            <div className="flex items-center gap-4 mt-2 text-xs text-dark-400">
                              <span className="font-mono text-[11px] text-dark-400">
                                Default: <strong className="text-dark-200">{String(field.defaultValue)}{field.unit ? ` ${field.unit}` : ''}</strong>
                              </span>

                              <button
                                onClick={() => toggleExpandField(field.key)}
                                className="text-primary-400 hover:text-primary-300 font-semibold underline underline-offset-2 flex items-center gap-1.5 transition-colors"
                              >
                                <span>{isExpanded ? 'Hide Purpose & Impact' : 'What purpose & impact?'}</span>
                                <svg
                                  xmlns="http://www.w3.org/2000/svg"
                                  className={`w-3.5 h-3.5 transition-transform ${isExpanded ? 'rotate-180' : ''}`}
                                  viewBox="0 0 20 20"
                                  fill="currentColor"
                                >
                                  <path fillRule="evenodd" d="M5.293 7.293a1 1 0 011.414 0L10 10.586l3.293-3.293a1 1 0 111.414 1.414l-4 4a1 1 0 01-1.414 0l-4-4a1 1 0 010-1.414z" clipRule="evenodd" />
                                </svg>
                              </button>

                              {isModified && (
                                <button
                                  onClick={() => handleResetField(field)}
                                  className="text-dark-400 hover:text-warning-400 text-xs flex items-center gap-1 ml-auto transition-colors font-medium"
                                  title="Reset setting to default"
                                >
                                  <span>🔄 Reset Default</span>
                                </button>
                              )}
                            </div>
                          </div>

                          {/* Right Column - Controls */}
                          <div className="w-full lg:w-72 shrink-0 flex flex-col justify-center bg-dark-950/60 p-3 rounded-xl border border-dark-800/60">
                            {/* Number Input with Steppers & Range Slider */}
                            {field.type === 'number' && (
                              <div className="space-y-2">
                                <div className="flex items-center gap-1.5">
                                  <button
                                    onClick={() => handleDecrement(field)}
                                    className="w-8 h-8 rounded-lg bg-dark-900 hover:bg-dark-800 border border-dark-700 text-dark-300 hover:text-dark-100 font-bold flex items-center justify-center transition-all active:scale-95 shrink-0"
                                    title="Decrease"
                                  >
                                    -
                                  </button>

                                  <div className="relative flex-1">
                                    <input
                                      type="number"
                                      value={currentValue}
                                      onChange={(e) => handleFieldChange(field.key, parseFloat(e.target.value) || 0)}
                                      min={field.min}
                                      max={field.max}
                                      step={field.step}
                                      className="w-full bg-dark-900 border border-dark-700 rounded-lg px-2.5 py-1.5 text-xs font-mono text-primary-300 font-bold text-center focus:outline-none focus:border-primary-500/60"
                                    />
                                    {field.unit && (
                                      <span className="absolute right-2 top-1/2 -translate-y-1/2 text-[10px] text-dark-500 font-mono font-bold pointer-events-none">
                                        {field.unit}
                                      </span>
                                    )}
                                  </div>

                                  <button
                                    onClick={() => handleIncrement(field)}
                                    className="w-8 h-8 rounded-lg bg-dark-900 hover:bg-dark-800 border border-dark-700 text-dark-300 hover:text-dark-100 font-bold flex items-center justify-center transition-all active:scale-95 shrink-0"
                                    title="Increase"
                                  >
                                    +
                                  </button>

                                  {(field.key === 'publicPort' || field.key === 'rconPort' || field.key === 'restApiPort') && (
                                    <button
                                      onClick={() => handleAllocateIndividualPort(field.key)}
                                      disabled={isAllocatingPorts}
                                      className="bg-primary-500/15 hover:bg-primary-500/25 text-primary-400 border border-primary-500/40 px-2.5 py-1.5 rounded-lg text-[10px] font-black uppercase tracking-wider transition-all disabled:opacity-50 shrink-0"
                                      title="Find and assign an available port"
                                    >
                                      Auto-Pick
                                    </button>
                                  )}
                                </div>

                                {field.min !== undefined && field.max !== undefined && (() => {
                                  const minVal = field.min;
                                  const maxVal = field.max;
                                  const curr = typeof currentValue === 'number' ? currentValue : minVal;
                                  const pct = Math.min(100, Math.max(0, ((curr - minVal) / (maxVal - minVal)) * 100));
                                  const defaultPct = field.defaultValue !== undefined && typeof field.defaultValue === 'number'
                                    ? Math.min(100, Math.max(0, ((field.defaultValue - minVal) / (maxVal - minVal)) * 100))
                                    : null;

                                  return (
                                    <div className="space-y-1.5 pt-1 relative">
                                      <div className="relative flex items-center py-1">
                                        <input
                                          type="range"
                                          min={minVal}
                                          max={maxVal}
                                          step={field.step || 0.1}
                                          value={curr}
                                          onChange={(e) => handleFieldChange(field.key, parseFloat(e.target.value))}
                                          className="modern-slider"
                                          style={{
                                            background: `linear-gradient(to right, #00D9FF 0%, #00D9FF ${pct}%, #1E293B ${pct}%, #1E293B 100%)`
                                          }}
                                        />
                                        {/* Default Baseline Marker Pin */}
                                        {defaultPct !== null && defaultPct >= 0 && defaultPct <= 100 && (
                                          <div
                                            className="absolute top-1/2 -translate-y-1/2 w-1.5 h-3.5 bg-dark-500 hover:bg-warning-400 rounded-full cursor-pointer z-10 transition-colors shadow-sm"
                                            style={{ left: `calc(${defaultPct}% - 3px)` }}
                                            title={`Default Baseline: ${field.defaultValue}${field.unit ? field.unit : ''} (Click to reset)`}
                                            onClick={() => handleResetField(field)}
                                          />
                                        )}
                                      </div>
                                      <div className="flex justify-between text-[10px] font-mono text-dark-400 font-semibold px-0.5">
                                        <span>{minVal}{field.unit ? field.unit : ''}</span>
                                        {field.defaultValue !== undefined && typeof field.defaultValue === 'number' && (
                                          <span
                                            className="text-[9px] text-dark-500 hover:text-warning-400 cursor-pointer transition-colors"
                                            onClick={() => handleResetField(field)}
                                            title="Click to reset to default"
                                          >
                                            Default: {field.defaultValue}{field.unit ? field.unit : ''}
                                          </span>
                                        )}
                                        <span>{maxVal}{field.unit ? field.unit : ''}</span>
                                      </div>
                                    </div>
                                  );
                                })()}
                              </div>
                            )}

                            {/* Boolean Switch Toggle */}
                            {field.type === 'boolean' && (
                              <div className="flex items-center justify-between p-1">
                                <span className={`text-xs font-bold font-mono ${currentValue ? 'text-primary-400' : 'text-dark-500'}`}>
                                  {currentValue ? 'ENABLED' : 'DISABLED'}
                                </span>
                                <button
                                  onClick={() => handleFieldChange(field.key, !currentValue)}
                                  className={`w-14 h-7 rounded-full transition-all relative ${
                                    currentValue ? 'bg-primary-500/30 border border-primary-500/60 shadow-lg shadow-primary-500/10' : 'bg-dark-800 border border-dark-700'
                                  }`}
                                >
                                  <div
                                    className={`absolute top-0.5 w-6 h-6 rounded-full transition-all flex items-center justify-center text-[10px] font-black ${
                                      currentValue ? 'left-7 bg-primary-400 text-dark-950 shadow-md' : 'left-0.5 bg-dark-500 text-dark-900'
                                    }`}
                                  >
                                    {currentValue ? '✓' : '✕'}
                                  </div>
                                </button>
                              </div>
                            )}

                            {/* Select Dropdown */}
                            {field.type === 'select' && (
                              <CustomSelect
                                options={field.options?.map((opt) => ({ value: opt, label: opt })) || []}
                                value={currentValue}
                                onChange={(val) => handleFieldChange(field.key, val)}
                              />
                            )}

                            {/* String Input */}
                            {field.type === 'string' && (
                              <div className="space-y-1">
                                <input
                                  type="text"
                                  value={currentValue}
                                  onChange={(e) => handleFieldChange(field.key, e.target.value)}
                                  className={`bg-dark-900 border border-dark-700 rounded-lg px-3 py-1.5 text-xs text-dark-100 w-full focus:outline-none focus:border-primary-500/60 ${
                                    field.key === 'adminPassword' && currentValue && !/^[\x00-\x7F]*$/.test(currentValue)
                                      ? 'border-error-500/60 focus:border-error-500'
                                      : ''
                                  }`}
                                />
                                {field.key === 'adminPassword' && currentValue && !/^[\x00-\x7F]*$/.test(currentValue) && (
                                  <span className="text-[10px] text-error-400 font-medium block">
                                    ASCII characters only required for Admin Password.
                                  </span>
                                )}
                              </div>
                            )}
                          </div>
                        </div>

                        {/* Performance Warning Banner */}
                        {isPerfWarning && (
                          <div className="mt-3.5 p-3 rounded-xl bg-error-500/10 border border-error-500/40 text-error-300 text-xs flex items-start gap-2.5 animate-in fade-in">
                            <span className="text-lg leading-none">⚠️</span>
                            <div>
                              <div className="font-bold text-xs">Server Performance Impact Warning</div>
                              <p className="text-xs text-error-300/90 mt-0.5 leading-relaxed">
                                {field.performanceWarningMessage}
                              </p>
                            </div>
                          </div>
                        )}

                        {/* ── Expandable Purpose & Impact Card ────────────────────── */}
                        {isExpanded && (
                          <div className="mt-4 pt-4 border-t border-dark-800/90 grid grid-cols-1 md:grid-cols-2 gap-4 text-xs bg-dark-950/70 p-4 rounded-xl border border-primary-500/20 animate-in fade-in slide-in-from-top-1">
                            <div className="space-y-2">
                              <div className="text-xs font-bold uppercase tracking-wider text-primary-400 flex items-center gap-1.5">
                                <span>🎯 Game Purpose</span>
                              </div>
                              <p className="text-dark-200 leading-relaxed text-xs">{field.purpose}</p>
                              {field.recommendedRange && (
                                <div className="mt-2 text-xs text-dark-400 bg-dark-900/60 p-2 rounded-lg border border-dark-800">
                                  <span className="font-bold text-dark-200">Recommended Range:</span> {field.recommendedRange}
                                </div>
                              )}
                            </div>

                            <div className="space-y-2.5 border-t md:border-t-0 md:border-l border-dark-800/80 pt-3 md:pt-0 md:pl-4">
                              {field.higherValueEffect && (
                                <div>
                                  <div className="text-xs font-bold uppercase tracking-wider text-success-400 flex items-center gap-1.5">
                                    <span>▲ Higher Values Impact</span>
                                  </div>
                                  <p className="text-dark-300 text-xs leading-relaxed mt-0.5">{field.higherValueEffect}</p>
                                </div>
                              )}
                              {field.lowerValueEffect && (
                                <div>
                                  <div className="text-xs font-bold uppercase tracking-wider text-warning-400 flex items-center gap-1.5">
                                    <span>▼ Lower Values Impact</span>
                                  </div>
                                  <p className="text-dark-300 text-xs leading-relaxed mt-0.5">{field.lowerValueEffect}</p>
                                </div>
                              )}
                            </div>
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          </div>
        ) : (
          /* Raw INI View */
          <div className="flex-1 p-6 overflow-hidden flex flex-col">
            <div className="mb-3 text-xs text-dark-400 flex items-center justify-between">
              <span>Direct INI configuration editing (`PalWorldSettings.ini` format)</span>
              <span className="font-mono text-[11px] text-dark-500">Edit with care</span>
            </div>
            <textarea
              value={rawContent}
              onChange={(e) => {
                setRawContent(e.target.value);
                setIsDirty(true);
              }}
              className="w-full flex-1 font-mono text-xs bg-dark-950 border border-dark-800 rounded-2xl p-5 text-dark-200 resize-none focus:outline-none focus:border-primary-500/60 leading-relaxed shadow-inner"
              spellCheck={false}
            />
          </div>
        )}
      </div>
    );
  }
);

ConfigEditor.displayName = 'ConfigEditor';
