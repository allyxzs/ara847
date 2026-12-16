//! UI-objeto do ARA 847: sala de colorista escura — monitor de referência
//! com antes/depois, três trackballs (sombras/meios/luzes) e anéis de
//! lift/gamma/gain. Tudo inline, sem CDN, só em 127.0.0.1:8470.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 8470;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 847 · Color Grading — sala do colorista</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#0b0c0e;color:#e8e2d4;
font-family:"Segoe UI",system-ui,sans-serif;padding:18px}
.sala{max-width:1020px;margin:0 auto}
.placa{display:flex;justify-content:space-between;align-items:baseline;
border-bottom:1px solid #2a2d33;padding-bottom:8px}
.placa h1{margin:0;font-size:24px;letter-spacing:.5px;font-weight:600}
.placa h1 b{color:#ffd27a}.placa span{color:#8a8f98;font-size:13px}
.monitor{margin-top:16px;background:#000;border:10px solid #1c1e22;border-radius:8px;
box-shadow:0 18px 40px #000c,0 0 0 1px #33363d;padding:10px}
.monitor .tela{background:#14161a;border-radius:3px;overflow:hidden}
.monitor svg{display:block;width:100%;height:auto}
.led{display:flex;gap:14px;align-items:center;margin-top:8px;font-size:12px;color:#8a8f98}
.led i{width:8px;height:8px;border-radius:50%;background:#52b06a;display:inline-block;
box-shadow:0 0 8px #52b06a}
.presets{display:flex;gap:8px;flex-wrap:wrap;margin-top:16px}
.presets button{background:#1c1e22;color:#e8e2d4;border:1px solid #3a3f47;border-radius:20px;
padding:8px 16px;font:inherit;cursor:pointer}
.presets button.ativo{background:#ffd27a;color:#14161a;border-color:#ffd27a;font-weight:700}
.mesa{display:grid;grid-template-columns:repeat(3,1fr);gap:18px;margin-top:18px;
background:linear-gradient(180deg,#23262c,#17191d);border:1px solid #33363d;
border-radius:14px;padding:20px 24px}
.roda{text-align:center}
.anel{width:128px;height:128px;margin:0 auto;border-radius:50%;position:relative;
background:conic-gradient(#e05252,#e0a352,#d8e052,#52b06a,#52b8b0,#5277e0,#9a52e0,#e05252);
box-shadow:inset 0 0 0 6px #101215,0 6px 14px #000a}
.bola{position:absolute;inset:22px;border-radius:50%;
background:radial-gradient(circle at 34% 30%,#4a4f58,#23262c 62%,#101215);
box-shadow:inset 0 -8px 16px #000c,0 4px 10px #000a}
.bola::after{content:"";position:absolute;left:50%;top:6px;width:10px;height:10px;
margin-left:-5px;border-radius:50%;background:#ffd27a}
.roda label{display:block;margin-top:10px;font-size:13px;color:#c9c2b2;letter-spacing:2px}
.roda output{color:#ffd27a;font-variant-numeric:tabular-nums}
.roda input[type=range]{width:100%;accent-color:#ffd27a;margin-top:6px}
.leitura{margin-top:16px;background:#14161a;border:1px solid #2a2d33;border-radius:10px;
padding:14px 18px;font-size:14px;line-height:1.65}
.leitura code{color:#ffd27a}
.rodape{margin-top:12px;color:#8a8f98;font-size:13px}
@media(max-width:700px){.mesa{grid-template-columns:1fr}}
</style></head><body>
<div class="sala">
 <div class="placa"><h1>Sala do Colorista · <b>ARA 847</b></h1>
 <span>monitor de referência · 127.0.0.1:8470 · nada sai desta máquina</span></div>
 <div class="monitor"><div class="tela" id="tela">carregando a cena…</div>
  <div class="led"><i></i> sinal travado · antes à esquerda, depois à direita ·
  <span id="resumo"></span></div></div>
 <div class="presets" id="presets"></div>
 <div class="mesa">
  <div class="roda"><div class="anel"><div class="bola" id="bola-temp"></div></div>
   <label>TEMPERATURA</label><input id="temperatura" type="range" min="-100" max="100" value="12">
   <output id="o-temperatura"></output></div>
  <div class="roda"><div class="anel"><div class="bola" id="bola-contraste"></div></div>
   <label>CONTRASTE</label><input id="contraste" type="range" min="50" max="180" value="112">
   <output id="o-contraste"></output></div>
  <div class="roda"><div class="anel"><div class="bola" id="bola-saturacao"></div></div>
   <label>SATURAÇÃO</label><input id="saturacao" type="range" min="0" max="200" value="108">
   <output id="o-saturacao"></output></div>
 </div>
 <div class="leitura" id="leitura">…</div>
 <div class="rodape">A LUT do look sai pela CLI: <code>ara847 lut cinema look.cube</code> ·
 cena completa: <code>ara847 grade exemplo/grade-demo.json --svg antes-depois.svg</code></div>
</div>
<script>
const $=id=>document.getElementById(id);
let preset="cinema";
const PRESETS=["neutro","cinema","noir","vintage","por-do-sol","noite-fria"];
$("presets").innerHTML=PRESETS.map(p=>
 `<button data-p="${p}" class="${p===preset?"ativo":""}">${p}</button>`).join("");
async function atualizar(){
  const corpo={preset,temperatura:+$("temperatura").value,
    contraste:+$("contraste").value/100,saturacao:+$("saturacao").value/100};
  $("o-temperatura").textContent=(corpo.temperatura>0?"+":"")+corpo.temperatura;
  $("o-contraste").textContent=corpo.contraste.toFixed(2);
  $("o-saturacao").textContent=corpo.saturacao.toFixed(2);
  $("bola-temp").style.transform=`rotate(${corpo.temperatura*1.4}deg)`;
  $("bola-contraste").style.transform=`rotate(${(corpo.contraste-1)*160}deg)`;
  $("bola-saturacao").style.transform=`rotate(${(corpo.saturacao-1)*160}deg)`;
  const r=await fetch("/api/grade",{method:"POST",
    headers:{"content-type":"application/json"},body:JSON.stringify(corpo)});
  const d=await r.json();
  $("tela").innerHTML=d.antes_depois_svg;
  $("resumo").textContent=`preset ${d.preset} · média ${d.media_antes} → ${d.media_depois}`;
  $("leitura").innerHTML=`Clipping em <b>${d.clipping_pct}%</b> dos elementos da cena ·
   saturação média <b>${d.saturacao_media}</b> · `+
   d.elementos.map(e=>`${e.nome} <code>${e.antes}</code>→<code>${e.depois}</code>`).join(" · ");
}
$("presets").addEventListener("click",e=>{
  const b=e.target.closest("button"); if(!b)return;
  preset=b.dataset.p;
  document.querySelectorAll("#presets button").forEach(x=>
    x.classList.toggle("ativo",x.dataset.p===preset));
  atualizar();
});
for(const id of ["temperatura","contraste","saturacao"])
  $(id).addEventListener("input",atualizar);
atualizar();
</script></body></html>
"##;

pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!(
                "{{\"ok\":true,\"agente\":\"ara847\",\"nome\":\"Color Grading\",\"porta\":{PORTA},\"versao\":\"1.0.0\"}}"
            ),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::grade_json(&nucleo::demo()),
        ),
        ("POST", "/api/grade") => match nucleo::grade_de_json(corpo) {
            Ok(grade) => (200, "application/json; charset=utf-8", nucleo::grade_json(&grade)),
            Err(e) => (
                400,
                "application/json; charset=utf-8",
                format!("{{\"ok\":false,\"erro\":{}}}", nucleo::json_texto(&e)),
            ),
        },
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"ok\":false,\"erro\":\"rota não encontrada nesta sala de cor\"}".into(),
        ),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 847 — sala do colorista em http://127.0.0.1:{porta} (só nesta máquina; Ctrl+C desliga o monitor)");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = vec![0u8; 65536];
    let mut lidos = 0;
    loop {
        let n = s.read(&mut buf[lidos..])?;
        if n == 0 {
            break;
        }
        lidos += n;
        let texto = String::from_utf8_lossy(&buf[..lidos]).to_string();
        if let Some(fim) = texto.find("\r\n\r\n") {
            let cab = texto[..fim].to_lowercase();
            let tamanho: usize = cab
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            if lidos >= fim + 4 + tamanho {
                break;
            }
        }
        if lidos >= buf.len() {
            break;
        }
    }
    let texto = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("GET");
    let caminho = linha.next().unwrap_or("/");
    let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        _ => "Not Found",
    };
    write!(
        s,
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{resposta}",
        resposta.len()
    )?;
    s.flush()
}
