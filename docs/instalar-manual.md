# Instalar Eldravar na mão

Para quem não consegue abrir o launcher. Aqui não tem programa nenhum: você só copia duas pastas e cria uma instalação no launcher oficial do Minecraft.

**Você precisa de:** Windows e o Minecraft Java original.

## 1. Baixe o ZIP

**[Baixar Eldravar-manual.zip](https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/latest/download/Eldravar-manual.zip)** (15 MB)

Clique com o botão direito no arquivo, escolha **Extrair tudo** e depois **Extrair**.

## 2. Abra a pasta do Minecraft

1. Feche o jogo e o launcher do Minecraft.
2. Aperte as teclas **Windows + R** juntas.
3. Escreva `%appdata%\.minecraft` e aperte **Enter**.

Se der erro dizendo que a pasta não existe, abra o Minecraft normal uma vez, feche e tente de novo.

## 3. Copie as duas pastas

Copie **`eldravar`** e **`versions`** para dentro da pasta que abriu.

<p align="center"><img src="manual-pastas.png" width="760" alt="As pastas eldravar e versions saem do ZIP e vão para dentro da pasta .minecraft"></p>

A pasta `versions` provavelmente já existe. Está certo: o Windows só junta as duas, e nada seu é apagado.

## 4. Crie a instalação

Abra o launcher oficial do Minecraft, vá em **Instalações** e clique em **Nova instalação**. Preencha assim:

<p align="center"><img src="manual-instalacao.png" width="760" alt="Nome Eldravar, versão Eldravar-26.3, diretório do jogo na pasta eldravar dentro da .minecraft, e o botão Instalar"></p>

1. **Nome:** Eldravar
2. **Versão:** escolha **Eldravar-26.3**. Ela costuma ficar perto do fim da lista.
3. **Diretório do jogo:** clique em **Procurar** e escolha a pasta **`eldravar`** que você copiou para dentro da `.minecraft`.
4. Clique em **Instalar**.

As imagens são desenhos: no seu launcher os botões podem ter outra cor ou um nome parecido.

## 5. Jogue

Escolha **Eldravar** ao lado do botão verde e clique em **Jogar**. O launcher avisa que a versão é modificada, por causa dos mods.

O jogo entra direto no servidor. Na primeira vez ele pergunta se pode baixar o pacote de recursos: **aceite**, porque é ali que vêm os dragões, os itens e as telas.

## Deu errado?

| O que aparece | O que fazer |
| --- | --- |
| A versão Eldravar-26.3 não está na lista | Feche o launcher por completo e abra de novo. Confira se existe `.minecraft\versions\Eldravar-26.3`. Em Instalações, deixe marcada a opção de versões com mods |
| O servidor diz que falta o mod | O diretório do jogo está errado. Edite a instalação e escolha `.minecraft\eldravar` |
| Ficou `eldravar` dentro de `eldravar` | Você copiou uma pasta a mais. A pasta `mods` tem que ficar em `.minecraft\eldravar\mods` |
| Quero ligar o shader | No jogo: Opções, Vídeo, Pacotes de shaders, MakeUp |

Ainda não foi? [Conte aqui o que apareceu](https://github.com/Gabrieldasilvassd/dragoes-em-rust/issues).

## Extras para ficar igual ao launcher

Dá para jogar sem eles. Os autores não deixam colocar estes no nosso ZIP, então baixe na página oficial e ponha o arquivo na pasta indicada, sem extrair.

| Extra | O que faz | Pasta |
| --- | --- | --- |
| [Better Combat](https://modrinth.com/mod/better-combat/version/8Vyq1h9a) e [EMF Compat: Better Combat](https://modrinth.com/mod/emf-compat-better-combat/version/2tSBug0a) | Golpes animados. Baixe os dois | `eldravar\mods` |
| [Not Enough Animations](https://modrinth.com/mod/not-enough-animations/version/U91Zwupb) | Mais animações do personagem | `eldravar\mods` |
| [Excalibur](https://modrinth.com/resourcepack/excal/version/lk2oxwrP) | Texturas medievais | `eldravar\resourcepacks` |
| [Excalibur + Fresh Animations](https://modrinth.com/resourcepack/excalibur-fresh-animations/version/WTykisxY) | Junta as texturas com as animações dos bichos | `eldravar\resourcepacks` |
| [FA Player Extension](https://modrinth.com/resourcepack/fa-player-extension/version/Wj7NeGjP) | Animação do rosto e do corpo do jogador | `eldravar\resourcepacks` |
| [Complementary Reimagined](https://modrinth.com/shader/complementary-reimagined/version/fokAwHpM) | Shader mais bonito, pede placa melhor | `eldravar\shaderpacks` |

As texturas precisam ser ligadas no jogo: Opções, Pacotes de recursos.

## Quando sair versão nova

Por este caminho nada se atualiza sozinho. Baixe o ZIP de novo, apague a pasta `eldravar\mods` e copie as pastas outra vez. Se você usa os extras, coloque-os de volta.

---

Não é um produto oficial do Minecraft. Não foi aprovado pela Mojang ou pela Microsoft, nem tem vínculo com elas.
