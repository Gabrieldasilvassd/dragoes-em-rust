fill ~3 ~-47 ~-65 ~34 ~-16 ~-34 minecraft:air
fill ~3 ~-15 ~-65 ~34 ~16 ~-34 minecraft:air
fill ~3 ~17 ~-65 ~34 ~48 ~-34 minecraft:air
place template minecraft:eldravar/pvp/8 ~3 ~-47 ~-65
execute if block ~34 ~5 ~-37 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
