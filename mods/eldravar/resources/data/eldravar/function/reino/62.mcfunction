fill ~78 ~-12 ~96 ~109 ~19 ~127 minecraft:air
fill ~78 ~20 ~96 ~109 ~51 ~127 minecraft:air
fill ~78 ~52 ~96 ~109 ~83 ~127 minecraft:air
fill ~78 ~-52 ~96 ~109 ~-27 ~127 minecraft:stone replace minecraft:water
place template minecraft:eldravar/62 ~78 ~-26 ~96
execute if block ~83 ~-9 ~124 minecraft:grass_block run scoreboard players add #pedacos eld 1
