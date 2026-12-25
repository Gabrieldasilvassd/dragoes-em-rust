fill ~-80 ~-49 ~-16 ~-49 ~-18 ~15 minecraft:air
fill ~-80 ~-17 ~-16 ~-49 ~14 ~15 minecraft:air
fill ~-80 ~15 ~-16 ~-49 ~46 ~15 minecraft:air
fill ~-80 ~47 ~-16 ~-49 ~78 ~15 minecraft:air
place template minecraft:eldravar/lobby/20 ~-80 ~-49 ~-16
execute if block ~-79 ~17 ~8 minecraft:blue_concrete run scoreboard players add #pedacos_lobby eld 1
