# Fase 3 — instalador para Windows

O pacote NSIS instala o Atlas Ferramentas 0.1.0 para o usuário atual, em português, com atalho no Menu Iniciar e desinstalador. O aplicativo mantém a CSP existente e inclui sua interface, fontes, motor WASM e indicadores. O instalador embute o instalador offline do WebView2 para não depender de rede na instalação. O pacote não tem assinatura digital.

Na abertura, a janela é centralizada em 1280 × 800; quando a tela disponível é menor, abre maximizada. O tamanho mínimo continua 480 × 560. A versão e a data de consulta dos indicadores aparecem no rodapé.

O comando de geração e seus pré-requisitos estão no README; as instruções para destinatários ficam em [instalar.md](instalar.md). O fluxo do GitHub Actions é manual e salva o instalador como artefato.

## Verificação

O instalador x64 foi gerado com o comando documentado e tem 209,98 MiB. A assinatura foi conferida como ausente. Os testes Rust, Clippy, formatação, testes WASM e checagem TypeScript passaram. A interface carregada localmente recalculou uma simulação com a rede do navegador de teste desligada, sem recursos externos.

A instalação, abertura pelo Menu Iniciar, teste offline do aplicativo instalado e desinstalação **ainda precisam ser conferidos**: a revisão automática bloqueou inicialmente a execução do instalador sem assinatura e a tentativa seguinte aguardou aprovação até expirar. O fluxo manual do GitHub Actions também ainda não foi executado.
