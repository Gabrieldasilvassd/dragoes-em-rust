fill ~48 ~-49 ~-16 ~79 ~-18 ~15 minecraft:air
fill ~48 ~-17 ~-16 ~79 ~14 ~15 minecraft:air
fill ~48 ~15 ~-16 ~79 ~46 ~15 minecraft:air
fill ~48 ~47 ~-16 ~79 ~78 ~15 minecraft:air
place template minecraft:eldravar/lobby/24 ~48 ~-49 ~-16
execute if block ~58 ~18 ~15 minecraft:stone_bricks run scoreboard players add #pedacos_lobby eld 1
