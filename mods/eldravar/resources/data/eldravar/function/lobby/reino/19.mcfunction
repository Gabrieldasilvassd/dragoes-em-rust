fill ~-112 ~-49 ~-16 ~-81 ~-18 ~15 minecraft:air
fill ~-112 ~-17 ~-16 ~-81 ~14 ~15 minecraft:air
fill ~-112 ~15 ~-16 ~-81 ~46 ~15 minecraft:air
fill ~-112 ~47 ~-16 ~-81 ~78 ~15 minecraft:air
place template minecraft:eldravar/lobby/19 ~-112 ~-49 ~-16
execute if block ~-81 ~17 ~8 minecraft:blue_concrete run scoreboard players add #pedacos_lobby eld 1
