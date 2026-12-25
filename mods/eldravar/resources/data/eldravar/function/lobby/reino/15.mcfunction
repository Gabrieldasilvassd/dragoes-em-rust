fill ~-16 ~-49 ~-48 ~15 ~-18 ~-17 minecraft:air
fill ~-16 ~-17 ~-48 ~15 ~14 ~-17 minecraft:air
fill ~-16 ~15 ~-48 ~15 ~46 ~-17 minecraft:air
fill ~-16 ~47 ~-48 ~15 ~78 ~-17 minecraft:air
place template minecraft:eldravar/lobby/15 ~-16 ~-49 ~-48
execute if block ~5 ~5 ~-30 minecraft:dark_oak_planks run scoreboard players add #pedacos_lobby eld 1
