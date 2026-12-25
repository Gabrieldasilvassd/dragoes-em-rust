fill ~-48 ~-49 ~-16 ~-17 ~-18 ~15 minecraft:air
fill ~-48 ~-17 ~-16 ~-17 ~14 ~15 minecraft:air
fill ~-48 ~15 ~-16 ~-17 ~46 ~15 minecraft:air
fill ~-48 ~47 ~-16 ~-17 ~78 ~15 minecraft:air
place template minecraft:eldravar/lobby/21 ~-48 ~-49 ~-16
execute if block ~-18 ~31 ~-6 minecraft:cyan_concrete run scoreboard players add #pedacos_lobby eld 1
