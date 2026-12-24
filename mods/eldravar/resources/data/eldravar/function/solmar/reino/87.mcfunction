fill ~-10 ~-12 ~86 ~21 ~19 ~117 minecraft:air
fill ~-10 ~20 ~86 ~21 ~51 ~117 minecraft:air
fill ~-10 ~52 ~86 ~21 ~83 ~117 minecraft:air
fill ~-10 ~-52 ~86 ~21 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/87 ~-10 ~-26 ~86
execute if block ~16 ~24 ~117 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
