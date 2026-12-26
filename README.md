<p align="center"><img src="docs/banner.jpg" alt="Eldravar, Reinos de Dragões: um dragão azul voa diante de um castelo à noite"></p>

<p align="center">
<img src="https://img.shields.io/badge/servidor-aberto-3fa66b?style=for-the-badge" alt="Servidor aberto">
<img src="https://img.shields.io/badge/Minecraft-Java%2026.3-3a5a98?style=for-the-badge" alt="Minecraft Java 26.3">
<img src="https://img.shields.io/badge/feito%20em-Rust-b7410e?style=for-the-badge" alt="Feito em Rust">
</p>

<p align="center"><a href="https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/latest/download/Instalar-Eldravar.exe"><img src="docs/botao-jogar.png" width="460" alt="Baixar e jogar: instalador para Windows"></a></p>

<p align="center">
<a href="#como-jogar">Como jogar</a> · <a href="#dragões">Dragões</a> · <a href="#o-mundo">O mundo</a> · <a href="#torres-dos-reis">Torres</a> · <a href="#ilhas-do-céu">Ilhas do céu</a> · <a href="#loja-de-efeitos">Loja de efeitos</a> · <a href="#comandos">Comandos</a> · <a href="#o-que-vem-por-aí">O que vem por aí</a>
</p>

Crie um dragão desde o ovo, voe e lute montado nele. Escolha um reino, monte seu clã, compre sua terra ou suma pelo mapa: **o mundo é aberto e ninguém é obrigado a seguir a história.**

## Como jogar

1. **[Baixe o instalador](https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/latest/download/Instalar-Eldravar.exe)** e abra. É preciso ter o Minecraft Java original.
2. Clique em **Jogar**. Ele baixa os mods, prepara tudo e entra direto no servidor.
3. No jogo, use **`/menu`**: quase tudo se abre por ali, em botões.

O launcher se atualiza sozinho e nunca vê a senha da sua conta. O Windows pode avisar que o programa é desconhecido, porque ele não tem assinatura paga.

**O launcher não abre?** Siga o **[guia de instalação manual](docs/instalar-manual.md)**, passo a passo e com imagens.

<details>
<summary><b>O Windows bloqueou o instalador?</b></summary>

Alguns PCs com Windows 11 têm o Controle Inteligente de Aplicativos, que não abre programas sem assinatura digital. Dá para entrar de dois jeitos, sem desligar nenhuma proteção.

**Copiando as pastas:** baixe o **[ZIP sem programa](https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/latest/download/Eldravar-manual.zip)** e siga o **[guia com imagens](docs/instalar-manual.md)**. Usa só o launcher oficial.

**Pelo Modrinth App:**

1. Instale o **[Modrinth App](https://modrinth.com/app)** e entre nele com a sua conta do Minecraft.
2. Baixe o **[pacote de Eldravar](https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/latest/download/Eldravar.mrpack)** e abra o arquivo com o Modrinth App. Não precisa colocar em pasta nenhuma.
3. Clique em **Play**. O servidor Eldravar já está na lista do Multijogador.

Por esses caminhos o pacote não se atualiza sozinho: quando sair versão nova, baixe de novo.

</details>

### Mods e texturas com link oficial

**Quem usa o launcher não precisa disto:** ele já baixa tudo sozinho. Quem copiou as pastas do ZIP pode pegar aqui o que falta. Os autores não deixam a gente distribuir estes arquivos, então cada link vai direto para a página oficial, na versão certa para o servidor.

| Extra | O que faz | Baixar | Pasta |
| --- | --- | --- | --- |
| [Better Combat](https://modrinth.com/mod/better-combat) | Golpes animados | **[Baixar](https://cdn.modrinth.com/data/5sy6g3kz/versions/8Vyq1h9a/bettercombat-fabric-3.2.2%2B26.3.jar)** | `eldravar\mods` |
| [EMF Compat: Better Combat](https://modrinth.com/mod/emf-compat-better-combat) | Vai junto com o Better Combat | **[Baixar](https://cdn.modrinth.com/data/Smytm33T/versions/2tSBug0a/emf_compat_better_combat_fabric_26.3_2.1.2.jar)** | `eldravar\mods` |
| [Not Enough Animations](https://modrinth.com/mod/not-enough-animations) | Mais animações do personagem | **[Baixar](https://cdn.modrinth.com/data/MPCX6s5C/versions/U91Zwupb/notenoughanimations-fabric-1.12.8-mc26.3.jar)** | `eldravar\mods` |
| [Excalibur](https://modrinth.com/resourcepack/excal) | Texturas medievais | **[Baixar](https://cdn.modrinth.com/data/hJAzl1Bs/versions/lk2oxwrP/Excalibur_V26.3_01.zip)** | `eldravar\resourcepacks` |
| [Excalibur + Fresh Animations](https://modrinth.com/resourcepack/excalibur-fresh-animations) | Junta as texturas com as animações dos bichos | **[Baixar](https://cdn.modrinth.com/data/yiTthr0O/versions/WTykisxY/EFA%201.11.2%20Hotfix%201.zip)** | `eldravar\resourcepacks` |
| [FA Player Extension](https://modrinth.com/resourcepack/fa-player-extension) | Rosto e corpo do jogador animados | **[Baixar](https://cdn.modrinth.com/data/TAIMVZCL/versions/Wj7NeGjP/FA%2BPlayer-v1.1.zip)** | `eldravar\resourcepacks` |
| [Complementary Reimagined](https://modrinth.com/shader/complementary-reimagined) | Shader mais bonito, pede placa melhor | **[Baixar](https://cdn.modrinth.com/data/HVnmMxH1/versions/fokAwHpM/ComplementaryReimagined_r5.10.1.zip)** | `eldravar\shaderpacks` |

Coloque cada arquivo na pasta indicada, dentro de `.minecraft`, **sem extrair**. Dá para jogar sem eles. As texturas são ligadas no jogo, em Opções, Pacotes de recursos.

<details>
<summary><b>Ver o launcher</b></summary>

<p align="center"><img src="docs/launcher.png" alt="Launcher de Eldravar: castelo à noite, novidades e o botão Jogar"></p>

Ele também tem uma aba de atualizações, shaders com um clique (o MakeUp UltraFast é o recomendado, por ser leve) e uma aba para arrastar os seus mods, texturas e shaders.

</details>

## Dragões

<p align="center"><img src="docs/poses.png" alt="Trovaal, o dragão de tempestade, parado, voando e deitado"></p>

**Trovaal**, o dragão de tempestade, e mais dragões de **fogo, gelo e raio em 12 cores**. Choque o ovo, alimente, ganhe a confiança, forme casais e forje armas com escamas.

<details>
<summary><b>Como criar um dragão</b></summary>

| Cuidado | Como funciona |
| --- | --- |
| Ovo | Coloque no chão num lugar que combine com a raça e espere chocar |
| Crescer | O filhote vira jovem e depois adulto, e sobe de nível |
| Alimentar | A fome cai com o tempo |
| Carinho | Escovar melhora o humor |
| Casal | Um macho e uma fêmea bem cuidados deixam um ovo |
| Forja | Sangue e escamas viram espadas e armaduras de fogo, gelo ou raio |

</details>

<details>
<summary><b>Como voar e lutar</b></summary>

| Ação | Como fazer |
| --- | --- |
| Domar | Dar 10 bagas brilhantes |
| Montar | Colocar uma sela e clicar com a mão vazia |
| Subir e descer | Espaço e Alt esquerdo |
| Avançar | W, na direção em que você olha |
| Atacar | R, a cada 3 segundos: fogo queima, gelo freia e raio atordoa |
| Deitar ou seguir | Clicar com um graveto |

</details>

<details>
<summary><b>Casa do dragão</b></summary>

<p align="center"><img src="docs/casa-dragao.png" alt="Casa do dragão, por fora e por dentro"></p>

`/casadragao` levanta um estábulo de 11 por 11 no seu terreno por 60 coroas. O **ninho** também pode ser fabricado com feno, couro e fogueira. Perto dele o ovo choca 5 vezes mais rápido, e o dragão se cura mais, sente menos fome e come sozinho a comida que você deixar nos barris. Clique no ninho para ver como todos estão.

</details>

## O mundo

### Pedralva, a capital

<p align="center"><img src="docs/reino.jpg" width="100%" alt="Ilha de Pedralva com castelo na colina, montanha do dragão, vila, plantações e porto"></p>

Castelo, vila, porto, arena, mercado e oito relíquias escondidas numa ilha de 293 × 299 blocos.

<details>
<summary><b>O que fazer em cada lugar</b></summary>

| Lugar | O que dá para fazer |
| --- | --- |
| Praça | Tocar na fonte dos desejos e pegar as missões do dia |
| Banco | Guardar e sacar coroas |
| Mercado | Vender e comprar itens de outros jogadores |
| Casa dos clãs | Criar um clã e cuidar do cofre dele |
| Arena | Apertar o botão e enfrentar três ondas de inimigos |
| Castelo | Abrir e fechar o portão e soltar fogos |
| Montanha | Chamar o Trovaal no altar do ninho |
| Porto, torre do mago e outros cantos | Achar as 8 relíquias escondidas e ganhar 100 coroas |

<p align="center"><img src="docs/detalhes.jpg" alt="Vistas de perto de lugares do reino"></p>

</details>

<details>
<summary><b>Quem mora lá</b></summary>

| Quem | O que faz |
| --- | --- |
| Alden, o Negociante | Compra trigo, minério, madeira e couro |
| Brunna, a Espadeira | Vende as lâminas dos três reinos, arcos e escudos |
| Godric, o Armeiro | Vende armaduras nas cores de cada reino |
| Tomé, o Pescador | Vende varas e compra peixes |
| Mirela, a Taverneira | Vende comida e sidra |
| Rurik, o Caçador | Paga por restos de monstros |
| Ysolde, a Domadora | Vende tudo para domar e montar um dragão |

</details>

<details>
<summary><b>Mapa visto de cima</b></summary>

<p align="center"><img src="docs/mapa.jpg" alt="Mapa do reino visto de cima"></p>

</details>

### Os três reinos

<p align="center"><img src="docs/reinos.jpg" alt="Norvendal, o reino azul; Solmar, o dourado; Brasmonte, o vermelho"></p>

Cada um tem cidade murada, castelo com trono, 40 casas, 4 parques e 68 moradores. Você jura lealdade a um só, para sempre, e pessoas do mesmo reino não se ferem.

## Torres dos Reis

<p align="center"><img src="docs/torres.jpg" width="100%" alt="As quatro torres: Sol Caído, Vulkar, Hrimgar e Morwen"></p>

Dez torres estão soltas pelo mundo. Cada uma tem **20 andares**, com inimigos, armadilhas, selos, baús, salas secretas e um chefe por andar. No topo, um rei espera.

<p align="center"><img src="docs/chefes.jpg" width="100%" alt="Os quatro reis: Hrimgar, o Monólito do Sol Caído, Vulkar e Morwen"></p>

Venceu o andar? Três cartas viram na tela e você escolhe uma melhoria para o próximo. Se cair, pode sacrificar um ovo ou um dragão para renascer no andar que quiser, ou recomeçar do primeiro.

<p align="center"><img src="docs/cartas.gif" alt="Cartas de poder em pixel art virando na tela"></p>

<details>
<summary><b>Mapa do mundo, com os reinos e as torres</b></summary>

<p align="center"><img src="docs/mapa-mundo.png" width="640" alt="Mapa do mundo com os reinos e as torres marcados"></p>

Todo jogador ganha esse mapa ao chegar. Perdeu? Use `/mapa`.

</details>

## Ilhas do céu

<p align="center"><img src="docs/lobby.jpg" width="100%" alt="Ilha do lobby, com a fonte do dragão no centro, a roleta, os portais e a vila"></p>

O **lobby** não tem luta nem fome: tem três minigames, uma roleta com as chances à mostra e portais para as outras seis ilhas.

<p align="center"><img src="docs/ilhas.jpg" alt="As seis ilhas: Bosque, Cripta, Fornalha, Masmorra, Arena de duelos e Campo de Batalha"></p>

Cace nas ilhas, junte material e suba **20 níveis de evolução**. A masmorra abre no nível 15.

> A roleta só usa coroas ganhas no jogo. Nada aqui é vendido por dinheiro de verdade.

## Loja de efeitos

<p align="center"><img src="docs/efeitos.gif" width="100%" alt="Asas e efeitos especiais em movimento: raios, círculo mágico, molécula, galáxia, dragão serpente e outros"></p>

Use `/efeitos` para abrir a loja: **71 efeitos** entre rastros, auras, asas, especiais e efeitos de ação, que aparecem quando você acerta um golpe, quebra um bloco ou derrota alguém. Dá para **experimentar de graça por 15 segundos** antes de comprar.

<p align="center"><img src="docs/loja.png" alt="Tela da loja: abas de efeitos, itens comprados com sinal verde, itens trancados com cadeado e os botões Experimentar e Comprar"></p>

<details>
<summary><b>Ver os rastros</b></summary>

<p align="center"><img src="docs/rastros.gif" alt="Rastros em movimento atrás do personagem"></p>

</details>

## Comandos

| Para | Use |
| --- | --- |
| Abrir tudo em botões | `/menu` |
| Viajar | `/spawn` `/warp` `/casa` `/lobby` |
| Voltar do lobby ao mundo aberto | `/mundo` |
| Caçar e evoluir | `/pve` `/dungeon` `/evoluir` |
| Lutar com outros jogadores | `/duelo` `/pvp` |
| Escolher onde ficar forte: cura, magia, espada, escudo, arco ou força | `/habilidades` |
| Rolar para escapar de um golpe | Tecla **V** |
| Receber o mapa do mundo | `/mapa` |
| Cuidar do dinheiro | `/saldo` `/pagar` `/mercado` |
| Ter terra e casa | `/terreno` `/casadragao` |
| Jogar em grupo | `/cla` `/evento` `/disputa` |
| Seguir a história, se quiser | `/historia` `/missao` |
| Se divertir e se enfeitar | `/jogo` `/roleta` `/efeitos` |

## O que vem por aí

- [x] Disputa entre os reinos
- [x] Torres de 20 andares, cartas de poder e esquiva rolando
- [x] Mapa do mundo e kit de chegada
- [ ] Chefes pelo mundo
- [ ] Trovaal aparecendo sozinho na natureza

O que já ficou pronto aparece na aba Atualizações do launcher.

## Para quem programa

<details>
<summary><b>Compilar e erguer o mundo</b></summary>

Copie as pastas de `mods` para a pasta `mods` do código do moddedMC e rode `scripts\pack-mod.ps1 -Crate eldravar` e `-Crate trovaal`. A taverna usa itens do mod `farmersdelight`, que já vem no moddedMC. Para erguer o reino, use `/function eldravar:fundar` no centro, de preferência sobre o mar. **O comando substitui uma área de 293 × 299 blocos.**

O reino foi desenhado em `mods/eldravar/arte/reino.py` com o [minecraft-schematic-lab](https://github.com/SimoneRecchia/minecraft-schematic-lab). O `gerar.py` corta o desenho em pedaços que o servidor consegue colocar. Os outros três saem de `reinos.py` e `ilhas.py`, e são erguidos com `/function eldravar:fundar_norvendal`, `fundar_solmar` e `fundar_brasmonte`, a mais de 600 blocos um do outro. O lobby e as ilhas do céu saem de `zonas.py` e `zonas_dados.py`, e sobem todos com `/function eldravar:erguer_zonas`. As torres saem de `torres.py` e `torres_dados.py`.

Para montar o seu launcher, coloque `ip:porta` em `launcher/endereco.txt` e rode `launcher/monta.py`.

</details>

## Licença e créditos

[LGPL-3.0](LICENSE), menos o arquivo dos movimentos, explicado abaixo. As construções, o código de Eldravar e o Trovaal são originais. O servidor roda sobre o [moddedMC](https://github.com/devmogged/moddedMC-rust).

- Os modelos, texturas e animações dos dragões de fogo, gelo e raio, assim como a arte das espadas, armaduras e materiais deles (incluindo o ícone dos ovos), vêm do [Ice and Fire](https://github.com/AlexModGuy/Ice_and_Fire), de **Alexthe666** e **Raptorfarian**, sob a LGPL-3.0. Foram convertidos para funcionar no moddedMC.
- Os quatro reis das torres (modelos, animações, sons e o ritmo dos golpes) foram adaptados de [Bosses of Mass Destruction](https://github.com/miyo6032/bosses-of-mass-destruction), LGPL-3.0, na versão mantida por [CERBON](https://github.com/CERBON-MODS/Bosses-of-Mass-Destruction-FORGE).
- A esquiva é código nosso, inspirada no [Combat Roll](https://github.com/ZsoltMolnarrr/CombatRoll).
- As animações dos golpes vêm do mod [Better Combat](https://modrinth.com/mod/bettercombat), de **ZsoltMolnarrr** e **Daedelus**. O launcher baixa os arquivos originais direto do Modrinth, sem mudar nada, junto com [Player Animation Library](https://modrinth.com/project/ha1mEyJS), [Cloth Config](https://modrinth.com/project/9s6osm5g), [EMF Compat Core](https://modrinth.com/project/hbGct5uU) e [EMF Compat: Better Combat](https://modrinth.com/project/Smytm33T). Nenhum arquivo deles está neste repositório.
- Os movimentos dos rastros e das auras (`mods/eldravar/src/movimentos.rs`) foram adaptados do plugin [PlayerParticles](https://github.com/Rosewood-Development/PlayerParticles), de **Esophose** (Rosewood Development). Foram reescritos de Java para Rust, com medidas próprias e menos partículas. **Esse arquivo segue a licença do original, [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/):** dê o crédito, não use para ganhar dinheiro e compartilhe do mesmo jeito.
- O código também conhece seis dragões do mod **Isle of Berk**, usados com permissão dos autores e sem fins comerciais. A arte deles não está neste repositório, então quem compilar daqui verá essas raças sem visual.

O projeto não tem ligação com a Mojang nem com a Microsoft.

*As imagens das torres, dos reis, das cartas, das ilhas, de Pedralva, de Brasmonte, da casa, do Trovaal, dos efeitos e da loja foram desenhadas fora do jogo, com os modelos e as construções reais.*
