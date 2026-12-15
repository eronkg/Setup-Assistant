<p align="center"><img src="app-icon.png" width="120" alt="Setup Assistant"></p>

# Setup Assistant

## Pelo GitHub (sem instalar nada)
Envie o conteúdo desta pasta (incluindo `.github`) para um repositório. Na aba Actions, aguarde "Instalador Windows" e baixe o artefato.

## No seu PC
Instale Node 22, Rust (rustup) e as "C++ Build Tools" do Visual Studio. Depois:

    npm install
    npm run tauri icon app-icon.png
    npm run tauri dev
