# ARA 847 · Color Grading

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Cores de cinema, na sua sala de cor — sem mandar um frame pra nuvem.**

O ARA 847 é um agente local e privado de color grading: presets de look
(cinema teal & orange, noir, vintage, por-do-sol, noite-fria), temperatura,
contraste, saturação, lift/gamma/gain por canal e split toning de sombras e
luzes. Ele aplica a grade numa cena de exemplo com cores conhecidas (antes/
depois conferível número a número), analisa média, clipping e saturação, e
exporta a LUT 3D procedural em formato `.cube` (17³) pronta pra usar no seu
editor. Rust, só biblioteca padrão, zero dependências.

## O que ele faz

- **6 presets** com identidade: `neutro`, `cinema` (sombras teal, luzes
  quentes), `noir` (P&B de contraste alto), `vintage` (pretos levantados,
  desbotado quente), `por-do-sol` e `noite-fria`.
- **Ajustes por cima do preset**: temperatura (−100 frio … +100 quente),
  contraste, saturação e força do split toning — via JSON, CLI ou trackballs
  da interface.
- **Cena de exemplo** (paisagem costeira com 13 elementos de cor conhecida)
  transformada em SVG antes/depois, determinística.
- **LUT `.cube` 17³** gerada proceduralmente a partir da grade.
- **Análise**: cor média antes/depois, % de elementos em clipping e
  saturação média.

## Exemplo (saída real da demo)

```text
$ ./bin/ara847 demo
ARA 847 · Color Grading — preset cinema
temperatura +12 · contraste 1.12 · saturação 1.08 · split 0.16

 elemento          antes     depois
 céu               #7fb2d9  #8ebdd0
 sol               #f6d365  #ffe447
 nuvem             #f2f4f6  #ffffe0
 montanha longe    #5d7a8c  #5d7d87
 montanha perto    #3d5a4c  #315c4b
 mar               #2e6f8e  #1f738e
 areia             #e3c98f  #ffd877
 prédio            #b8a89a  #d7b18a
 janela acesa      #ffd27a  #ffe35d
 árvore            #4a7c43  #448039
 pele              #c98a5e  #ea8e4d
 camisa            #b03a3a  #c63637
 sombra            #2b2f36  #182f3d

média antes #98927c → depois #a09a70
clipping 30.8% dos elementos · saturação média 0.52
LUT .cube 17³ = 4913 entradas
```

![print da sala do colorista](assets/print.png)

![gráfico de curvas](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Sem crates externas: nada é baixado.

```sh
./bin/ara847 demo                                   # relatório do preset cinema
./bin/ara847 grade exemplo/grade-demo.json --svg antes-depois.svg
./bin/ara847 lut cinema look-cinema.cube            # LUT 3D .cube 17³
./bin/ara847 grafico assets/grafico.svg             # curvas + médias (determinístico)
./bin/ara847 serve                                  # http://127.0.0.1:8470
make test                                           # testes
make check                                          # testes + gráfico byte a byte
```

O JSON de grade aceita `preset`, `temperatura`, `contraste`, `saturacao` e
`forca_split` (veja `exemplo/grade-demo.json`).

## Interface web — sala do colorista

`./bin/ara847 serve` sobe uma sala de cor escura em `127.0.0.1:8470`:
monitor de referência com antes/depois lado a lado, botões de preset e três
trackballs com anel de cores (temperatura, contraste, saturação) que giram
conforme o ajuste, com leitura de clipping e das cores elemento a elemento.

## API local

| Rota | Método | O que devolve |
|---|---|---|
| `/api/health` | GET | `{"ok":true,"agente":"ara847","porta":8470,...}` |
| `/api/demo` | GET | grade cinema: elementos, médias, clipping e SVG antes/depois |
| `/api/grade` | POST | corpo `{"preset":"noir","temperatura":10,...}` → mesmo formato |

## Testes

```sh
cargo test
```

12 testes cobrindo hex ida/volta, grade neutra identidade, presets, direção
do split toning do cinema, noir em P&B, temperatura, formato/tamanho da LUT,
determinismo da cena e do gráfico, JSON com clamp e as rotas do servidor.

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:8470`, sem rede
externa, sem CDN, sem telemetria e sem dependências. Nenhum frame, cor ou
ajuste sai daqui.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
