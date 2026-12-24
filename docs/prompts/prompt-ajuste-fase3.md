# Atlas Ferramentas — ajuste da Fase 3: instalador menor

Revisei a Fase 2 com os ajustes e a Fase 3. Está tudo certo, exceto o tamanho do instalador. Ele tem **210 MB** porque `webviewInstallMode` está como `offlineInstaller`, o que embute o WebView2 inteiro. O Windows 11 e o Windows 10 atualizado já vêm com o WebView2. A exigência de funcionar sem internet vale para o **app**, não para a instalação do WebView2.

Faça direto, sem plano:

1. Troque `webviewInstallMode` para `{ "type": "embedBootstrapper", "silent": true }`. O instalador deve cair para poucos MB. Se o WebView2 faltar, ele só é baixado nesse caso.
2. Atualize `docs/fase3.md` e `docs/instalar.md`:
   - em computadores muito antigos sem o WebView2, a instalação precisa de internet uma única vez;
   - depois disso, o app funciona offline.
3. Gere o instalador de novo com `npm --prefix app run instalador` e informe o tamanho final e o caminho do `.exe`.
4. **Não execute o instalador.** Eu mesmo vou testar a instalação. Rode `cargo fmt`/`clippy` só se mexer em Rust (não deve ser preciso).
5. Faça commit sem push: "Reduz instalador usando bootstrapper do WebView2".
