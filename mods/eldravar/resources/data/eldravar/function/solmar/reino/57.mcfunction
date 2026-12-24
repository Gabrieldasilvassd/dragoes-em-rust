fill ~86 ~-12 ~-10 ~117 ~19 ~21 minecraft:air
fill ~86 ~20 ~-10 ~117 ~51 ~21 minecraft:air
fill ~86 ~52 ~-10 ~117 ~83 ~21 minecraft:air
fill ~86 ~-52 ~-10 ~117 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/57 ~86 ~-26 ~-10
execute if block ~117 ~24 ~14 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
