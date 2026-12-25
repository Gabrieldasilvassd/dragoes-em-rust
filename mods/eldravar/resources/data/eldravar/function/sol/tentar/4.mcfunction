scoreboard players set #ok_sol eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_sol,limit=1] positioned ~50 ~ ~-110 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-50 ~ ~110 run scoreboard players set #ok_sol eld 1
execute if score #ok_sol eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_sol,limit=1] run function eldravar:sol/reino/4
execute if score #ok_sol eld matches 0 run schedule function eldravar:sol/tentar/4 1s
