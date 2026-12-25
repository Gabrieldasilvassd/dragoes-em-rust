fill ~80 ~-49 ~16 ~111 ~-18 ~47 minecraft:air
fill ~80 ~-17 ~16 ~111 ~14 ~47 minecraft:air
fill ~80 ~15 ~16 ~111 ~46 ~47 minecraft:air
fill ~80 ~47 ~16 ~111 ~78 ~47 minecraft:air
place template minecraft:eldravar/lobby/32 ~80 ~-49 ~16
execute if block ~81 ~18 ~25 minecraft:andesite run scoreboard players add #pedacos_lobby eld 1
