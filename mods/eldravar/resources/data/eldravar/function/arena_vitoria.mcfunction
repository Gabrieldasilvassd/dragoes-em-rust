give @a[distance=..26] eldravar:coroa 15
title @a[distance=..40] title {"text":"Vitória!","color":"gold"}
tellraw @a[distance=..40] {"text": "Os campeões da arena receberam 15 coroas.", "color": "gold"}
playsound minecraft:ui.toast.challenge_complete master @a[distance=..40] ~ ~ ~ 2 1
scoreboard players set #descanso eld 6000
function eldravar:arena_fim
