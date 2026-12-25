fill ~-48 ~-49 ~-80 ~-17 ~-18 ~-49 minecraft:air
fill ~-48 ~-17 ~-80 ~-17 ~14 ~-49 minecraft:air
fill ~-48 ~15 ~-80 ~-17 ~46 ~-49 minecraft:air
fill ~-48 ~47 ~-80 ~-17 ~78 ~-49 minecraft:air
place template minecraft:eldravar/lobby/7 ~-48 ~-49 ~-80
execute if block ~-48 ~12 ~-59 minecraft:blue_concrete_slab run scoreboard players add #pedacos_lobby eld 1
