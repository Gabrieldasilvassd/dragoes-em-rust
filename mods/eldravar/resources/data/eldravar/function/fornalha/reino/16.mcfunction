fill ~67 ~-54 ~-33 ~98 ~-23 ~-2 minecraft:air
fill ~67 ~-22 ~-33 ~98 ~9 ~-2 minecraft:air
fill ~67 ~10 ~-33 ~98 ~41 ~-2 minecraft:air
place template minecraft:eldravar/fornalha/16 ~67 ~-54 ~-33
execute if block ~67 ~17 ~-2 minecraft:red_nether_brick_stairs run scoreboard players add #pedacos_fornalha eld 1
