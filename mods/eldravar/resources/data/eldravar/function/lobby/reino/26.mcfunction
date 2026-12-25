fill ~-112 ~-49 ~16 ~-81 ~-18 ~47 minecraft:air
fill ~-112 ~-17 ~16 ~-81 ~14 ~47 minecraft:air
fill ~-112 ~15 ~16 ~-81 ~46 ~47 minecraft:air
fill ~-112 ~47 ~16 ~-81 ~78 ~47 minecraft:air
place template minecraft:eldravar/lobby/26 ~-112 ~-49 ~16
execute if block ~-81 ~17 ~40 minecraft:blue_concrete run scoreboard players add #pedacos_lobby eld 1
