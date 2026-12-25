fill ~-112 ~-49 ~-80 ~-81 ~-18 ~-49 minecraft:air
fill ~-112 ~-17 ~-80 ~-81 ~14 ~-49 minecraft:air
fill ~-112 ~15 ~-80 ~-81 ~46 ~-49 minecraft:air
fill ~-112 ~47 ~-80 ~-81 ~78 ~-49 minecraft:air
place template minecraft:eldravar/lobby/5 ~-112 ~-49 ~-80
execute if block ~-87 ~3 ~-62 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
