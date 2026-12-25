fill ~-16 ~-49 ~-80 ~15 ~-18 ~-49 minecraft:air
fill ~-16 ~-17 ~-80 ~15 ~14 ~-49 minecraft:air
fill ~-16 ~15 ~-80 ~15 ~46 ~-49 minecraft:air
fill ~-16 ~47 ~-80 ~15 ~78 ~-49 minecraft:air
place template minecraft:eldravar/lobby/8 ~-16 ~-49 ~-80
execute if block ~5 ~5 ~-50 minecraft:dark_oak_planks run scoreboard players add #pedacos_lobby eld 1
