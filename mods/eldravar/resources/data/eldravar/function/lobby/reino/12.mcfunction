fill ~-112 ~-49 ~-48 ~-81 ~-18 ~-17 minecraft:air
fill ~-112 ~-17 ~-48 ~-81 ~14 ~-17 minecraft:air
fill ~-112 ~15 ~-48 ~-81 ~46 ~-17 minecraft:air
fill ~-112 ~47 ~-48 ~-81 ~78 ~-17 minecraft:air
place template minecraft:eldravar/lobby/12 ~-112 ~-49 ~-48
execute if block ~-81 ~17 ~-24 minecraft:blue_concrete run scoreboard players add #pedacos_lobby eld 1
