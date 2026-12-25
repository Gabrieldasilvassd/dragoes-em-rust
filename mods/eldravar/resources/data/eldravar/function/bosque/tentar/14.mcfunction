scoreboard players set #ok_bosque eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_bosque,limit=1] positioned ~-32 ~ ~-33 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~32 ~ ~33 run scoreboard players set #ok_bosque eld 1
execute if score #ok_bosque eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_bosque,limit=1] run function eldravar:bosque/reino/14
execute if score #ok_bosque eld matches 0 run schedule function eldravar:bosque/tentar/14 1s
