fill ~-114 ~-12 ~32 ~-83 ~19 ~63 minecraft:air
fill ~-114 ~20 ~32 ~-83 ~51 ~63 minecraft:air
fill ~-114 ~52 ~32 ~-83 ~83 ~63 minecraft:air
fill ~-114 ~-52 ~32 ~-83 ~-27 ~63 minecraft:stone replace minecraft:water
place template minecraft:eldravar/36 ~-114 ~-26 ~32
execute if block ~-88 ~36 ~33 minecraft:lodestone run scoreboard players add #pedacos eld 1
