fill ~48 ~-49 ~-112 ~79 ~-18 ~-81 minecraft:air
fill ~48 ~-17 ~-112 ~79 ~14 ~-81 minecraft:air
fill ~48 ~15 ~-112 ~79 ~46 ~-81 minecraft:air
fill ~48 ~47 ~-112 ~79 ~78 ~-81 minecraft:air
place template minecraft:eldravar/lobby/4 ~48 ~-49 ~-112
execute if block ~53 ~2 ~-89 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
