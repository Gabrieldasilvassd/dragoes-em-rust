fill ~80 ~-49 ~-16 ~111 ~-18 ~15 minecraft:air
fill ~80 ~-17 ~-16 ~111 ~14 ~15 minecraft:air
fill ~80 ~15 ~-16 ~111 ~46 ~15 minecraft:air
fill ~80 ~47 ~-16 ~111 ~78 ~15 minecraft:air
place template minecraft:eldravar/lobby/25 ~80 ~-49 ~-16
execute if block ~99 ~18 ~14 minecraft:andesite run scoreboard players add #pedacos_lobby eld 1
