fill ~-138 ~-12 ~54 ~-107 ~19 ~85 minecraft:air
fill ~-138 ~20 ~54 ~-107 ~51 ~85 minecraft:air
fill ~-138 ~52 ~54 ~-107 ~83 ~85 minecraft:air
fill ~-138 ~-52 ~54 ~-107 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/72 ~-138 ~-26 ~54
execute if block ~-107 ~12 ~54 minecraft:mossy_stone_bricks run scoreboard players add #pedacos_norvendal eld 1
