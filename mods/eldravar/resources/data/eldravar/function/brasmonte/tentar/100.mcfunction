scoreboard players set #ok_brasmonte eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_brasmonte,limit=1] positioned ~118 ~ ~118 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-118 ~ ~-118 run scoreboard players set #ok_brasmonte eld 1
execute if score #ok_brasmonte eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_brasmonte,limit=1] run function eldravar:brasmonte/reino/100
execute if score #ok_brasmonte eld matches 0 run schedule function eldravar:brasmonte/tentar/100 1s
