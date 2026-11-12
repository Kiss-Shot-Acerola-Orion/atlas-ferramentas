# Atlas — DESIGN.md (v19)

Guia visual do site. Siga estas regras em todas as páginas.
Pedido completo da identidade: `docs/prompts/prompt-identidade-v18.md` (ele **substitui** os prompts de visual v4, v5 e v6). Os ajustes depois do feedback estão em `docs/prompts/prompt-ajustes-v19.md` (identidade definida: marinho e ouro, selo com A).
Referências aprovadas (só referência: não copie os arquivos para o site):
- `referencias/prototipo-v18.html`: a página inicial da v18 (visual e comportamento) e fonte dos valores de cor. Os links do menu rolam a própria página, mas no site real levam às páginas próprias.
- `referencias/logos-v18.html`: as opções de logo (desenhos e estilos dos nomes). Ficaram o **C (selo com A)** e o **F (só o nome)**.
- (Históricas, não valem mais: `prototipo-v16.html`, `prototipo-v10.html`, `paletas-ceu.html`, `logos-atlas.html`.)

Os textos (placeholders), as rotas e o funcionamento não mudam.

**Estado da implementação:** v18 completa e v19 completa (Fase 1: identidade fechada e superfície azul; Fase 2: página inicial reorganizada; Fase 3: fotos de placeholder no lugar dos espaços listrados). Ainda virão ajustes do feedback.

## Personalidade
**Sóbria e confiável**, como uma escola de negócios ou uma gestora (referências: Link School of Business, Insper, Citadel e Golden Investimentos). Tudo chapado, direto e com bastante espaço.
- Fundo **plano**: sem textura, grão, grade, estrelas nem degradê decorativo.
- Cantos de **2px**. Sem "pílulas".
- Sombra só nos cartões, bem leve, e **só no tema claro** (`--card-shadow`; no escuro, nenhuma).
- **Uma cor de destaque** (ouro).
- Seções com o rótulo ("01" + nome em caixa alta) em cima do título e uma linha fina no topo.
- **Nada some no branco**: bordas, linhas e campos usam `--line-2`; espaços de imagem usam `--bg-2` com listras.

## O que NÃO usar
- Vidro fosco, brilho (glow), neon, degradês decorativos, paralaxe, título "digitando" e cursor que segue o mouse.
- Textura, grão, grade, estrelas ou céu no fundo.
- Letra à mão (Kalam), Young Serif e Lexend (saíram na v18).
- Objetos de papel (fita adesiva, polaroide, bilhete de borda irregular, carimbo girado, marca-texto, fios e alfinetes).
- Cantos arredondados, "pílulas", sombras fortes.
- Mais de uma cor de destaque; cor fixa dentro de componentes (use os tokens).

## Paleta e temas
**Marinho e ouro** (referências: Link e Citadel): fundo **off-white** `#f8f6f1` (seções alternadas `#ece9e2`), marinho `#14294a`, destaque ouro `#e0a93b`. No `<html>`: `data-theme="light|dark"`. Um script no `<head>` (`layouts/Base.astro`) aplica o tema **antes** de a página aparecer (sem "piscar").
- **Tema padrão: claro, sempre**, mesmo que o sistema da pessoa esteja no escuro. Só fica escuro se a pessoa clicar no botão sol/lua do menu; a escolha fica no `localStorage` (com try/catch). Nomes antigos ("noite", "onix") viram escuro.
- Botão sol/lua no menu: quadrado de 38px, borda `--line`, cantos de 2px; sol no claro, lua no escuro. Cor da barra do navegador no celular: a do menu.

### Tokens
Valores exatos em `src/styles/global.css`. Em cada tema (claro e escuro):

| Token | Uso |
|---|---|
| `--bg` | fundo da página |
| `--bg-2` | fundo de seções alternadas, campos e espaços de imagem |
| `--ink` | texto principal |
| `--muted` | texto de apoio |
| `--line` | linhas decorativas finas |
| `--line-2` | bordas, linhas de seção e campos (mais escuro, nunca some no branco) |
| `--brand` | faixas "de marca" (topo da página inicial, rodapé, capa da apostila) |
| `--on-brand`, `--on-brand-2` | texto e texto de apoio sobre `--brand` |
| `--brand-line` | linhas sobre `--brand` |
| `--accent` | a cor de destaque (sublinhados, barras, detalhes) |
| `--accent-text` | destaque para **texto pequeno** (com contraste de 4,5:1 ou mais) |
| `--btn-bg`, `--btn-text` | botão principal |
| `--land`, `--ocean` | mapa do globo |
| `--surface` | **superfície**: o menu e todos os cartões. Claro: `#14294a`; escuro: `#eef2f8` |
| `--on-surface`, `--on-surface-2` | texto e texto secundário sobre a superfície (claro: `#fff` e `rgba(255,255,255,.74)`; escuro: `#0a1428` e `#46536b`) |
| `--surface-line`, `--surface-line-2` | linhas e bordas de campos/botões na superfície (claro: branco a 20% e 42%; escuro: azul escuro a 20% e 42%) |
| `--surface-2` | fundo secundário dentro da superfície (balões, opções da enquete) |
| `--surface-accent` | destaque em texto pequeno sobre a superfície (claro: ouro `#e0a93b`; escuro: `#855a08`) |
| `--surface-erro`, `--surface-ok` | erro e sucesso sobre a superfície |

Fixos: `--wrap` 1240px, `--nav-h` 64px, `--r` 2px, `--ease` `cubic-bezier(.2,.7,.2,1)`, `--card-shadow`, `--erro` e `--ok` (por tema: claro `#9b2c1f`/`#2f6b3a`, escuro `#ff9d90`/`#8fd69c`).

A capa da apostila usa `--cover` (= `--brand`) e `--cover-text` (= `--on-brand`).

**Como usar a superfície:** é só pôr a classe `.surface` no elemento (menu ou cartão). Dentro dele, os tokens comuns (`--bg`, `--ink`, `--muted`, `--line`, `--line-2`, `--accent-text`, `--erro`, `--ok`) passam a valer para a superfície, então botões, links, campos, selos e avisos de dentro se ajustam sozinhos nos dois temas. O foco visível dentro da superfície usa `--surface-accent`.

**Contraste (medido nos dois temas, em todas as páginas):** texto normal acima de 4,5:1 (menor valor medido: ver o histórico da v19); texto de botão 4,6:1 ou mais.

## Tipografia
Hospedadas no próprio site (`public/fonts`, variáveis, `latin` e `latin-ext`, `font-display: swap`):
- **Títulos: Newsreader**, peso 400 (e 500 só no nome do logo). `h1` `clamp(44px, 6.4vw, 82px)`, `h2` `clamp(32px, 4vw, 48px)`, `h3` 24px.
- **Texto e interface: Public Sans**, pesos 400, 500 e 600. Texto 17px/1.6 (16px no celular).
- Rótulos de seção e de painel: Public Sans 600, 12–13px, caixa alta, espaçamento .08em.

## Logo
Duas versões em `components/Logo.astro` (desenhos de `referencias/logos-v18.html`), em SVG inline com `currentColor` e `var(--accent)`; o componente tem `role="img"` e `aria-label="Atlas"`:
- **Selo com A (`selo`, o principal):** quadrado sólido com o A em Newsreader e a esfera dourada no topo, seguido do nome. Menu: 28px, com `--logo-bg` igual à cor do menu (a letra do selo usa `--logo-bg`).
- **Só o nome (`inst`, assinatura):** "ATLAS" em letras espaçadas, um filete e "Educação financeira". Usado no **rodapé** (26px) e na **capa da apostila**; também serve para cabeçalhos de e-mails e documentos futuros.
- **Favicon:** o selo com A, em marinho com o A claro e a esfera dourada (`public/favicon.svg`), mais `public/apple-touch-icon.png` (180×180, sem cantos arredondados) e `public/favicon.ico` (32×32). O A do ícone é desenhado em traço, para não depender de fonte.

## Layout e espaçamento
- Largura máxima 1240px (`--wrap`) com 32px de margem nas laterais (18px no celular); seções com 120px (80px abaixo de 920px) de respiro vertical.
- Seções separadas por uma linha fina em `--line-2` (sem faixas de outra cor, exceto as faixas `--brand`).
- **Menu:** fixo no topo, 64px, na **superfície** (azul escuro no tema claro, azul-gelo no escuro) com linha `--line-2` embaixo (sem desfoque). Logo à esquerda, links (Início, Cursos, Comunidade, Materiais, 15px/500) com sublinhado `--accent` que **cresce** da esquerda para a direita ao passar o mouse e fica na página atual, e à direita o botão de tema, "Entrar" e "Criar conta". No celular, um botão abre um painel com os links em Newsreader 30px.
- **Alinhamento do logo no menu (10/11/2026):** o selo fica no **centro vertical da barra** (32px de uma barra de 64px; o link do logo é `display: flex`) e a **linha de base da palavra "Atlas"** (Newsreader 28px) coincide com a dos links (Public Sans 15px), diferença medida de 0,04px: a palavra sobe 0,055em (1,5px) em relação ao centro do selo (`.topo-logo .w-serif` em `Nav.astro`). Medido em 1920, 1440, 1280, 1024 e 390px, nos dois temas: selo na borda esquerda do conteúdo, 36px entre o logo e o primeiro link, e em 390px o logo, o botão de tema e o do menu têm o mesmo centro. O logo do rodapé não mudou.
- **Eixo único:** menu, topo, seções, cartões, páginas internas e rodapé vivem no mesmo `.container` (largura máxima `--wrap` com 32px de respiro dos lados, 18px até 560px): a borda esquerda do logo, do título do topo, dos títulos das seções e do logo do rodapé é a mesma linha, e a direita também (botões do menu e texto de direitos). **Espaçamento entre letras:** onde o texto com `letter-spacing` está centralizado ou dentro de uma caixa (selos, etiquetas "PDF", códigos, números de aula) leva `text-indent` igual ao espaçamento, para compensar o espaço que fica depois da última letra; textos alinhados à esquerda e sem caixa não levam. **Cartões da mesma fileira** (cursos em `/cursos`, livros) têm a mesma altura, com o link de ação sempre embaixo.
- **Rodapé:** faixa `--brand` (texto `--on-brand-2`), 48px de respiro, em **3 colunas** (`1fr auto 1fr`, centradas na vertical entre si): assinatura "só o nome" à esquerda, links (Cursos, Comunidade, Materiais, Contato) no centro de verdade e "© ano Atlas. " + a frase `TEXTO_RODAPE` de `src/config.ts` (hoje "Educação financeira gratuita.", sem "para jovens" desde 11/11/2026; a linha final é "© 2026 Atlas. Educação financeira gratuita.") à direita. Até 760px empilha e centraliza tudo. Sem meandro. Nas páginas de uma tela só (`.tela-cheia`), fica compacto e sem margem em cima.

## Componentes
- **Botão** (`.botao`): Public Sans 600 15px, cantos de 2px, fundo `--btn-bg`, texto `--btn-text`; ao passar o mouse, sobe 1px e clareia (`brightness(1.06)`). **Secundário:** transparente com borda `--line-2`. **Pequeno:** 11px 16px, 14px.
- **Link** (`.link`): 600, sublinhado `--accent-text` que engrossa ao passar o mouse.
- **Campo** (`.campo`): caixa de 1px em `--line-2`, fundo `--bg`, cantos de 2px, 16px; foco com borda `--accent-text`.
- **Cartão** (curso, prova, post, livro, atalho, canais, enquete, painéis de "Minha conta"): na **superfície** (`.surface`), borda 1px `--line-2`, cantos de 2px, `--card-shadow` (só no claro). Passar o mouse sobe 3px e a borda vira `--ink` (a cor do texto da superfície).
- **Selo** ("Novo"/"Em breve"): caixa de 2px, caixa alta 11–12px; "Novo" em `--btn-bg`, "Em breve" com borda `--line-2`.
- **CapaLivro** (`CapaLivro.astro`): capa de livro desenhada por nós (não imita capas reais). **Com `imagem`:** uma obra livre (domínio público ou CC0, `src/assets/capas/`, recorte 2:3) em tons de cinza, coberta por uma camada chapada `--brand` a 80% (duotom marinho; sempre marinha, para as capas terem unidade); texto `--on-brand` (contraste de 8:1 ou mais mesmo sobre a parte mais clara). **Sem imagem:** fundo chapado `--brand`, `--surface` ou `--accent` (campo `cor`; texto `--on-brand`, `--on-surface` ou `--brand`). Proporção 2:3, selo do Atlas pequeno no topo, título em Newsreader 500, filete fino e autor em Public Sans 600 caixa alta com espaçamento. Tamanhos em `cqw` (escala com a largura do cartão). `aria-hidden`: o título já está em texto ao lado. Aviso em fonte pequena (13px; 12px na home) nas seções de livros: "Capas ilustrativas. Não são as capas oficiais dos livros."
- **Foto** (`Foto.astro`): todas as imagens do site passam por esse componente. Os placeholders ficam em `src/assets/placeholders/` (`placeholder-<lugar>.jpg`, lado maior de 1600px); as capas dos livros **não são fotos** (veja **CapaLivro** abaixo) e o Astro gera vários tamanhos em WebP na hora do build (`imageService: "compile"`), com `width`/`height` (sem pulo de layout) e `loading="lazy"` (menos a do topo, que é `eager` com `fetchpriority="high"`). Com `width` e `height` juntos a foto é recortada na proporção (`fit="cover"`). Nos arquivos de dados o campo de imagem é o nome da foto (sem a extensão) ou um caminho em `public/`; sem foto, aparece o **espaço vazio** (`.vazio`: `--bg-2` com listras diagonais finas). `alt` descritivo (em `src/lib/imagens.ts`) nas fotos de conteúdo e `alt=""` nas decorativas (dentro de links, cartões e miniaturas). Fotos de placeholder nunca vêm de links externos; créditos em `docs/creditos-imagens.md`.
- **Legibilidade sobre foto:** texto por cima de foto sempre tem um véu da cor da marca (`--brand`/`--cover`, 62% a 82%) ou um fundo sólido atrás (selos, legenda do vídeo). Medido na capa da apostila: contraste de 5,7:1 ou mais mesmo sobre o pixel mais claro da foto.
- **Foco visível:** contorno de 2px em `--accent-text` (dentro da superfície, `--surface-accent`).

## Página inicial
Em `pages/index.astro`, com o estilo em `styles/inicio.css`. **Cada seção ocupa a tela** (`min-height: calc(100svh - var(--nav-h))`, conteúdo centralizado na vertical) e **cabe em uma tela** em 1280×720 e 1920×1080 (sem conteúdo cortado nem rolagem interna). Em todas as seções o **rótulo** (número em `--accent-text` + nome em caixa alta) fica **em cima do título**, na mesma coluna, e o **conteúdo ocupa a largura inteira do container** (1176px); a linha fina no topo da seção se desenha. Seções alternam `--bg` e `--bg-2` (as de número 02, 04 e 06 ficam em `--bg-2`). De cima para baixo:
- **Faixa de marca + atalhos (`#topo`, uma tela só):** fundo `--brand`, selo "Economia e finanças para jovens" (texto claro com um traço de destaque), título (Newsreader, `clamp(40px, min(5.4vw, 8.2svh), 76px)`), texto de apoio e a busca "Encontre seu curso" (campo branco, resultados ao vivo, `/` foca, setas navegam, Enter abre, Esc fecha; até 6 resultados. A regra está em `src/lib/busca.ts`: título, descrição e palavras-chave, sem diferença de maiúsculas, acentos e "ç", plural e singular, começo de palavra ou trecho, e 1 letra de erro em palavras com 5+ letras; sem resultado aparece "Nada encontrado. Tente outra palavra." e o link "Ver todos os cursos". A mesma regra vale na busca de `/cursos`); à direita o espaço da imagem principal com a legenda (altura `clamp(220px, 100svh − 400px, 520px)`). Os três atalhos (`.tile`, na superfície) ficam sobrepostos à base da faixa (`margin-top: -90px`).
- **01 Apresentação:** vídeo (`--brand`, botão de play) à esquerda e título e texto à direita.
- **02 Como funciona:** os 3 passos à esquerda (lista, todos com o mesmo destaque) e o globo à direita, que **gira sozinho**, sem depender da rolagem (veja "Globo"). Uma tela como as outras seções (não é mais fixada).
- **03 Em números:** à esquerda título, texto e os 4 números grandes (2×2, contam de 0 ao valor); à direita o gráfico de juros (R$ 1.000 a **15% ao ano**, simples R$ 5.500 e compostos R$ 66.212 em 30 anos (R$ 66.211,77); eixo vertical de R$ 0 a R$ 70 mil com marcas a cada R$ 20 mil; as legendas "Simples" e "Compostos" ficam separadas em 390px e nos dois temas; a taxa é a constante `TAXA` em `index.astro`).
- **04 Cursos:** título e texto à esquerda, "Ver todos os cursos" à direita da mesma linha; 4 cartões **na largura inteira** (`CursoCartaoHome`): cada um é **um único link para `/cursos`** (também "Em breve"), com a **imagem grande 4:5** (leve zoom no hover) e **só o nome do curso** embaixo, em Newsreader, na superfície; selo "Novo"/"Em breve" sobre a imagem; `aria-label` com o nome; foco visível (contorno de 3px em volta). Até 960px: 2 colunas; até 560px: 1 coluna. As informações completas (código, aulas, descrição) ficam em `/cursos` e nas páginas de cada curso.
- **05 Apostila e provas:** capa na cor da marca (com a assinatura "só o nome") e as linhas de arquivo com etiqueta PDF. **Tudo leva a `/materiais`** (a capa, cada linha inteira e "Ver materiais"); nada baixa direto da página inicial. A ação da linha é "Ver" (ou "Em breve"); o download fica em `/materiais`.
- **06 Comunidade (prévia estática):** mensagens de exemplo, enquete em barras (só leitura, mostra o resultado real; votar é em `/comunidade`) e livros sugeridos, **sem digitação animada e sem campos ou botões que funcionem**. O bloco todo é **um único link para `/comunidade`**; ao passar o mouse destaca-se (borda e fundo) e aparece "Entrar na comunidade →" (sempre visível onde não há mouse). O aviso com **Entrar** e **Criar conta** (some para quem está logado) fica **fora do link**, abaixo do bloco.
- **07 Contato (v25; protótipo `referencias/contato-v25.html`):** sem formulário. À esquerda, título "Fale com a gente", texto de apoio e a lista "Sobre o que você pode escrever" (3 linhas com marcador quadrado `--accent` e filete `--line`, `.assuntos`). À direita, o **cartão do e-mail** (`.cartao-email.surface`, cantos de 2px, `--card-shadow`, 36px de respiro): rótulo "E-MAIL" em `--surface-accent`, o endereço em Newsreader `clamp(26px, 3.1vw, 40px)` com o "@" em `--surface-accent`, botão "Copiar endereço" (botão padrão dourado, mensagem de apoio abaixo), filete, o tempo de resposta (placeholder) e o aviso de dados pessoais. Uma coluna abaixo de 960px. O rodapé vem logo depois, sem espaço.
- Saíram a faixa "Você sabia?" e a chamada final, com a coleção `curiosidades`.

### Telas altas: o conteúdo cresce para preencher a tela
Para não sobrar "buraco" em cima e embaixo (em 1920×1080 o conteúdo ocupava só metade da seção), os tamanhos crescem com a altura da tela (`svh`) usando `clamp()`; o **valor mínimo de cada `clamp()` é o tamanho de antes**, então em notebook baixo nada muda. Medido: o conteúdo ocupa 63% a 89% da altura útil (altura da tela menos o menu) em 1920×1080, 1536×900, 1366×768 e 1280×720, sem passar da tela. Variável `--ph` = altura útil.
- **Títulos e textos de apoio** das seções: `h2` até 56px e `.lead` até 24px; o espaço entre rótulo, título e conteúdo cresce (20 a 40px).
- **01 Apresentação:** em telas com 860px de altura ou mais, o título fica em cima (duas colunas: título e texto) e o **vídeo ocupa a largura inteira**.
- **02 Como funciona:** colunas 0.8fr / 1.2fr; passos com título até 34px; o globo cresce até 720px.
- **03 Em números:** colunas 0.9fr / 1.1fr; números até 110px; o gráfico de juros fica mais alto (viewBox 640×460).
- **04 Cursos:** a imagem do cartão cresce até 640px de altura (nunca menor que 4:5) e o nome vai até 34px.
- **05 Apostila:** capa até 540px de largura; linhas de arquivo mais altas.
- **06 Comunidade:** em telas largas (1101px ou mais) as três colunas (canais, enquete e livros) esticam juntas até a altura da tela e a enquete reparte a altura entre as opções.

### Rolagem da página inicial (v27 e v28, 11/11/2026)
A rolagem é **sempre a nativa do navegador** (roda, touchpad, teclado, barra e toque respondem na hora, com a inércia certa; nenhum script segura a roda ou o teclado: `scripts/paginas.ts` foi apagado). Não há ímã de CSS (`scroll-snap` saiu na v28). O "uma tela por vez" vem do desenho das seções e de um alinhamento que só acontece **quando a pessoa para de rolar**:
- **Desenho das seções:** `#topo` e cada `.sec` ocupam a tela útil (`min-height: calc(100svh - var(--nav-h))`), com o rótulo (número + nome) em cima do título. As animações de entrada (`entra`) continuam ao chegar na seção.
- **Alinhar ao parar** (`scripts/secoes.ts`, v28): enquanto a pessoa rola, nada puxa a página (rolagem totalmente solta, sem `preventDefault` em roda, teclado ou toque). Quando **para** (evento `scrollend`; sem ele, um temporizador de `ESPERA_MS = 160` ms que reinicia a cada `scroll`), a página desliza com `scrollTo({ behavior: "smooth" })` nativo até a parada mais próxima (empate: a de baixo; a menos de 3 px, nada). Se a pessoa rolar de novo no meio do deslize, o navegador cancela e o controle volta na hora. **Paradas:** o topo de `#topo` e de cada `main > .sec` (descontando o menu) e o fim da página (rodapé inteiro). **Seção mais alta que a tela útil** (tela menos o menu, comum em telas baixas): o miolo dela é zona livre, onde nada alinha, e o ponto em que o fim dela encosta no fim da tela também vale como parada. **Não alinha:** com o botão do mouse apertado (arrastando a barra de rolagem), com tecla de rolagem apertada, durante o próprio deslize (limite de 900 ms), nem ao abrir com `#algo` ou voltar de outra página (só depois de a pessoa rolar). Paradas medidas no carregamento, em `resize` (150 ms de atraso) e quando as fontes terminam de carregar, nunca a cada rolagem. **Ajustes no topo do arquivo:** `AJUSTE_AO_PARAR = true` (**`false` desliga o alinhamento e deixa a rolagem 100% livre**) e `ESPERA_MS = 160`. O CSS só mantém `scroll-padding-top: var(--nav-h)` (âncoras, pontos e script) em `@media (min-width: 961px) and (hover: hover) and (prefers-reduced-motion: no-preference)`; o mesmo critério liga o script.
- **Pontos de navegação** (`PontosSecoes.astro` + `scripts/secoes.ts`): fileira fixa na lateral direita, só a partir de 961px, dentro de uma pequena barra (fundo `--bg`, borda `--line-2`, cantos de 2px, sem sombra), a 8px da borda direita (4px de folga do conteúdo, mesmo em 961px; sem sobrepor a barra de rolagem). 8 pontos (o topo, "Início", e as seções 01 a 07): quadrados de 8px com contorno de 1,5px `--muted`; **o da seção atual fica cheio em `--accent-text`** (dourado). O nome ("04 · Cursos", fundo `.surface`, 12,5px) aparece à esquerda ao passar o mouse ou ao focar pelo teclado (`aria-label` em cada link; foco com contorno de 2px). Clicar leva até a seção com **deslize suave só nesse clique** (e nos links de âncora da própria página, como `/#contato`), sem deslize em `prefers-reduced-motion`; o foco vai para a seção. A seção atual é a que cruza a linha do meio da tela (`IntersectionObserver`, sem cálculo a cada rolagem). Contraste dos pontos medido: 7,2:1 e 5,6:1 (claro), 8,2:1 e 10,8:1 (escuro).
- Até 960px, sem mouse (`hover: none`) ou com movimento reduzido: rolagem normal, sem alinhamento (os pontos só existem a partir de 961px).

- **Cores fixas permitidas aqui:** só o campo de busca do topo (branco `#fff` com texto `#12213b`, nos dois temas). A lista de sugestões usa os tokens do tema (veja "Sugestões da busca").

## Globo ("Como funciona")
- A seção é uma `.sec` comum (uma tela, `--bg-2`), **sem rolagem presa** (saíram os 330vh, o `position: sticky`, o passo ativo ligado à rolagem e a barra de progresso). Os 3 passos são uma lista fixa: número e lugar em `--accent-text`, título em tinta, texto em `--muted` e uma linha `--accent` no topo de cada passo.
- **Globo:** projeção ortográfica (`d3.geoOrthographic`, escala 168 num SVG 420×420, centro em 210,210), oceano `--ocean`, terra `--land` com contorno fino, grade de 30° a 22% de opacidade e contorno de 1,4px. **Sem marcadores**: o mapa fica limpo (saíram os pontos numerados de Brasil, Atenas e Tóquio e o anel que pulsava).
- **Movimento (independe da rolagem):**
  - gira sozinho a **9° por segundo** (uma volta em 40 s), começando com o Brasil de frente (`λ = 48`), com inclinação normal `φ = −18`;
  - só gira enquanto o globo está na tela e a aba está visível (IntersectionObserver e `visibilitychange`); redesenha a cerca de 30 quadros por segundo;
  - com `prefers-reduced-motion` o globo fica **parado** (o arrasto continua funcionando).
- **Arrasto:** gira e inclina (`λ += dx × .5`, `φ −= dy × .35`, `φ` entre −70 e 70); ao soltar, ele segue girando de onde parou e a inclinação volta suave ao normal. Vale igual no celular (até 960px não muda nada: a seção só vira uma coluna).
- Bibliotecas (aprovadas pelo dono, usadas só no globo): `d3-geo`, `world-atlas` (`land-110m`) e `topojson-client`. Código em `scripts/globo.ts`.

## Demais páginas
Todas usam os mesmos tokens, fontes, menu, rodapé, painel de opções e logo da página inicial, e os mesmos cartões, botões, campos e espaços de imagem (`.vazio`: `--bg-2` com listras, nunca de sites externos; com o campo de imagem preenchido nos arquivos de dados, a imagem real aparece no lugar).
- **Topo das páginas internas (`CabecalhoPagina`):** título em Newsreader (`clamp(40px, 5.4vw, 64px)`), texto de apoio e, no slot, busca ou botões; uma linha `--line-2` embaixo.
- **Título de seção (`TituloSecao`):** número pequeno em dois dígitos ("01", `--accent-text`, 13px) **em cima** do título em Newsreader, na mesma coluna.
- **`/cursos`:** busca em caixa com botão da mesma altura, abas simples (Todos, Economia, Investimentos, Em breve) com sublinhado `--accent` que cresce e fica na ativa, e os mesmos cartões de curso da página inicial em 4 colunas (2 no tablet, 1 no celular).
- **Sugestões da busca** (página inicial e `/cursos`, v27; `scripts/busca-sugestoes.ts`, estilos `.sug-*` em `global.css`): lista logo abaixo do campo, com a **largura do campo**, fundo `--bg`, borda 1px `--line-2`, cantos de 2px, `--card-shadow` (some no escuro), `z-index` acima dos atalhos da página inicial. A partir de 1 letra: até **3 termos para completar** (15px, o trecho digitado em **negrito**) e, abaixo de um filete `--line`, os **resultados diretos** (título em 15px; nas aulas, o nome do curso em 13px `--muted`; à direita a etiqueta pequena em caixa alta "AULA", "CURSO" ou "MATERIAL", como os selos), no máximo 6 itens no total. Item marcado (setas ou mouse): fundo `--bg-2` e **barra dourada de 3px** à esquerda (`--accent-text`), como na barra de salas da Comunidade. Sem sugestão: linha `--muted` "Nenhuma sugestão. Aperte Enter para buscar.". Fade de 0,14s (desligado em `prefers-reduced-motion`). Contraste medido ≥ 4,5:1 nos dois temas, em 1440 e 390px.
- **Cartão de curso em `/cursos` (`CursoCartao`):** o **cartão inteiro é clicável** e leva ao curso (o link do nome, em Newsreader, se estica por cima do cartão; cursor de mão; foco visível com contorno de 3px em volta). "Ver as aulas", os links das aulas e "Começar o curso" continuam funcionando por cima. Vale também para cursos "Em breve" (a página do curso mostra o estado "Em breve").
- **Progresso nos cursos (v26)** (só para quem tem conta; `scripts/progresso.ts`, estilos em `global.css`): no cartão de curso e na página do curso aparece, abaixo da linha de meta, uma **barra fina** (4px, trilho `--line`, preenchimento `--accent-text`, `.progresso-barra`) e o texto "3 de 7 aulas" (13,5px, `--muted`), só quando há aula concluída. Aula concluída leva um **visto** desenhado em CSS (`.visto`, 6x11px, `--accent-text`) no fim da linha (cartões, sumário do curso e lista da página da aula). O link "Começar o curso" vira "Continuar o curso" (leva à primeira aula que falta) e "Rever o curso" quando está completo. Na página da aula, entre a descrição e "Aula anterior/Próxima": botão secundário "Marcar como concluída" (vira "Aula concluída · Desmarcar") ou, sem conta, o aviso "Entre ou crie uma conta para salvar seu progresso nos cursos.". **Ver as aulas** abre e fecha a lista de todos os cartões juntos. Sem cor nova.
- **`/cursos/[curso]`:** capa (espaço listrado com a coruja e a legenda), código (ECO 101…), título, "N aulas, nível …", descrição e "Começar o curso". Abaixo, "01 Aulas": **sumário** com linhas finas (`Sumario`): etiqueta "AULA 01" em destaque, miniatura 16:9 listrada com play, título em Newsreader e descrição; a linha recua 10px e ganha `--bg-2` ao passar o mouse. "Em breve" vira um selo quadrado de 2px com a coruja.
- **`/cursos/[curso]/[aula]`:** "Curso · aula N" em caixa alta pequena, título, vídeo (tela escura `#0a0d12`, cor fixa como numa tela de verdade), legenda, descrição, anterior/próxima (seta curta de traço fino) e a lista das aulas ao lado (compacta) ou abaixo no celular.
- **`/materiais`:** apostila na cor da marca (`CapaApostila`) com o arquivo numa linha (`ListaArquivos`: etiqueta PDF, nome em Newsreader, "Baixar" ou "Em breve"); "02 Provas e gabaritos" em cartões (`CartaoProva`: borda `--line-2`, sombra leve só no claro, capa 3:4 listrada, sobe 3px no hover).
- **`/comunidade`:** "I Mural" (o mural de verdade, veja "Mural da comunidade" abaixo) com a enquete em barras ao lado (a mesma da página inicial) e o link "Regras da comunidade", e "II Livros sugeridos" (capas 2:3, sobem 3px no hover). Saiu a seção "Conversas" (chat de exemplo); o desenho dos **Canais** está no fim deste arquivo; a prévia estática da página inicial não mudou.
- **`/entrar`, `/criar-conta`, `/recuperar-conta` e 404:** título à esquerda e formulário em caixa à direita. A página inteira, com menu e rodapé compacto, cabe na tela em 1920px, 1280px (também 1280×720) e 390×844 (a classe `.tela-cheia` faz o bloco ocupar o espaço entre o menu e o rodapé). Em celulares menores ou muito baixos (ex.: 360×740), `/criar-conta` rola bastante, nunca poucos pixels.
- **Setas (`Seta`):** só "direita" e "esquerda", em traço fino de 1,8px (`currentColor`).

## Contas de usuário (telas de conta)
Só nome de usuário e senha, sem e-mail. As páginas continuam estáticas; o estado de login vem de `/api/eu` pelo navegador. Com `CONTAS_ATIVAS = false` (`src/config.ts`) os formulários dão lugar a **"[As contas ainda não estão disponíveis]"** (`ContasIndisponiveis.astro`).
- **Molde** (`PaginaConta.astro`, `/criar-conta`, `/entrar`, `/recuperar-conta`): título à esquerda e formulário à direita, ocupando a tela entre o menu e o rodapé compacto (`.tela-cheia`). Cabe em 1920px, 1280px (também 1280×720) e 390×844; em celulares menores ou muito baixos (ex.: 360×740) rola bastante, nunca poucos pixels.
- **"Manter conectado neste aparelho"** (`/entrar`, ajustes de 10/11/2026): caixa `.aceite` (a mesma do aceite dos Termos: 20px, `accent-color: --accent-text`), **marcada por padrão**, entre "Esqueci minha senha" e o "não sou robô"; texto de 15px e, embaixo, a dica "Desmarque em computadores compartilhados." (13,5px, `--muted`). Contraste medido: 14,9:1 (texto) e 7,2:1 (dica) no claro; 16,3:1 e 8,2:1 no escuro.
- **Campos:** campo em caixa (veja Componentes), rótulo 600 acima, dica pequena, e **mensagem perto do campo** (`aria-live="polite"`, espaço reservado): neutra em `--muted`, erro em `--erro`, sucesso em `--ok`.
- **Nome de usuário:** checagem ao vivo, aviso "Não use seu nome real, telefone, escola nem sua idade no nome de usuário." e o botão de texto **"Sugerir um nome"**.
- **Senha** (`CampoSenha.astro`): botão de texto **Mostrar/Ocultar**, dica "Use pelo menos 10 caracteres. Uma frase longa é fácil de lembrar e difícil de adivinhar." e um indicador de força discreto de 3 barrinhas com o texto ao lado (Fraca = `--erro`, Boa = `--accent`, Forte = `--ok`), só como dica.
- **Anti-robô:** Turnstile da Cloudflare (tema claro/escuro acompanha o site).
- **Aceite:** "Li e aceito os Termos de Uso e a Política de Privacidade" (links para `/termos` e `/privacidade`, placeholders).
- **Tela do código de recuperação** (`TelaCodigo.astro`): faixa de aviso com borda esquerda de 3px em `--accent`, o código numa caixa de 1px em `--line-2` com fundo `--bg-2`, botões **Copiar** e **Baixar .txt**, a caixa **"Guardei meu código"** e **Continuar** (desativado até marcar).
- **Minha conta** (`/conta`): painéis `--bg-2` com borda `--line-2` e cantos de 2px: Trocar a senha, Código de recuperação, Sair e **Excluir minha conta** (borda e título em `--erro`).
- **Menu:** deslogado mostra "Entrar" e "Criar conta"; logado, o **nome de usuário** num botão secundário pequeno (máx. 170px) com um pequeno menu (**Minha conta** e **Sair**). O espaço fica reservado até `/api/eu` responder.
- **Trava da comunidade** (`TravaAviso.astro`): quem não tem conta lê tudo, mas os campos de mensagem ficam desativados com o aviso "Entre ou crie uma conta para participar.". Na enquete o aviso é "Entre ou crie uma conta para votar." (aparece ao clicar numa opção). Não existe mais "Sugerir um livro".

## Animações
Calmas, com a curva `--ease` (`cubic-bezier(.2,.7,.2,1)`). CSS e `IntersectionObserver`; sem biblioteca. **Todas desligadas com `prefers-reduced-motion`.** Sem brilho, vidro, degradê, paralaxe, título "digitando" ou cursor customizado.
- **Entrada do topo:** título, texto, busca e imagem sobem 18px e aparecem em sequência (0,15s a 0,45s de atraso), depois de as fontes carregarem; uma cortina da cor da marca abre da esquerda para a direita sobre a imagem.
- **Ao rolar:** cada seção sobe 18px e aparece, e a linha fina do topo dela se desenha da esquerda para a direita (1,2s).
- **Números:** contam de 0 ao valor em 1,5s (freando no fim). **Gráfico de juros:** as duas linhas se desenham (`stroke-dashoffset`, 2s) e depois aparecem os rótulos.
- **Barra de leitura:** 3px em `--accent` no topo da página inicial, cresce com a rolagem.
- **Links:** o sublinhado cresce da esquerda para a direita ao passar o mouse (no menu, o de destaque faz o mesmo). **Cartões e atalhos:** sobem 3px, o filete de destaque cresce no topo, a imagem aproxima. **Capa da apostila:** inclina 1,2° e sobe 4px. **"Mais" (círculo de seta):** o círculo ganha a cor do botão e anda 3px.
- **Canais:** sem animação própria (as mensagens novas só entram na lista). **Enquete:** as barras crescem (1s) até a porcentagem real; atualiza ao voltar para a aba e a cada 30 s. **Globo:** gira sozinho. **Rolagem da página inicial:** vai de seção em seção, deslizando (veja "Rolagem de página em página").

## Mudanças de identidade na v18 (Fases 1, 2 e 3), para o Design System
- Cores: 3 paletas × 2 temas, nomes `marinho`/`tinta`/`papiro` × `light`/`dark` (antes: Papiro e Noite). Tokens novos: `--bg-2`, `--line-2`, `--brand`, `--on-brand`, `--on-brand-2`, `--brand-line`, `--accent-text`, `--btn-bg`, `--btn-text`, `--land`, `--ocean`.
- Fontes: Newsreader (títulos) e Public Sans (texto); saem Young Serif, Lexend e Kalam.
- Fundo plano: saem o céu estrelado e o fundo contínuo (`Ceu.astro`, `Fundo.astro`, `scripts/ceu.ts`).
- Cantos de 2px, sem pílulas; botão quadrado de tema; menu sem desfoque; rodapé em faixa `--brand` sem meandro.
- Logo: 6 versões (o armilar antigo agora é a B); favicon novo (versão A).
- Painel "Opções de identidade" e link da escolha (temporários, até o dono fechar a identidade).
- Campos em caixa (saem a folha pautada e o campo sublinhado); balões e posts sem borda irregular; marca-texto, fita e carimbo girado saem.

**Fase 2 (página inicial):**
- Faixa de marca (`--brand`) no topo, com busca branca e imagem listrada; três atalhos sobrepostos à base dela.
- Seções com rótulo à esquerda ("01" + nome em caixa alta) e linha fina que se desenha; saem os algarismos romanos, as constelações e o sumário lateral na página inicial.
- Cartão de curso novo (borda `--line-2`, selo em `--btn-bg`, filete de destaque no hover, mesma altura); capa da apostila em `--brand` (sai a espiral); linhas de arquivo com etiqueta PDF no lugar dos cartões de canto dobrado.
- Prévia de canais em lista (sem balões); enquete em barras (sai a de risquinhos na página inicial); gráfico de juros limpo, sem folha quadriculada.
- Faixa "Você sabia?" em `--brand` com a moeda (círculo de 1px, sem hachura) e chamada sem seta desenhada à mão.
- Globo sem traço à mão e sem fio com alfinetes. Barra de leitura de 3px.
- Saem `Prancha`, `Constelacao`, `SumarioLateral` e `CarimboGratuito`.

**Fase 3 (demais páginas):**
- Topo das páginas internas com linha `--line-2` embaixo; título de seção com número de dois dígitos ("01") em vez de algarismo romano.
- Sumário de aulas em linhas finas com etiqueta "AULA 01" (saem o fio de Ariadne, os alfinetes e a linha pontilhada); abas de `/cursos` com sublinhado reto (sai o traço à mão).
- Cartões de prova lisos (saem o canto dobrado e o recorte); lista de arquivos em linhas com etiqueta PDF (sai o quadradinho à mão); capas de livro listradas (saem a inclinação e as cores sólidas); capas da apostila e de posts no mesmo espaço listrado.
- Selo "Em breve" quadrado (sai o carimbo redondo girado com tinta falhada); coruja do 404 lisa e reta; contador de canais em quadradinho de 2px (sai a pílula).
- Enquete única, em barras, para a página inicial e para `/comunidade` (saem os risquinhos de contagem).
- Avisos de conta e de trava com borda sólida `--line-2` e fundo `--bg-2` (saem as bordas tracejadas); código de recuperação em caixa de 1px.
- Saem de vez a letra à mão, os filtros de traço à mão, o alfinete, o meandro, os louros e os nomes de cor antigos (`--pen`, `--surface`, `--thread`…).
- Novo: `docs/identidade.md` (como fechar a identidade).

## Mudanças de identidade na v19, Fase 1 (para o Design System)
- Identidade fechada: paleta **marinho e ouro** (saem tinta e bronze e papiro), logo **selo com A** (saem esfera, armilar, bandas e escudo); o logo **só o nome** fica como assinatura (rodapé, capa da apostila, documentos).
- Favicon novo (selo com A) e `apple-touch-icon.png` e `favicon.ico` gerados do mesmo desenho.
- Painel "Opções de identidade" e parâmetros do link (`?paleta=`, `?logo=`, `?tema=`) removidos.
- Tema padrão **sempre claro**; o escuro só depois do clique no botão sol/lua.
- Novos tokens `--surface`, `--on-surface`, `--on-surface-2`, `--surface-line` (e `--surface-2`, `--surface-line-2`, `--surface-accent`, `--surface-erro`, `--surface-ok`): menu e todos os cartões em azul escuro no claro e azul-gelo no escuro.

## Mudanças de identidade na v19, Fase 2 (para o Design System)
- Página inicial: cada seção ocupa a tela e, no computador, ao parar de rolar a página se alinha à seção mais próxima (veja "Rolagem da página inicial"). O rótulo (número + nome) passa para **cima** do título e o conteúdo usa a largura inteira.
- Seções alternam `--bg` e `--bg-2`; faixa de marca e atalhos numa tela só.
- **Cursos na home:** 4 cartões grandes só com imagem 4:5 e nome (Newsreader) sobre a superfície; cada um é um link para `/cursos`. Cartão completo continua em `/cursos`.
- **Comunidade na home:** prévia estática, um bloco-link para `/comunidade` com "Entrar na comunidade →" no hover; sem digitação nem campos.
- Saem "Você sabia?", a chamada final e a coleção de curiosidades.
- `TituloSecao` das páginas internas também com o número em cima do título.

## Mudanças de identidade na v19, Fase 3 (para o Design System)
- Os espaços de imagem listrados viram **fotos reais de placeholder** (Pexels, sem exigir atribuição): topo da página inicial, capa do vídeo, 4 cursos, capa da apostila (com véu azul), capa das provas, 4 livros e 3 posts. As miniaturas das aulas usam a capa do curso.
- Novo componente `Foto` (otimização, tamanhos, lazy, alt) e `docs/creditos-imagens.md` com autor, fonte e licença de cada foto, avisando que são placeholders a substituir.
- Texto sobre foto sempre com véu ou fundo sólido; selos "Novo"/"Em breve" continuam sólidos sobre a imagem.

## Mudanças na v20, Fase 1 (busca) — para o Design System
- Sem mudança de visual. A busca do topo da página inicial e a de `/cursos` passam a achar também pela descrição e por palavras-chave, com tolerância a acentos, plural e erros de digitação; sem resultado, a lista mostra "Nada encontrado. Tente outra palavra." e o link "Ver todos os cursos".

## Mudanças na v20, Fase 3 (comunidade) — para o Design System
- **Enquete** (`Enquete.astro`): agora mostra o resultado real. Cada opção continua sendo uma barra (`opacity: .22` de `--accent`); na opção em que a pessoa votou, borda `--accent-text` e uma etiqueta **"Seu voto"** (fundo `--btn-bg`, texto `--btn-text`, 10,5px, maiúsculas, cantos de 2px). Depois de votar as opções deixam de ser clicáveis (cursor padrão, sem hover). Abaixo das opções, uma linha de estado em `--muted` (13,5px): "N votos · você já votou nesta enquete", "Ainda não há votos." ou o aviso de erro (`--erro`). A legenda fica sob a pergunta; na página inicial a enquete é só uma prévia de leitura (sem legenda e sem aviso). **Remover voto:** depois de votar aparece, na linha de estado (à direita), o botão de texto **"Remover meu voto"** (`.botao-texto`, 13,5px, sublinhado); ao clicar o voto some, "Seu voto" desaparece e as opções voltam a ser clicáveis.
- **Livros:** sai o botão "Sugerir um livro" (e o aviso de trava ao lado). Entra uma linha de texto normal, pequena (13px na página inicial, 14px em `/comunidade`), cor `--muted`, sem ícone e sem caixa de alerta, logo abaixo do título da seção: "Os livros são sugestões de leitura complementar. Você não precisa deles para acompanhar os cursos." Aparece uma vez por página.

## Mudanças na v20, Fase 2 (contas) — para o Design System
- Senha: o texto de ajuda das 3 palavras virou "Use pelo menos 10 caracteres. Uma frase longa é fácil de lembrar e difícil de adivinhar."; o medidor passou de 4 para **3 barrinhas** com o texto "Fraca / Boa / Forte" ao lado (12,5px, `--muted`).
- Mensagem de senha comum: "Essa senha é muito comum. Escolha outra, mais longa e só sua." Mensagem de senha curta: "A senha precisa ter pelo menos 10 caracteres."
- O nome de usuário não diferencia maiúsculas de minúsculas (sem mudança visual).

## Mural da comunidade (`Mural.astro`, `scripts/mural.ts`) — para o Design System
Só texto, só com conta para escrever. Sem imagens, links, curtidas, ranking, notificações nem rolagem infinita. A única identidade é o **nome de usuário com o avatar padrão da coruja**. Visual atual, **sem animação nova**.
- **Caixa de escrever** (no fundo da página, avatar à esquerda): escolha **Pergunta** ou **Discussão** (opções de rádio), curso opcional (`.campo`, lista dos cursos reais, "Sem curso"), texto (`.campo`) com **contador** `0/500` (`--muted`, 13,5px), botão **Publicar** (`.botao-pequeno`) e a linha de apoio "Não compartilhe dados pessoais nem links. Respeite os outros." com o link `.link` "Regras da comunidade". Mensagens perto do campo (`.campo-msg`, `aria-live`): erro em `--erro`, sucesso em `--ok`. Quem não tem conta vê os campos desativados e o aviso `TravaAviso`. Com `COMUNIDADE_POSTAR = false` (começa assim) só aparece a caixa desativada com **"Em breve"** (`--muted`, 600).
- **Cartão de post** (`.post.surface`): borda `--line-2`, cantos de 2px, `--card-shadow` só no claro. Topo: avatar, nome de usuário (600) e, nos posts nossos, o selo **"Oficial"** (fundo `--btn-bg`, 10,5px, maiúsculas); abaixo, "há 2 horas · Pergunta · curso" (`--muted`, 13px). Texto 16px. Faixa de aviso (borda esquerda de 3px em `--accent`, fundo `--bg-2`): **"Aguardando aprovação"** e "Seu post não foi aprovado: <motivo>" (só quem escreveu vê). Rodapé com linha fina: botões de texto **Responder** (com "N respostas" ao lado), **Denunciar** (não aparece no próprio post) e **Apagar** (só no próprio).
- **Respostas** abrem dentro do cartão (um nível só): linha fina em cima, cada resposta com nome, data relativa, texto 15px e os botões Denunciar e Apagar; caixa curta `0/300` com o botão **Responder**. Sem conta: o mesmo aviso `TravaAviso`.
- **Denunciar:** janela nativa `<dialog>` na superfície (`.surface`), largura máx. 380px, título "Denunciar", motivos (Ofensivo, Dados pessoais, Spam, Outro), botões **Enviar denúncia** e **Cancelar**, confirmação "Obrigado, vamos analisar." (fecha sozinha). Fundo escurecido (`rgba(10,20,40,.55)`). Teclado e `Esc` funcionam; o foco volta ao botão que abriu.
- **Estados:** "Carregando…", "Ainda não há posts. Seja a primeira pessoa a perguntar." e erro "Não foi possível carregar o mural. Tente de novo." com o botão **Tentar de novo**; lista de 10 em 10 com o botão secundário **Ver mais**.
- Para quem não tem conta, **Denunciar** leva a `/entrar?proximo=/comunidade`; as respostas podem ser lidas.

### Regras da comunidade (`/comunidade/regras`)
Página de texto (provisório, marcada como "Rascunho para revisão"): topo padrão das páginas internas (`CabecalhoPagina`, com o link "← Comunidade"), lista numerada em coluna de até 65 caracteres: número "01" em `--accent-text` (13px) em cima do título em Newsreader (28px), texto em `--muted`, linha fina `--line-2` em cima de cada regra. Termina com o link `.link` "Voltar à comunidade". Linkada da caixa de escrever e abaixo da enquete.

## Painel da equipe (`/admin`, `layouts/Painel.astro`) — para o Design System
Área só para quem tem cargo (moderador, administrador ou master). Mesmos tokens, fontes e cartões do site.
- **Aba "Painel" no menu**, ao lado de Materiais (mesma linha, mesmo sublinhado de destaque no item atual), **só para quem tem cargo** (o menu pergunta a `/api/eu`; no celular entra na lista do painel de links). O nome é neutro de propósito: não é o nome de nenhum cargo.
- **Molde do painel:** o menu do site no topo e, abaixo, duas colunas: menu do painel à esquerda (220px, sticky) e o conteúdo (título em Newsreader `clamp(34px, 4vw, 48px)`). O menu é uma lista com linha fina `--ink` em cima, itens de 15px com linha `--line-2` embaixo; o item atual tem borda esquerda de 3px em `--accent`, fundo `--bg-2` e peso 600. Em cima: "Cargo: **Moderador**" (`--muted`, 14px). Itens que ainda não funcionam levam a etiqueta **"Em breve"** (caixa de 2px, borda `--line-2`, `--muted`, 10,5px, maiúsculas) e só aparecem para quem os veria. **Celular (até 860px):** o menu vira uma fileira de abas (caixas de borda `--line-2`) que rola de lado, só ela, nunca a página.
- **Início:** "Olá, <nome>. Você entrou como <Cargo>." e três cartões `.surface` com números grandes (Newsreader, `clamp(40px, 4.4vw, 60px)`): aguardando aprovação, itens com denúncia aberta e contas silenciadas (1 coluna no celular).
- **Aplicativo da comunidade** (`/comunidade`, v24; protótipo `referencias/comunidade-v24.html`): faixa azul (`--brand`) compacta (rótulo, título `clamp(34px,4vw,48px)`, apoio e busca) e, abaixo, **um bloco único** (borda 1px `--line-2`, cantos de 2px, `--card-shadow`, no `.container`) com três colunas e altura `clamp(600px, 100svh - 64px - 176px, 820px)`, cada uma com rolagem própria: **barra de salas** de 248px (`.surface`; grupos "MURAL"/"CANAIS" em caixa alta de 12px; item de 15,5px; o ativo com fundo `--bg-2` e **barra de 3px** à esquerda em `--accent-text`; canal "só equipe" com cadeado de 13px; rodapé com avatar + nome ou texto + Entrar/Criar conta), **sala** (cabeçalho de 66px com título Newsreader 26px + linha de apoio; o Mural tem corpo em `--bg-2` com cartões `.cx` e filtro Tudo · Perguntas · Discussões sublinhado em `--accent`; o canal tem mensagens agrupadas, separador "Hoje", a própria mensagem com barra de 3px `--accent` e fundo de 8%, e rodapé fixo para escrever) e **coluna da direita** de 308px (enquete sem cartão azul + "Combinados" com marcadores quadrados `--accent` + CVV 188 + link das regras). Mural: post oficial/fixado com barra de 3px `--accent` à esquerda, post próprio pendente com borda tracejada, caixa de escrever que abre tipo/curso/contador com animação de altura (`0fr`→`1fr`, desligada em `prefers-reduced-motion`). **Responsivo:** 761–1180px barra de 232px + centro, e a direita desce como cartão de duas colunas (Enquete | Combinados; uma coluna em ≤860px); ≤760px a barra vira uma fileira horizontal rolável colada no topo (item ativo com sublinhado de 3px), o bloco perde a altura fixa (o canal tem `max-height: 62svh`) e o botão Publicar vai para linha própria. Abaixo: **01 Livros sugeridos** em fundo `--bg-2` (4 colunas; 2 até 1100px). Sem cor nova.
- **Canais** (sala do aplicativo da comunidade, `Canais.astro`): sem lista própria (os canais ficam na barra de salas). Mensagem: nome 14,5px em 600 + hora de 12px, texto de 15,5px; mensagens seguidas da mesma pessoa não repetem o nome; ações Denunciar/Apagar aparecem ao passar o mouse ou focar (sempre visíveis no toque). Rodapé fixo: caixa de até 3 linhas + botão Enviar e a nota de dados pessoais. Visitante: painel central com cadeado e botões Entrar/Criar conta, sem nenhuma mensagem.
- **Aviso de troca de senha** (`/conta?trocar-senha=1`, classe `.aviso-troca`): caixa de 2px com borda de 2px em `--accent`, fundo `--bg-2`, título Newsreader `clamp(24px, 3vw, 30px)` e texto de 17px em `--ink`; o quadro "Trocar a senha" ganha contorno de 3px em `--accent` (`.painel-destaque`). Nenhuma cor nova.
- **Telas de trabalho** (`styles/painel.css`; componentes em `components/painel/`): **abas** de texto 16px/600 com sublinhado de 2px em `--accent` no atual e uma **contagem** (caixa de 2px `--btn-bg`/`--btn-text`) quando há pendências; **cartões de item** (`.item.surface`, 16px 18px) com autor 15px/600, selo de cargo (caixa `--btn-bg`, 10,5px, maiúsculas) e selo de estado (borda `--line-2`), meta 13,5px em `--muted`, texto 15,5px, aviso com borda esquerda de 3px `--accent` em `--bg-2` e uma linha de **ações em texto** (`.botao-texto`; "Apagar"/"Deletar" em `--erro`, 14px); **janelas** `<dialog class="janela surface">` de 400px (recusar, silenciar, deletar); filtros em linha; lista do **Registro** (data 13px `--muted` e a frase, linha `--line-2`). Nenhuma cor nova.
- **Sem cache e fora das buscas:** `noindex`, `Cache-Control: no-store`, `X-Frame-Options: DENY`.
