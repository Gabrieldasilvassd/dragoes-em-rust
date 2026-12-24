scoreboard players set #onda eld 2
scoreboard players set #espera eld 40
summon minecraft:husk ~8 ~ ~0 {Tags:["eld_onda"],PersistenceRequired:true,equipment:{head:{id:"minecraft:iron_helmet",count:1}}}
summon minecraft:husk ~-8 ~ ~0 {Tags:["eld_onda"],PersistenceRequired:true,equipment:{head:{id:"minecraft:iron_helmet",count:1}}}
summon minecraft:husk ~0 ~ ~-8 {Tags:["eld_onda"],PersistenceRequired:true,equipment:{head:{id:"minecraft:iron_helmet",count:1}}}
summon minecraft:stray ~6 ~ ~-6 {Tags:["eld_onda"],PersistenceRequired:true,equipment:{head:{id:"minecraft:iron_helmet",count:1},mainhand:{id:"minecraft:bow",count:1}}}
summon minecraft:stray ~-6 ~ ~-6 {Tags:["eld_onda"],PersistenceRequired:true,equipment:{head:{id:"minecraft:iron_helmet",count:1},mainhand:{id:"minecraft:bow",count:1}}}
summon minecraft:stray ~6 ~ ~6 {Tags:["eld_onda"],PersistenceRequired:true,equipment:{head:{id:"minecraft:iron_helmet",count:1},mainhand:{id:"minecraft:bow",count:1}}}
bossbar add eldravar:arena "Arena"
bossbar set eldravar:arena name {"text":"Desafio da Arena: onda 2 de 3","color":"red"}
bossbar set eldravar:arena color red
bossbar set eldravar:arena max 6
bossbar set eldravar:arena value 6
bossbar set eldravar:arena players @a[distance=..40]
title @a[distance=..40] title {"text":"Onda 2","color":"red"}
playsound minecraft:event.raid.horn master @a[distance=..60] ~ ~ ~ 2 1
