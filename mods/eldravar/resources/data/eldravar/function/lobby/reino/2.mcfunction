fill ~-16 ~-49 ~-112 ~15 ~-18 ~-81 minecraft:air
fill ~-16 ~-17 ~-112 ~15 ~14 ~-81 minecraft:air
fill ~-16 ~15 ~-112 ~15 ~46 ~-81 minecraft:air
fill ~-16 ~47 ~-112 ~15 ~78 ~-81 minecraft:air
place template minecraft:eldravar/lobby/2 ~-16 ~-49 ~-112
execute if block ~15 ~35 ~-85 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_lobby eld 1
