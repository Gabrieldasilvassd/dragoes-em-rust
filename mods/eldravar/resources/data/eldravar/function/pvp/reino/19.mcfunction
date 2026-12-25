fill ~-29 ~-47 ~-1 ~2 ~-16 ~30 minecraft:air
fill ~-29 ~-15 ~-1 ~2 ~16 ~30 minecraft:air
fill ~-29 ~17 ~-1 ~2 ~48 ~30 minecraft:air
place template minecraft:eldravar/pvp/19 ~-29 ~-47 ~-1
execute if block ~-26 ~22 ~25 minecraft:cracked_stone_bricks run scoreboard players add #pedacos_pvp eld 1
