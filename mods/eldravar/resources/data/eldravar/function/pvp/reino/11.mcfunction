fill ~-93 ~-47 ~-33 ~-62 ~-16 ~-2 minecraft:air
fill ~-93 ~-15 ~-33 ~-62 ~16 ~-2 minecraft:air
fill ~-93 ~17 ~-33 ~-62 ~48 ~-2 minecraft:air
place template minecraft:eldravar/pvp/11 ~-93 ~-47 ~-33
execute if block ~-62 ~18 ~-33 minecraft:stone_bricks run scoreboard players add #pedacos_pvp eld 1
