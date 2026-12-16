# Changelog

## 1.0.0 — 2026-12-16

- Primeira versão do ARA 847 — Color Grading (família 8xx Criação & Mídia).
- Núcleo Rust só com biblioteca padrão: presets (neutro, cinema
  teal & orange, noir, vintage, por-do-sol, noite-fria), temperatura,
  contraste, saturação, lift/gamma/gain por canal, split toning
  sombras/luzes, LUT 3D procedural em formato .cube (17³), cena de
  exemplo SVG antes/depois e análise de média/clipping/saturação.
- CLI: `demo`, `grade`, `lut`, `grafico`, `serve`, `--version`.
- Interface web em sala de colorista (127.0.0.1:8470): monitor de
  referência com antes/depois e três trackballs.
