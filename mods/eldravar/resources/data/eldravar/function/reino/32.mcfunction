fill ~78 ~-12 ~0 ~109 ~19 ~31 minecraft:air
fill ~78 ~20 ~0 ~109 ~51 ~31 minecraft:air
fill ~78 ~52 ~0 ~109 ~83 ~31 minecraft:air
fill ~78 ~-52 ~0 ~109 ~-27 ~31 minecraft:stone replace minecraft:water
place template minecraft:eldravar/32 ~78 ~-26 ~0
execute if block ~103 ~-9 ~24 minecraft:grass_block run scoreboard players add #pedacos eld 1
