fill ~67 ~-47 ~-33 ~98 ~-16 ~-2 minecraft:air
fill ~67 ~-15 ~-33 ~98 ~16 ~-2 minecraft:air
fill ~67 ~17 ~-33 ~98 ~48 ~-2 minecraft:air
place template minecraft:eldravar/pvp/16 ~67 ~-47 ~-33
execute if block ~88 ~5 ~-4 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
