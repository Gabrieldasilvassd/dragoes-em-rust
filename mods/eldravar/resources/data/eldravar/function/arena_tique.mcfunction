execute if score #espera eld matches 1.. run scoreboard players remove #espera eld 1
scoreboard players set #vivos eld 0
execute as @e[tag=eld_onda,distance=..60] run scoreboard players add #vivos eld 1
execute if score #espera eld matches ..0 if score #vivos eld matches 0 run bossbar set eldravar:arena value 0
execute if score #espera eld matches ..0 if score #vivos eld matches 1 run bossbar set eldravar:arena value 1
execute if score #espera eld matches ..0 if score #vivos eld matches 2 run bossbar set eldravar:arena value 2
execute if score #espera eld matches ..0 if score #vivos eld matches 3 run bossbar set eldravar:arena value 3
execute if score #espera eld matches ..0 if score #vivos eld matches 4 run bossbar set eldravar:arena value 4
execute if score #espera eld matches ..0 if score #vivos eld matches 5 run bossbar set eldravar:arena value 5
execute if score #espera eld matches ..0 if score #vivos eld matches 6 run bossbar set eldravar:arena value 6
execute if score #espera eld matches ..0 if score #vivos eld matches 7 run bossbar set eldravar:arena value 7
execute if score #espera eld matches ..0 if score #vivos eld matches 8 run bossbar set eldravar:arena value 8
execute unless entity @a[distance=..26] run function eldravar:arena_derrota
execute if score #onda eld matches 1.. if score #espera eld matches ..0 if score #vivos eld matches 0 run function eldravar:arena_proxima
