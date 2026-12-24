scoreboard players set #ok_norvendal eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_norvendal,limit=1] positioned ~-74 ~ ~-138 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~74 ~ ~138 run scoreboard players set #ok_norvendal eld 1
execute if score #ok_norvendal eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_norvendal,limit=1] run function eldravar:norvendal/reino/9
execute if score #ok_norvendal eld matches 0 run schedule function eldravar:norvendal/tentar/9 1s
