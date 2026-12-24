kill @e[tag=eld_onda]
tellraw @a {"text":"A arena venceu desta vez.","color":"gray"}
scoreboard players set #descanso eld 400
function eldravar:arena_fim
