fill ~86 ~-12 ~-42 ~117 ~19 ~-11 minecraft:air
fill ~86 ~20 ~-42 ~117 ~51 ~-11 minecraft:air
fill ~86 ~52 ~-42 ~117 ~83 ~-11 minecraft:air
fill ~86 ~-52 ~-42 ~117 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/46 ~86 ~-26 ~-42
execute if block ~117 ~21 ~-25 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
