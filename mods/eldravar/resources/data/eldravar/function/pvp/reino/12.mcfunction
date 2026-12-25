fill ~-61 ~-47 ~-33 ~-30 ~-16 ~-2 minecraft:air
fill ~-61 ~-15 ~-33 ~-30 ~16 ~-2 minecraft:air
fill ~-61 ~17 ~-33 ~-30 ~48 ~-2 minecraft:air
place template minecraft:eldravar/pvp/12 ~-61 ~-47 ~-33
execute if block ~-60 ~18 ~-32 minecraft:cracked_stone_bricks run scoreboard players add #pedacos_pvp eld 1
