//! grafico.svg determinístico: curvas de transferência R/G/B do preset
//! cinema (rampa de cinza 0..1) e médias antes/depois por canal.

use crate::nucleo::{analisar, aplicar, demo, Cor};

pub fn grafico_svg() -> String {
    let grade = demo();
    let (x0, y0, w, h) = (70.0f64, 40.0f64, 300.0f64, 300.0f64);
    let mut curvas = String::new();
    for (canal, cor) in [(0, "#e05252"), (1, "#52b06a"), (2, "#5277e0")] {
        let mut pontos = String::new();
        for i in 0..=20 {
            let v = i as f64 / 20.0;
            let entrada = match canal {
                0 => Cor::new(v, 0.5, 0.5),
                1 => Cor::new(0.5, v, 0.5),
                _ => Cor::new(0.5, 0.5, v),
            };
            let saida = aplicar(&grade, entrada);
            let yv = [saida.r, saida.g, saida.b][canal];
            pontos.push_str(&format!(
                "{:.1},{:.1} ",
                x0 + v * w,
                y0 + h - yv.clamp(0.0, 1.0) * h
            ));
        }
        curvas.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"3\"/>\n",
            pontos.trim(),
            cor
        ));
    }
    let a = analisar(&grade);
    let mut barras = String::new();
    for (i, (rotulo, antes, depois, cor)) in [
        ("R", a.media_antes.r, a.media_depois.r, "#e05252"),
        ("G", a.media_antes.g, a.media_depois.g, "#52b06a"),
        ("B", a.media_antes.b, a.media_depois.b, "#5277e0"),
    ]
    .iter()
    .enumerate()
    {
        let bx = 460.0 + i as f64 * 70.0;
        barras.push_str(&format!(
            "<rect x=\"{bx:.0}\" y=\"{:.1}\" width=\"22\" height=\"{:.1}\" fill=\"#8a8f98\"/>\n<rect x=\"{:.0}\" y=\"{:.1}\" width=\"22\" height=\"{:.1}\" fill=\"{cor}\"/>\n<text x=\"{:.0}\" y=\"368\" text-anchor=\"middle\" font-size=\"14\" fill=\"#ddd\">{rotulo}</text>\n",
            y0 + h - antes * h,
            antes * h,
            bx + 26.0,
            y0 + h - depois * h,
            depois * h,
            bx + 24.0,
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"410\" viewBox=\"0 0 720 410\">\n<title>ARA 847 — curvas do preset cinema e médias RGB</title>\n<rect width=\"720\" height=\"410\" fill=\"#14161a\"/>\n<text x=\"70\" y=\"28\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#f0e6d2\">Curvas de transferência — preset cinema</text>\n<rect x=\"{x0}\" y=\"{y0}\" width=\"{w}\" height=\"{h}\" fill=\"#1d2026\" stroke=\"#3a3f47\"/>\n<line x1=\"{x0}\" y1=\"{}\" x2=\"{}\" y2=\"{y0}\" stroke=\"#555\" stroke-dasharray=\"5 5\"/>\n{curvas}<text x=\"460\" y=\"28\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#f0e6d2\">Média da cena (antes cinza)</text>\n{barras}<text x=\"70\" y=\"392\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#9aa0a8\">ARA 847 · Color Grading · determinístico, gerado pelo comando grafico</text>\n</svg>\n",
        y0 + h,
        x0 + w
    )
}
