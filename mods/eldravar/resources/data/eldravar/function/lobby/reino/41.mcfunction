fill ~-48 ~-49 ~80 ~-17 ~-18 ~111 minecraft:air
fill ~-48 ~-17 ~80 ~-17 ~14 ~111 minecraft:air
fill ~-48 ~15 ~80 ~-17 ~46 ~111 minecraft:air
fill ~-48 ~47 ~80 ~-17 ~78 ~111 minecraft:air
place template minecraft:eldravar/lobby/41 ~-48 ~-49 ~80
execute if block ~-30 ~17 ~82 minecraft:bricks run scoreboard players add #pedacos_lobby eld 1
