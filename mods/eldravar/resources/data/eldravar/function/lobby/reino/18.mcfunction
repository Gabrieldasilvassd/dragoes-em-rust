fill ~80 ~-49 ~-48 ~111 ~-18 ~-17 minecraft:air
fill ~80 ~-17 ~-48 ~111 ~14 ~-17 minecraft:air
fill ~80 ~15 ~-48 ~111 ~46 ~-17 minecraft:air
fill ~80 ~47 ~-48 ~111 ~78 ~-17 minecraft:air
place template minecraft:eldravar/lobby/18 ~80 ~-49 ~-48
execute if block ~95 ~18 ~-17 minecraft:stone_bricks run scoreboard players add #pedacos_lobby eld 1
