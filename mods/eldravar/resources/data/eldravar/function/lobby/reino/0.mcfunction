fill ~-80 ~-49 ~-112 ~-49 ~-18 ~-81 minecraft:air
fill ~-80 ~-17 ~-112 ~-49 ~14 ~-81 minecraft:air
fill ~-80 ~15 ~-112 ~-49 ~46 ~-81 minecraft:air
fill ~-80 ~47 ~-112 ~-49 ~78 ~-81 minecraft:air
place template minecraft:eldravar/lobby/0 ~-80 ~-49 ~-112
execute if block ~-62 ~2 ~-81 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
