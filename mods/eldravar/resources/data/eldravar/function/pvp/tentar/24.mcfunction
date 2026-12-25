scoreboard players set #ok_pvp eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_pvp,limit=1] positioned ~-61 ~ ~31 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~61 ~ ~-31 run scoreboard players set #ok_pvp eld 1
execute if score #ok_pvp eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_pvp,limit=1] run function eldravar:pvp/reino/24
execute if score #ok_pvp eld matches 0 run schedule function eldravar:pvp/tentar/24 1s
