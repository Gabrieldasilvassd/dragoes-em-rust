fill ~35 ~-54 ~-33 ~66 ~-23 ~-2 minecraft:air
fill ~35 ~-22 ~-33 ~66 ~9 ~-2 minecraft:air
fill ~35 ~10 ~-33 ~66 ~41 ~-2 minecraft:air
place template minecraft:eldravar/fornalha/15 ~35 ~-54 ~-33
execute if block ~62 ~24 ~-2 minecraft:red_nether_bricks run scoreboard players add #pedacos_fornalha eld 1
