fill ~46 ~-12 ~32 ~77 ~19 ~63 minecraft:air
fill ~46 ~20 ~32 ~77 ~51 ~63 minecraft:air
fill ~46 ~52 ~32 ~77 ~83 ~63 minecraft:air
fill ~46 ~-52 ~32 ~77 ~-27 ~63 minecraft:stone replace minecraft:water
place template minecraft:eldravar/41 ~46 ~-26 ~32
execute if block ~59 ~2 ~61 minecraft:mossy_stone_bricks run scoreboard players add #pedacos eld 1
