fill ~16 ~-49 ~-112 ~47 ~-18 ~-81 minecraft:air
fill ~16 ~-17 ~-112 ~47 ~14 ~-81 minecraft:air
fill ~16 ~15 ~-112 ~47 ~46 ~-81 minecraft:air
fill ~16 ~47 ~-112 ~47 ~78 ~-81 minecraft:air
place template minecraft:eldravar/lobby/3 ~16 ~-49 ~-112
execute if block ~16 ~36 ~-86 minecraft:blue_concrete run scoreboard players add #pedacos_lobby eld 1
