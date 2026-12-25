fill ~3 ~-47 ~63 ~34 ~-16 ~94 minecraft:air
fill ~3 ~-15 ~63 ~34 ~16 ~94 minecraft:air
fill ~3 ~17 ~63 ~34 ~48 ~94 minecraft:air
place template minecraft:eldravar/pvp/32 ~3 ~-47 ~63
execute if block ~6 ~7 ~88 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
