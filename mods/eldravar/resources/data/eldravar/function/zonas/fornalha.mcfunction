execute positioned 19400 215 20600 run function eldravar:segurar_fornalha
execute positioned 19400 215 20600 if loaded ~ ~ ~ run function eldravar:fornalha/erguer
execute positioned 19400 215 20600 unless loaded ~ ~ ~ run schedule function eldravar:zonas/fornalha 2s
