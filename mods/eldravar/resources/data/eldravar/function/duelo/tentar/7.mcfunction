scoreboard players set #ok_duelo eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_duelo,limit=1] positioned ~36 ~ ~-26 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-36 ~ ~26 run scoreboard players set #ok_duelo eld 1
execute if score #ok_duelo eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_duelo,limit=1] run function eldravar:duelo/reino/7
execute if score #ok_duelo eld matches 0 run schedule function eldravar:duelo/tentar/7 1s
