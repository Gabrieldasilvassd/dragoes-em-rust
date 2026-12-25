fill ~-16 ~-49 ~48 ~15 ~-18 ~79 minecraft:air
fill ~-16 ~-17 ~48 ~15 ~14 ~79 minecraft:air
fill ~-16 ~15 ~48 ~15 ~46 ~79 minecraft:air
fill ~-16 ~47 ~48 ~15 ~78 ~79 minecraft:air
place template minecraft:eldravar/lobby/36 ~-16 ~-49 ~48
execute if block ~11 ~36 ~70 minecraft:blue_concrete_slab run scoreboard players add #pedacos_lobby eld 1
