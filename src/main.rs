//! CLI do ARA 847 — Color Grading.

use ara847::{grafico, nucleo, web};
use std::process::ExitCode;

fn uso() {
    eprintln!(
        "ARA 847 · Color Grading — cores de cinema, local e privado\n\n\
         uso:\n  ara847 demo\n  ara847 grade <arquivo.json> [--svg saida.svg]\n  \
         ara847 lut <preset> [saida.cube]\n  ara847 grafico [saida.svg]\n  \
         ara847 serve [--porta N]\n  ara847 --version\n\npresets: {}",
        nucleo::PRESETS.join(", ")
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--version" | "-V" => {
            println!("ara847 1.0.0");
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", nucleo::relatorio(&nucleo::demo()));
            ExitCode::SUCCESS
        }
        "grade" => {
            let Some(arquivo) = args.get(1) else {
                uso();
                return ExitCode::FAILURE;
            };
            let texto = match std::fs::read_to_string(arquivo) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("não consegui ler {arquivo}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match nucleo::grade_de_json(&texto) {
                Ok(grade) => {
                    print!("{}", nucleo::relatorio(&grade));
                    if let Some(i) = args.iter().position(|a| a == "--svg") {
                        if let Some(saida) = args.get(i + 1) {
                            if let Err(e) =
                                std::fs::write(saida, nucleo::antes_depois_svg(&grade))
                            {
                                eprintln!("não consegui escrever {saida}: {e}");
                                return ExitCode::FAILURE;
                            }
                            println!("antes/depois gravado em {saida}");
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "lut" => {
            let nome = args.get(1).map(|s| s.as_str()).unwrap_or("cinema");
            match nucleo::preset(nome) {
                Ok(grade) => {
                    let cube = nucleo::lut_cube(&grade, 17);
                    match args.get(2) {
                        Some(saida) => match std::fs::write(saida, &cube) {
                            Ok(()) => {
                                println!("LUT {nome} (17³) gravada em {saida}");
                                ExitCode::SUCCESS
                            }
                            Err(e) => {
                                eprintln!("não consegui escrever {saida}: {e}");
                                ExitCode::FAILURE
                            }
                        },
                        None => {
                            print!("{cube}");
                            ExitCode::SUCCESS
                        }
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let svg = grafico::grafico_svg();
            match args.get(1) {
                Some(saida) => match std::fs::write(saida, &svg) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("não consegui escrever {saida}: {e}");
                        ExitCode::FAILURE
                    }
                },
                None => {
                    print!("{svg}");
                    ExitCode::SUCCESS
                }
            }
        }
        "serve" => {
            let porta = args
                .iter()
                .position(|a| a == "--porta")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse().ok())
                .unwrap_or(web::PORTA);
            match web::servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("servidor não subiu na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            uso();
            ExitCode::FAILURE
        }
    }
}
