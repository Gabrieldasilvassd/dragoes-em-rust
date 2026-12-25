scoreboard players set #ok_gelo eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_gelo,limit=1] positioned ~-110 ~ ~-46 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~110 ~ ~46 run scoreboard players set #ok_gelo eld 1
execute if score #ok_gelo eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_gelo,limit=1] run function eldravar:gelo/reino/12
execute if score #ok_gelo eld matches 0 run schedule function eldravar:gelo/tentar/12 1s
