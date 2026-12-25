fill ~16 ~-49 ~-48 ~47 ~-18 ~-17 minecraft:air
fill ~16 ~-17 ~-48 ~47 ~14 ~-17 minecraft:air
fill ~16 ~15 ~-48 ~47 ~46 ~-17 minecraft:air
fill ~16 ~47 ~-48 ~47 ~78 ~-17 minecraft:air
place template minecraft:eldravar/lobby/16 ~16 ~-49 ~-48
execute if block ~47 ~28 ~-46 minecraft:light_blue_concrete run scoreboard players add #pedacos_lobby eld 1
