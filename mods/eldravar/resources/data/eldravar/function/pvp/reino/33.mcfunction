fill ~35 ~-47 ~63 ~66 ~-16 ~94 minecraft:air
fill ~35 ~-15 ~63 ~66 ~16 ~94 minecraft:air
fill ~35 ~17 ~63 ~66 ~48 ~94 minecraft:air
place template minecraft:eldravar/pvp/33 ~35 ~-47 ~63
execute if block ~35 ~5 ~83 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
