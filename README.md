<p align="center"><img src="app-icon.png" width="120" alt="Setup Assistant"></p>

# Setup Assistant

Programa de pós-instalação para Windows e Linux. Ele reúne num só lugar o que se costuma fazer depois de formatar um computador.

Meu nome é **Eron**, e este é um trabalho independente e sem fins lucrativos, feito para mim e para amigos próximos.

## O que ele faz

- Instala aplicativos escolhidos num catálogo (winget no Windows, Flatpak no Linux)
- Mostra informações do computador
- Traz uma área de jogos, com dicas para o aparelho detectado
- Ajuda na manutenção e nas atualizações do sistema

Testado no Bazzite. A versão para Windows ainda não foi testada.

## Como baixar

Na aba **Actions**, abra a última execução concluída e baixe o artefato do seu sistema.

## Para desenvolver

Instale o Node 22 e o Rust (no Windows, também as "C++ Build Tools"; no Linux, as bibliotecas do WebKitGTK).

    npm install
    npm run tauri icon app-icon.png
    npm run tauri dev
