forceload add ~-170 ~-170 ~6 ~22
forceload add ~-170 ~23 ~6 ~214
forceload add ~7 ~-170 ~182 ~22
forceload add ~7 ~23 ~182 ~214
execute unless loaded ~ ~ ~ run say Carregando o terreno. Repita o comando em 20 segundos.
execute if loaded ~ ~ ~ run function eldravar:brasmonte/erguer
