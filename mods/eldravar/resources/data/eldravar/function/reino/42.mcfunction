fill ~78 ~-12 ~32 ~109 ~19 ~63 minecraft:air
fill ~78 ~20 ~32 ~109 ~51 ~63 minecraft:air
fill ~78 ~52 ~32 ~109 ~83 ~63 minecraft:air
fill ~78 ~-52 ~32 ~109 ~-27 ~63 minecraft:stone replace minecraft:water
place template minecraft:eldravar/42 ~78 ~-26 ~32
execute if block ~106 ~2 ~63 minecraft:stone_bricks run scoreboard players add #pedacos eld 1
