tag @s add eld_visto
give @s eldravar:coroa 20
title @s subtitle {"text":"Reinos de Dragões","color":"aqua"}
title @s title {"text":"Eldravar","color":"gold"}
tellraw @s {"text":"Você chegou a Eldravar com 20 coroas. Escolha seu reino, é para sempre:","color":"yellow"}
tellraw @s ["", {"text": "[Norvendal]", "color": "blue", "bold": true, "click_event": {"action": "run_command", "command": "/trigger reino set 1"}}, "  ", {"text": "[Solmar]", "color": "gold", "bold": true, "click_event": {"action": "run_command", "command": "/trigger reino set 2"}}, "  ", {"text": "[Brasmonte]", "color": "red", "bold": true, "click_event": {"action": "run_command", "command": "/trigger reino set 3"}}, "  "]
