fill ~-112 ~-49 ~48 ~-81 ~-18 ~79 minecraft:air
fill ~-112 ~-17 ~48 ~-81 ~14 ~79 minecraft:air
fill ~-112 ~15 ~48 ~-81 ~46 ~79 minecraft:air
fill ~-112 ~47 ~48 ~-81 ~78 ~79 minecraft:air
place template minecraft:eldravar/lobby/33 ~-112 ~-49 ~48
execute if block ~-81 ~3 ~71 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
