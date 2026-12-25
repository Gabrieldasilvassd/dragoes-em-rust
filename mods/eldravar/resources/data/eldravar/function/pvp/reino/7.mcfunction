fill ~-29 ~-47 ~-65 ~2 ~-16 ~-34 minecraft:air
fill ~-29 ~-15 ~-65 ~2 ~16 ~-34 minecraft:air
fill ~-29 ~17 ~-65 ~2 ~48 ~-34 minecraft:air
place template minecraft:eldravar/pvp/7 ~-29 ~-47 ~-65
execute if block ~-10 ~7 ~-55 minecraft:mossy_stone_bricks run scoreboard players add #pedacos_pvp eld 1
