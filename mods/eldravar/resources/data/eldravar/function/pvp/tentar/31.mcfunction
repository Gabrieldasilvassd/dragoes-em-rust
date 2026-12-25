scoreboard players set #ok_pvp eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_pvp,limit=1] positioned ~-29 ~ ~63 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~29 ~ ~-63 run scoreboard players set #ok_pvp eld 1
execute if score #ok_pvp eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_pvp,limit=1] run function eldravar:pvp/reino/31
execute if score #ok_pvp eld matches 0 run schedule function eldravar:pvp/tentar/31 1s
