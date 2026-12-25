fill ~67 ~-47 ~-65 ~98 ~-16 ~-34 minecraft:air
fill ~67 ~-15 ~-65 ~98 ~16 ~-34 minecraft:air
fill ~67 ~17 ~-65 ~98 ~48 ~-34 minecraft:air
place template minecraft:eldravar/pvp/10 ~67 ~-47 ~-65
execute if block ~80 ~5 ~-43 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
