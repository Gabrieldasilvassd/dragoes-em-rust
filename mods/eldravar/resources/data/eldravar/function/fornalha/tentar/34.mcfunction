scoreboard players set #ok_fornalha eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_fornalha,limit=1] positioned ~67 ~ ~63 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-67 ~ ~-63 run scoreboard players set #ok_fornalha eld 1
execute if score #ok_fornalha eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_fornalha,limit=1] run function eldravar:fornalha/reino/34
execute if score #ok_fornalha eld matches 0 run schedule function eldravar:fornalha/tentar/34 1s
