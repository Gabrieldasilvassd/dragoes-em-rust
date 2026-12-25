fill ~-48 ~-49 ~-112 ~-17 ~-18 ~-81 minecraft:air
fill ~-48 ~-17 ~-112 ~-17 ~14 ~-81 minecraft:air
fill ~-48 ~15 ~-112 ~-17 ~46 ~-81 minecraft:air
fill ~-48 ~47 ~-112 ~-17 ~78 ~-81 minecraft:air
place template minecraft:eldravar/lobby/1 ~-48 ~-49 ~-112
execute if block ~-17 ~35 ~-85 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_lobby eld 1
