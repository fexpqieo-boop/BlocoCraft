# BlocoCraft (protótipo em Rust)

Jogo de blocos estilo sandbox, feito em **Rust** com a biblioteca **macroquad**, para Android.
É um projeto original: não usa nenhum asset, nome ou código do Minecraft.

## O que já tem
- Mundo 32x32x24 gerado por terreno ondulado (grama, terra, pedra)
- Física: gravidade, pulo e colisão
- Quebrar e colocar blocos (4 tipos)
- Controles de toque: joystick, arrastar para olhar, toque rápido para agir

## O que NÃO tem (ainda)
Multiplayer, cavernas, água, mobs, inventário, salvar mundo, texturas e iluminação.

## Controles (celular)
- Joystick esquerdo: andar
- Arrastar no lado direito: olhar
- Toque rápido no lado direito: quebrar ou colocar
- Botões: PULAR, QUEBRAR/COLOCAR (muda o modo), BLOCO (troca o tipo)

## Como gerar o APK só com o celular
1. Crie uma conta no GitHub e um repositório novo.
2. Envie todos estes arquivos (mantendo as pastas `src` e `.github/workflows`).
3. Abra a aba **Actions**, escolha **Build APK** e toque em **Run workflow**.
4. Quando terminar, baixe o artefato `blococraft-apk`, descompacte e instale o `.apk`
   (o Android pede para permitir instalação de fontes desconhecidas).

## Como gerar no computador
```
cargo install cargo-quad-apk
cargo quad-apk build --release
```
Precisa de Android SDK e NDK configurados. Para testar no PC, use apenas `cargo run`
(controles: WASD, espaço, setas, Q, E e Enter).

## Aviso
Este código foi escrito sem poder compilar no ambiente em que foi criado, então
pode ter pequenos erros de compilação. Se o build falhar, envie a mensagem de erro
que eu corrijo.
