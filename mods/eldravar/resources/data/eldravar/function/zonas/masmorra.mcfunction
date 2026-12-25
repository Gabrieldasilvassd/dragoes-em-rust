execute positioned 20000 215 19400 run function eldravar:segurar_masmorra
execute positioned 20000 215 19400 if loaded ~ ~ ~ run function eldravar:masmorra/erguer
execute positioned 20000 215 19400 unless loaded ~ ~ ~ run schedule function eldravar:zonas/masmorra 2s
