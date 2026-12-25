fill ~3 ~-47 ~-33 ~34 ~-16 ~-2 minecraft:air
fill ~3 ~-15 ~-33 ~34 ~16 ~-2 minecraft:air
fill ~3 ~17 ~-33 ~34 ~48 ~-2 minecraft:air
place template minecraft:eldravar/pvp/14 ~3 ~-47 ~-33
execute if block ~24 ~21 ~-27 minecraft:cracked_stone_bricks run scoreboard players add #pedacos_pvp eld 1
