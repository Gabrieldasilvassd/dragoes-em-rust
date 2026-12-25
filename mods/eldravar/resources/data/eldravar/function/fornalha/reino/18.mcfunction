fill ~-61 ~-54 ~-1 ~-30 ~-23 ~30 minecraft:air
fill ~-61 ~-22 ~-1 ~-30 ~9 ~30 minecraft:air
fill ~-61 ~10 ~-1 ~-30 ~41 ~30 minecraft:air
place template minecraft:eldravar/fornalha/18 ~-61 ~-54 ~-1
execute if block ~-60 ~24 ~30 minecraft:red_nether_bricks run scoreboard players add #pedacos_fornalha eld 1
