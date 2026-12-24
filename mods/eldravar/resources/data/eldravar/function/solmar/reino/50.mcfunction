fill ~-138 ~-12 ~-10 ~-107 ~19 ~21 minecraft:air
fill ~-138 ~20 ~-10 ~-107 ~51 ~21 minecraft:air
fill ~-138 ~52 ~-10 ~-107 ~83 ~21 minecraft:air
fill ~-138 ~-52 ~-10 ~-107 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/50 ~-138 ~-26 ~-10
execute if block ~-117 ~24 ~14 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
