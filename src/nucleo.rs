//! Núcleo do ARA 847 — Color Grading.
//!
//! Modelo: uma `Grade` (preset + temperatura, contraste, saturação,
//! lift/gamma/gain por canal e split toning sombras/luzes) é aplicada a
//! cores RGB em 0..1. Da grade saem a cena de exemplo transformada
//! (SVG antes/depois), uma LUT 3D procedural em formato .cube e a
//! análise de médias/clipping. Tudo determinístico e offline.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cor {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl Cor {
    pub fn new(r: f64, g: f64, b: f64) -> Cor {
        Cor { r, g, b }
    }
    pub fn de_hex(hex: &str) -> Option<Cor> {
        let h = hex.trim().trim_start_matches('#');
        if h.len() != 6 {
            return None;
        }
        let v = u32::from_str_radix(h, 16).ok()?;
        Some(Cor::new(
            ((v >> 16) & 0xff) as f64 / 255.0,
            ((v >> 8) & 0xff) as f64 / 255.0,
            (v & 0xff) as f64 / 255.0,
        ))
    }
    pub fn hex(&self) -> String {
        let q = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
        format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
    }
    pub fn luma(&self) -> f64 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }
    fn clamp(&self) -> Cor {
        Cor::new(
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
        )
    }
}

#[derive(Clone, Debug)]
pub struct Grade {
    pub preset: String,
    /// -100 (frio) .. +100 (quente)
    pub temperatura: f64,
    /// 1.0 = neutro
    pub contraste: f64,
    /// 1.0 = neutro, 0 = preto e branco
    pub saturacao: f64,
    pub lift: [f64; 3],
    pub gamma: [f64; 3],
    pub gain: [f64; 3],
    /// cor empurrada nas sombras / nas luzes (split toning), -1..1 por canal
    pub sombra: [f64; 3],
    pub luz: [f64; 3],
    pub forca_split: f64,
}

impl Grade {
    pub fn neutra() -> Grade {
        Grade {
            preset: "neutro".into(),
            temperatura: 0.0,
            contraste: 1.0,
            saturacao: 1.0,
            lift: [0.0; 3],
            gamma: [1.0; 3],
            gain: [1.0; 3],
            sombra: [0.0; 3],
            luz: [0.0; 3],
            forca_split: 0.0,
        }
    }
}

pub const PRESETS: [&str; 6] = ["neutro", "cinema", "noir", "vintage", "por-do-sol", "noite-fria"];

pub fn preset(nome: &str) -> Result<Grade, String> {
    let mut g = Grade::neutra();
    g.preset = nome.to_string();
    match nome {
        "neutro" => {}
        // Teal & orange clássico: sombras azul-esverdeadas, luzes quentes.
        "cinema" => {
            g.temperatura = 12.0;
            g.contraste = 1.12;
            g.saturacao = 1.08;
            g.lift = [-0.02, 0.01, 0.04];
            g.gamma = [1.02, 1.0, 0.98];
            g.gain = [1.05, 1.0, 0.94];
            g.sombra = [-0.4, 0.25, 0.55];
            g.luz = [0.55, 0.2, -0.35];
            g.forca_split = 0.16;
        }
        "noir" => {
            g.contraste = 1.35;
            g.saturacao = 0.0;
            g.lift = [-0.03; 3];
            g.gamma = [1.08; 3];
            g.gain = [1.06; 3];
        }
        "vintage" => {
            g.temperatura = 28.0;
            g.contraste = 0.88;
            g.saturacao = 0.78;
            g.lift = [0.06, 0.045, 0.02]; // pretos levantados, desbotado
            g.gamma = [1.05, 1.0, 0.95];
            g.gain = [1.02, 0.98, 0.88];
            g.sombra = [0.2, 0.05, -0.25];
            g.luz = [0.35, 0.15, -0.3];
            g.forca_split = 0.12;
        }
        "por-do-sol" => {
            g.temperatura = 55.0;
            g.contraste = 1.06;
            g.saturacao = 1.22;
            g.gain = [1.1, 0.98, 0.82];
            g.sombra = [0.3, -0.1, 0.35];
            g.luz = [0.7, 0.25, -0.5];
            g.forca_split = 0.18;
        }
        "noite-fria" => {
            g.temperatura = -48.0;
            g.contraste = 1.1;
            g.saturacao = 0.9;
            g.lift = [-0.02, 0.0, 0.05];
            g.gain = [0.88, 0.97, 1.12];
            g.sombra = [-0.3, 0.05, 0.6];
            g.luz = [-0.2, 0.1, 0.4];
            g.forca_split = 0.15;
        }
        outro => {
            return Err(format!(
                "preset desconhecido: {outro} (use {})",
                PRESETS.join(", ")
            ))
        }
    }
    Ok(g)
}

/// Aplica a grade a uma cor: temperatura → lift/gamma/gain → contraste →
/// saturação → split toning. Resultado sempre em 0..1.
pub fn aplicar(grade: &Grade, cor: Cor) -> Cor {
    let t = grade.temperatura.clamp(-100.0, 100.0) / 100.0;
    let mut c = [
        cor.r + t * 0.09,
        cor.g + t * 0.02,
        cor.b - t * 0.11,
    ];
    for i in 0..3 {
        // lift age mais nas sombras, gain escala tudo, gamma curva o meio
        let v = c[i] * grade.gain[i] + grade.lift[i] * (1.0 - c[i].clamp(0.0, 1.0));
        c[i] = v.clamp(0.0, 1.5).powf(1.0 / grade.gamma[i].max(0.05));
        c[i] = (c[i] - 0.5) * grade.contraste + 0.5;
    }
    let mut cor = Cor::new(c[0], c[1], c[2]);
    let l = cor.luma();
    cor = Cor::new(
        l + (cor.r - l) * grade.saturacao,
        l + (cor.g - l) * grade.saturacao,
        l + (cor.b - l) * grade.saturacao,
    );
    let l = cor.luma().clamp(0.0, 1.0);
    let peso_sombra = (0.5 - l).max(0.0) * 2.0;
    let peso_luz = (l - 0.5).max(0.0) * 2.0;
    cor = Cor::new(
        cor.r + (grade.sombra[0] * peso_sombra + grade.luz[0] * peso_luz) * grade.forca_split,
        cor.g + (grade.sombra[1] * peso_sombra + grade.luz[1] * peso_luz) * grade.forca_split,
        cor.b + (grade.sombra[2] * peso_sombra + grade.luz[2] * peso_luz) * grade.forca_split,
    );
    cor.clamp()
}

/// Cena de exemplo: paisagem costeira com personagem — cada elemento tem
/// cor-base conhecida, então antes/depois é conferível número a número.
pub struct Elemento {
    pub nome: &'static str,
    pub cor: &'static str,
}

pub fn cena() -> Vec<Elemento> {
    [
        ("céu", "#7fb2d9"),
        ("sol", "#f6d365"),
        ("nuvem", "#f2f4f6"),
        ("montanha longe", "#5d7a8c"),
        ("montanha perto", "#3d5a4c"),
        ("mar", "#2e6f8e"),
        ("areia", "#e3c98f"),
        ("prédio", "#b8a89a"),
        ("janela acesa", "#ffd27a"),
        ("árvore", "#4a7c43"),
        ("pele", "#c98a5e"),
        ("camisa", "#b03a3a"),
        ("sombra", "#2b2f36"),
    ]
    .iter()
    .map(|(nome, cor)| Elemento { nome, cor })
    .collect()
}

fn formas_cena(cores: &[String], dx: f64) -> String {
    // cores na ordem de cena()
    format!(
        r##"<g transform="translate({dx},0)">
<rect x="0" y="0" width="320" height="240" fill="{ceu}"/>
<circle cx="262" cy="46" r="24" fill="{sol}"/>
<ellipse cx="70" cy="42" rx="42" ry="13" fill="{nuvem}"/>
<ellipse cx="196" cy="30" rx="34" ry="10" fill="{nuvem}"/>
<polygon points="0,150 90,72 180,150" fill="{mlonge}"/>
<polygon points="110,160 220,86 320,160" fill="{mperto}"/>
<rect x="0" y="150" width="320" height="52" fill="{mar}"/>
<rect x="0" y="202" width="320" height="38" fill="{areia}"/>
<rect x="18" y="104" width="38" height="66" fill="{predio}"/>
<rect x="26" y="114" width="9" height="11" fill="{janela}"/>
<rect x="40" y="114" width="9" height="11" fill="{janela}"/>
<rect x="26" y="134" width="9" height="11" fill="{janela}"/>
<rect x="40" y="134" width="9" height="11" fill="{sombra}"/>
<circle cx="292" cy="168" r="20" fill="{arvore}"/>
<rect x="288" y="182" width="8" height="24" fill="{sombra}"/>
<circle cx="150" cy="176" r="11" fill="{pele}"/>
<rect x="138" y="187" width="24" height="34" rx="6" fill="{camisa}"/>
<ellipse cx="150" cy="226" rx="26" ry="5" fill="{sombra}" opacity="0.55"/>
</g>"##,
        ceu = cores[0],
        sol = cores[1],
        nuvem = cores[2],
        mlonge = cores[3],
        mperto = cores[4],
        mar = cores[5],
        areia = cores[6],
        predio = cores[7],
        janela = cores[8],
        arvore = cores[9],
        pele = cores[10],
        camisa = cores[11],
        sombra = cores[12],
    )
}

pub fn cena_svg(grade: &Grade, titulo: &str) -> String {
    let cores: Vec<String> = cena()
        .iter()
        .map(|e| aplicar(grade, Cor::de_hex(e.cor).unwrap()).hex())
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"268\" viewBox=\"0 0 320 268\">\n<title>{}</title>\n{}\n<text x=\"160\" y=\"260\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#ddd\">{}</text>\n</svg>\n",
        escapar(titulo),
        formas_cena(&cores, 0.0),
        escapar(titulo)
    )
}

pub fn antes_depois_svg(grade: &Grade) -> String {
    let neutra = Grade::neutra();
    let antes: Vec<String> = cena()
        .iter()
        .map(|e| aplicar(&neutra, Cor::de_hex(e.cor).unwrap()).hex())
        .collect();
    let depois: Vec<String> = cena()
        .iter()
        .map(|e| aplicar(grade, Cor::de_hex(e.cor).unwrap()).hex())
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"656\" height=\"268\" viewBox=\"0 0 656 268\">\n<title>antes e depois — {}</title>\n<rect width=\"656\" height=\"268\" fill=\"#14161a\"/>\n{}\n{}\n<text x=\"160\" y=\"260\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#ccc\">antes (neutro)</text>\n<text x=\"496\" y=\"260\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#ffd27a\">depois ({})</text>\n</svg>\n",
        escapar(&grade.preset),
        formas_cena(&antes, 0.0),
        formas_cena(&depois, 336.0),
        escapar(&grade.preset)
    )
}

/// LUT 3D procedural em formato .cube (Adobe), tamanho 17 por padrão:
/// vermelho varia mais rápido, como manda o formato.
pub fn lut_cube(grade: &Grade, tamanho: usize) -> String {
    let n = tamanho.clamp(2, 64);
    let mut s = format!(
        "TITLE \"ARA 847 {}\"\nLUT_3D_SIZE {}\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\n",
        grade.preset, n
    );
    for bi in 0..n {
        for gi in 0..n {
            for ri in 0..n {
                let d = (n - 1) as f64;
                let cor = aplicar(grade, Cor::new(ri as f64 / d, gi as f64 / d, bi as f64 / d));
                s.push_str(&format!("{:.6} {:.6} {:.6}\n", cor.r, cor.g, cor.b));
            }
        }
    }
    s
}

#[derive(Debug)]
pub struct Analise {
    pub media_antes: Cor,
    pub media_depois: Cor,
    pub clipping_pct: f64,
    pub saturacao_media: f64,
}

pub fn analisar(grade: &Grade) -> Analise {
    let elementos = cena();
    let (mut sa, mut sd, mut clip, mut sat) = ([0.0; 3], [0.0; 3], 0usize, 0.0);
    for e in &elementos {
        let base = Cor::de_hex(e.cor).unwrap();
        let depois = aplicar(grade, base);
        sa[0] += base.r;
        sa[1] += base.g;
        sa[2] += base.b;
        sd[0] += depois.r;
        sd[1] += depois.g;
        sd[2] += depois.b;
        if [depois.r, depois.g, depois.b]
            .iter()
            .any(|c| *c <= 0.001 || *c >= 0.999)
        {
            clip += 1;
        }
        let mx = depois.r.max(depois.g).max(depois.b);
        let mn = depois.r.min(depois.g).min(depois.b);
        sat += if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
    }
    let n = elementos.len() as f64;
    Analise {
        media_antes: Cor::new(sa[0] / n, sa[1] / n, sa[2] / n),
        media_depois: Cor::new(sd[0] / n, sd[1] / n, sd[2] / n),
        clipping_pct: clip as f64 / n * 100.0,
        saturacao_media: sat / n,
    }
}

pub fn relatorio(grade: &Grade) -> String {
    let a = analisar(grade);
    let mut s = format!(
        "ARA 847 · Color Grading — preset {}\ntemperatura {:+.0} · contraste {:.2} · saturação {:.2} · split {:.2}\n\n elemento          antes     depois\n",
        grade.preset, grade.temperatura, grade.contraste, grade.saturacao, grade.forca_split
    );
    for e in cena() {
        let base = Cor::de_hex(e.cor).unwrap();
        s.push_str(&format!(
            " {:<17} {}  {}\n",
            e.nome,
            base.hex(),
            aplicar(grade, base).hex()
        ));
    }
    s.push_str(&format!(
        "\nmédia antes {} → depois {}\nclipping {:.1}% dos elementos · saturação média {:.2}\nLUT .cube 17³ = {} entradas\n",
        a.media_antes.hex(),
        a.media_depois.hex(),
        a.clipping_pct,
        a.saturacao_media,
        17 * 17 * 17
    ));
    s
}

pub fn demo() -> Grade {
    preset("cinema").unwrap()
}

pub fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// --- JSON mínimo (só o formato do exemplo/POST, sem crates) ---

pub fn extrair_texto(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{chave}\"");
    let i = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[i..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let fim = resto.find('"')?;
    Some(resto[..fim].to_string())
}

pub fn extrair_numero(corpo: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let i = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[i..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || c == '-' || c == '.' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

/// Grade a partir de JSON: preset + ajustes opcionais por cima dele.
pub fn grade_de_json(corpo: &str) -> Result<Grade, String> {
    let nome = extrair_texto(corpo, "preset").unwrap_or_else(|| "neutro".into());
    let mut g = preset(&nome)?;
    if let Some(v) = extrair_numero(corpo, "temperatura") {
        g.temperatura = v.clamp(-100.0, 100.0);
    }
    if let Some(v) = extrair_numero(corpo, "contraste") {
        g.contraste = v.clamp(0.2, 2.5);
    }
    if let Some(v) = extrair_numero(corpo, "saturacao") {
        g.saturacao = v.clamp(0.0, 2.5);
    }
    if let Some(v) = extrair_numero(corpo, "forca_split") {
        g.forca_split = v.clamp(0.0, 0.6);
    }
    Ok(g)
}

pub fn grade_json(grade: &Grade) -> String {
    let a = analisar(grade);
    let elementos: Vec<String> = cena()
        .iter()
        .map(|e| {
            let base = Cor::de_hex(e.cor).unwrap();
            format!(
                "{{\"nome\":\"{}\",\"antes\":\"{}\",\"depois\":\"{}\"}}",
                e.nome,
                base.hex(),
                aplicar(grade, base).hex()
            )
        })
        .collect();
    format!(
        "{{\"preset\":\"{}\",\"temperatura\":{},\"contraste\":{},\"saturacao\":{},\"media_antes\":\"{}\",\"media_depois\":\"{}\",\"clipping_pct\":{:.1},\"saturacao_media\":{:.3},\"elementos\":[{}],\"antes_depois_svg\":{}}}",
        grade.preset,
        grade.temperatura,
        grade.contraste,
        grade.saturacao,
        a.media_antes.hex(),
        a.media_depois.hex(),
        a.clipping_pct,
        a.saturacao_media,
        elementos.join(","),
        json_texto(&antes_depois_svg(grade))
    )
}

pub fn json_texto(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
