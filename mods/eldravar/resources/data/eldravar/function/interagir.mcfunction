execute unless score #t_arena eld matches 1.. as @e[type=minecraft:marker,tag=eld_b_arena] at @s if block ~ ~ ~ minecraft:stone_button[powered=true] run function eldravar:arena_chamar
execute if score #t_arena eld matches 1.. run scoreboard players remove #t_arena eld 1
execute unless score #t_altar eld matches 1.. as @e[type=minecraft:marker,tag=eld_b_altar] at @s if block ~ ~ ~ minecraft:polished_blackstone_button[powered=true] run function eldravar:altar
execute if score #t_altar eld matches 1.. run scoreboard players remove #t_altar eld 1
execute unless score #t_fogos eld matches 1.. as @e[type=minecraft:marker,tag=eld_b_fogos] at @s if block ~ ~ ~ minecraft:stone_button[powered=true] run function eldravar:fogos
execute if score #t_fogos eld matches 1.. run scoreboard players remove #t_fogos eld 1
execute unless score #t_portao eld matches 1.. as @e[type=minecraft:marker,tag=eld_b_portao] at @s if block ~ ~ ~ minecraft:stone_button[powered=true] run function eldravar:portao_fechar
execute if score #t_portao eld matches 1.. run scoreboard players remove #t_portao eld 1
execute unless score #t_alvo eld matches 1.. as @e[type=minecraft:marker,tag=eld_b_alvo] at @s if block ~ ~ ~ minecraft:target[power=15] run function eldravar:alvo_mosca
execute if score #t_alvo eld matches 1.. run scoreboard players remove #t_alvo eld 1
execute if score #descanso eld matches 1.. run scoreboard players remove #descanso eld 1
execute if score #onda eld matches 1.. at @e[type=minecraft:marker,tag=eld_arena,limit=1] run function eldravar:arena_tique
