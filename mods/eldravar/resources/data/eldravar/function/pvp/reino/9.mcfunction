fill ~35 ~-47 ~-65 ~66 ~-16 ~-34 minecraft:air
fill ~35 ~-15 ~-65 ~66 ~16 ~-34 minecraft:air
fill ~35 ~17 ~-65 ~66 ~48 ~-34 minecraft:air
place template minecraft:eldravar/pvp/9 ~35 ~-47 ~-65
execute if block ~41 ~6 ~-42 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
