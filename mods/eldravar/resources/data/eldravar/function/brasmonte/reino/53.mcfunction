fill ~-42 ~-12 ~-10 ~-11 ~19 ~21 minecraft:air
fill ~-42 ~20 ~-10 ~-11 ~51 ~21 minecraft:air
fill ~-42 ~52 ~-10 ~-11 ~83 ~21 minecraft:air
fill ~-42 ~-52 ~-10 ~-11 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/53 ~-42 ~-26 ~-10
execute if block ~-12 ~18 ~20 minecraft:blackstone run scoreboard players add #pedacos_brasmonte eld 1
