use ara847::{grafico, nucleo, web};
use nucleo::{aplicar, preset, Cor, Grade};

#[test]
fn hex_ida_e_volta() {
    let c = Cor::de_hex("#7fb2d9").unwrap();
    assert_eq!(c.hex(), "#7fb2d9");
    assert!(Cor::de_hex("azul").is_none());
    assert!(Cor::de_hex("#12345").is_none());
}

#[test]
fn grade_neutra_nao_mexe() {
    let g = Grade::neutra();
    for e in nucleo::cena() {
        let base = Cor::de_hex(e.cor).unwrap();
        assert_eq!(aplicar(&g, base).hex(), base.hex(), "{}", e.nome);
    }
}

#[test]
fn presets_existem_e_desconhecido_falha() {
    for nome in nucleo::PRESETS {
        assert!(preset(nome).is_ok(), "{nome}");
    }
    assert!(preset("sépia").is_err());
}

#[test]
fn cinema_esfria_sombra_e_esquenta_luz() {
    let g = preset("cinema").unwrap();
    let sombra = aplicar(&g, Cor::de_hex("#2b2f36").unwrap());
    assert!(sombra.b > sombra.r, "sombra devia puxar pro teal: {}", sombra.hex());
    let sol = aplicar(&g, Cor::de_hex("#f6d365").unwrap());
    assert!(sol.r >= sol.b, "luz devia ficar quente: {}", sol.hex());
}

#[test]
fn noir_vira_preto_e_branco() {
    let g = preset("noir").unwrap();
    for e in nucleo::cena() {
        let c = aplicar(&g, Cor::de_hex(e.cor).unwrap());
        assert!((c.r - c.g).abs() < 0.01 && (c.g - c.b).abs() < 0.01, "{}", e.nome);
    }
}

#[test]
fn temperatura_empurra_canais() {
    let mut quente = Grade::neutra();
    quente.temperatura = 80.0;
    let mut fria = Grade::neutra();
    fria.temperatura = -80.0;
    let base = Cor::new(0.5, 0.5, 0.5);
    assert!(aplicar(&quente, base).r > aplicar(&fria, base).r);
    assert!(aplicar(&quente, base).b < aplicar(&fria, base).b);
}

#[test]
fn lut_cube_formato_e_tamanho() {
    let cube = nucleo::lut_cube(&preset("cinema").unwrap(), 17);
    assert!(cube.contains("LUT_3D_SIZE 17"));
    let linhas: Vec<&str> = cube.lines().filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit())).collect();
    assert_eq!(linhas.len(), 17 * 17 * 17);
    // primeira entrada = preto gradeado, última = branco gradeado
    assert!(linhas[0].starts_with("0."));
    let ultima: Vec<f64> = linhas[linhas.len() - 1]
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    assert!(ultima.iter().all(|v| *v > 0.8 && *v <= 1.0));
}

#[test]
fn cena_e_antes_depois_deterministicos() {
    let g = nucleo::demo();
    assert_eq!(nucleo::antes_depois_svg(&g), nucleo::antes_depois_svg(&g));
    let svg = nucleo::antes_depois_svg(&g);
    assert!(svg.contains("antes (neutro)"));
    assert!(svg.contains("depois (cinema)"));
    assert_eq!(nucleo::cena().len(), 13);
}

#[test]
fn analise_e_demo_fixos() {
    let a = nucleo::analisar(&nucleo::demo());
    assert!(a.clipping_pct >= 0.0 && a.clipping_pct <= 100.0);
    assert!(a.saturacao_media > 0.0);
    let rel = nucleo::relatorio(&nucleo::demo());
    assert!(rel.contains("preset cinema"));
    assert!(rel.contains("4913 entradas"));
}

#[test]
fn grade_de_json_com_ajustes() {
    let g = nucleo::grade_de_json(
        r#"{"preset":"vintage","temperatura":40,"contraste":0.9,"saturacao":0.7}"#,
    )
    .unwrap();
    assert_eq!(g.preset, "vintage");
    assert_eq!(g.temperatura, 40.0);
    assert_eq!(g.contraste, 0.9);
    assert!(nucleo::grade_de_json(r#"{"preset":"x"}"#).is_err());
    // clamp de valores absurdos
    let g2 = nucleo::grade_de_json(r#"{"temperatura":9999}"#).unwrap();
    assert_eq!(g2.temperatura, 100.0);
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().contains("preset cinema"));
}

#[test]
fn servidor_rotas() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"agente\":\"ara847\""));
    assert!(corpo.contains("\"porta\":8470"));

    let (status, _, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"preset\":\"cinema\""));
    assert!(corpo.contains("antes_depois_svg"));

    let (status, _, corpo) = web::tratar("POST", "/api/grade", r#"{"preset":"noir"}"#);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"preset\":\"noir\""));

    let (status, _, _) = web::tratar("POST", "/api/grade", r#"{"preset":"x"}"#);
    assert_eq!(status, 400);

    let (status, tipo, corpo) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Sala do Colorista"));
    assert!(corpo.contains("trackball") || corpo.contains("bola"));

    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
