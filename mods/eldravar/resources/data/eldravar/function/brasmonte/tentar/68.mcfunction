scoreboard players set #ok_brasmonte eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_brasmonte,limit=1] positioned ~86 ~ ~22 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-86 ~ ~-22 run scoreboard players set #ok_brasmonte eld 1
execute if score #ok_brasmonte eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_brasmonte,limit=1] run function eldravar:brasmonte/reino/68
execute if score #ok_brasmonte eld matches 0 run schedule function eldravar:brasmonte/tentar/68 1s
