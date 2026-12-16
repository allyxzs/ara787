//! Servidor local 127.0.0.1:7870 e a página-objeto: rio com cachoeira,
//! comportas e boias de eventos descendo a correnteza.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{eventos_demo, simulacao_demo};
use crate::json::{ler_pedido, simulacao_json};
use crate::nucleo::{formatar_evento, heartbeat, simular, Evento};

pub const PORTA_PADRAO: u16 = 7870;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";
const SSE: &str = "text/event-stream; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 787 · SSE & Streams — rio em http://127.0.0.1:{porta}/ (Ctrl+C para fechar)");
    for fluxo in listener.incoming() {
        if let Ok(mut s) = fluxo {
            let _ = atender(&mut s);
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cab: Option<usize> = None;
    let mut tam_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 || dados.len() > 1_048_576 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if fim_cab.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cab = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tam_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cab {
            if dados.len() >= fim + tam_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = texto.find("\r\n\r\n").map(|p| &texto[p + 4..]).unwrap_or("");
    // Last-Event-ID real, como o EventSource manda na reconexão
    let ultimo_id = texto
        .lines()
        .find_map(|l| {
            l.to_lowercase()
                .strip_prefix("last-event-id:")
                .and_then(|v| v.trim().parse::<u64>().ok())
        })
        .unwrap_or(0);
    let (status, tipo, resposta) = rotear_com_ultimo(metodo, caminho, corpo, ultimo_id);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let extra = if tipo == SSE { "Cache-Control: no-cache\r\n" } else { "" };
    let cab = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cab.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    rotear_com_ultimo(metodo, caminho, corpo, 0)
}

pub fn rotear_com_ultimo(
    metodo: &str,
    caminho: &str,
    corpo: &str,
    ultimo_id: u64,
) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!("{{\"ok\":true,\"agente\":\"ara787\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => (200, JSON, simulacao_json(&simulacao_demo())),
        ("GET", "/api/stream") => {
            // fluxo SSE de verdade (finito, demo): replay a partir do Last-Event-ID
            let s = simular(&eventos_demo(), 8, ultimo_id);
            let mut fio = String::from(heartbeat());
            for (i, e) in s.replay.eventos.iter().enumerate() {
                fio.push_str(&formatar_evento(e, if i == 0 { Some(3000) } else { None }));
            }
            if s.replay.eventos.is_empty() {
                let e = Evento { id: s.total_publicados, tipo: "resumo.dia".into(), dados: "{\"em_dia\":true}".into() };
                fio.push_str(&formatar_evento(&e, Some(3000)));
            }
            (200, SSE, fio)
        }
        ("POST", "/api/simular") => {
            let (eventos, capacidade, ultimo) = ler_pedido(corpo);
            if eventos.is_empty() {
                return (400, JSON, "{\"erro\":\"envie {\\\"eventos\\\":[{\\\"tipo\\\":\\\"pedido.criado\\\",\\\"dados\\\":\\\"{}\\\"}],\\\"capacidade\\\":8,\\\"ultimo_id\\\":5}\"}".into());
            }
            (200, JSON, simulacao_json(&simular(&eventos, capacidade, ultimo)))
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/stream")
        | (_, "/api/simular") => {
            (405, JSON, "{\"erro\":\"método não permitido nesta rota\"}".into())
        }
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 787 · SSE &amp; Streams — o rio de eventos</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;font-family:Georgia,serif;color:#173f35;background:#dff0e4}
  .cena{position:relative;height:400px;overflow:hidden;background:linear-gradient(#bfe3d8 0 120px,#7fc4ae 120px 210px,#2e8f86 210px)}
  .queda{position:absolute;left:46%;top:96px;width:150px;height:230px;background:repeating-linear-gradient(90deg,#eafaf2 0 10px,#bfe9dd 10px 20px);clip-path:polygon(12% 0,88% 0,100% 100%,0 100%);opacity:.92}
  .espuma{position:absolute;left:43%;top:310px;width:230px;height:44px;border-radius:50%;background:radial-gradient(ellipse,#ffffff 0 35%,rgba(255,255,255,.25) 70%,transparent)}
  .margem{position:absolute;top:0;height:400px;width:34%;background:repeating-linear-gradient(160deg,#3d7a4e 0 26px,#356b44 26px 52px)}
  .margem.esq{left:0;clip-path:polygon(0 0,100% 0,72% 100%,0 100%)}
  .margem.dir{right:0;clip-path:polygon(0 0,100% 0,100% 100%,28% 100%)}
  .comporta{position:absolute;left:44.5%;top:66px;width:180px;height:34px;background:repeating-linear-gradient(90deg,#8a5a33 0 22px,#75502c 22px 24px);border:3px solid #5d3f22;border-radius:4px;box-shadow:0 4px 8px rgba(0,0,0,.3)}
  .comporta::before,.comporta::after{content:"";position:absolute;top:-26px;width:10px;height:26px;background:#5d3f22}
  .comporta::before{left:18px}.comporta::after{right:18px}
  .letreiro{position:absolute;left:30px;top:26px;max-width:430px;background:#fff7e8;border:3px solid #5d3f22;border-radius:6px;padding:16px 20px;box-shadow:0 6px 14px rgba(23,63,53,.3);transform:rotate(-1.2deg)}
  .letreiro h1{margin:0;font-size:29px}.letreiro small{display:block;font-size:13px;letter-spacing:.24em;color:#1b7f79}
  .letreiro p{margin:8px 0 0;font-style:italic}
  .placa-rio{position:absolute;right:34px;bottom:26px;background:#173f35;color:#fff7e8;padding:10px 16px;border-radius:6px;font-family:ui-monospace,monospace;font-size:14px;transform:rotate(1.4deg)}
  main{max-width:960px;margin:0 auto;padding:28px 22px 56px}
  .rio{position:relative;background:linear-gradient(#37a394,#1b7f79);border-radius:14px;padding:22px;min-height:150px;overflow:hidden}
  .rio::before{content:"";position:absolute;inset:0;background:repeating-linear-gradient(100deg,transparent 0 46px,rgba(255,255,255,.13) 46px 50px)}
  .boias{position:relative;display:flex;flex-wrap:wrap;gap:16px}
  .boia{width:118px;text-align:center;color:#173f35}
  .boia i{display:flex;align-items:center;justify-content:center;width:58px;height:58px;margin:0 auto;border-radius:50%;background:radial-gradient(circle at 35% 30%,#ffb59d,#e4572e 62%);border:5px solid #fff7e8;font-style:normal;font-weight:bold;color:#fff7e8;font-family:ui-monospace,monospace;box-shadow:0 6px 10px rgba(0,0,0,.28)}
  .boia span{display:block;margin-top:6px;font-size:12.5px;font-family:ui-monospace,monospace;background:rgba(255,247,232,.92);border-radius:4px;padding:2px 4px;word-break:break-all}
  .veredito{font-size:18px;font-style:italic;background:#fff7e8;border-left:6px solid #e4572e;padding:12px 16px;border-radius:0 8px 8px 0}
  pre{background:#10251f;color:#bfe9dd;padding:16px;border-radius:8px;overflow:auto;font-size:13px}
  .painel{background:#fff7e8;border:2px solid #c9b48a;border-radius:10px;padding:18px}
  textarea{width:100%;height:150px;font-family:ui-monospace,monospace;font-size:13px;padding:12px;border:2px solid #c9b48a;border-radius:6px;background:#fffdf6}
  button{font-family:inherit;font-size:16px;cursor:pointer;background:#e4572e;color:#fff7e8;border:2px solid #9c3a1c;border-radius:6px;padding:10px 20px;margin-top:12px}
  label{font-size:14px;margin-right:14px} input{width:70px;padding:6px;font-size:15px}
  footer{text-align:center;font-style:italic;padding:0 20px 32px}
</style>
</head>
<body>
<section class="cena" aria-label="Rio com cachoeira, comporta de madeira e boias de eventos">
  <div class="margem esq"></div><div class="margem dir"></div>
  <div class="queda"></div><div class="espuma"></div><div class="comporta"></div>
  <div class="letreiro"><h1><small>ARA 787</small>SSE &amp; Streams</h1>
  <p>Cada evento é uma boia descendo o rio. Se o cliente cai da margem, ele volta dizendo o último id que viu — e só recebe as boias que faltam.</p></div>
  <div class="placa-rio">Last-Event-ID: <b id="ultimo">5</b> · buffer 8 · retry 3s</div>
</section>
<main>
  <h2>Boias do replay (demo)</h2>
  <p class="veredito" id="veredito">abrindo a comporta…</p>
  <div class="rio"><div class="boias" id="boias"></div></div>
  <h2>O fio text/event-stream</h2>
  <pre id="fio">…</pre>
  <h2>Abra a sua comporta</h2>
  <div class="painel">
    <label for="json">Eventos (JSON)</label>
    <textarea id="json" spellcheck="false">{"eventos":[{"tipo":"pedido.criado","dados":"{\"pedido\":201}"},{"tipo":"pedido.pago","dados":"{\"pedido\":201}"},{"tipo":"pedido.enviado","dados":"{\"pedido\":201}"}],"capacidade":8,"ultimo_id":1}</textarea>
    <button id="simular" type="button">Soltar as boias</button>
    <span id="aviso" role="status"></span>
  </div>
  <p>Fluxo de verdade: <code>GET /api/stream</code> devolve <code>text/event-stream</code> (mande o cabeçalho <code>Last-Event-ID</code> na reconexão).</p>
</main>
<footer>ARA 787 roda só em 127.0.0.1:7870 — nenhum evento sai da sua máquina.</footer>
<script>
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
function render(s){
  $('veredito').textContent=s.veredito;
  $('ultimo').textContent=s.ultimo_visto;
  $('boias').innerHTML=s.eventos.map(e=>'<div class="boia"><i>'+e.id+'</i><span>'+esc(e.tipo)+'</span></div>').join('')||'<p style="color:#fff7e8">nenhuma boia — cliente em dia</p>';
  $('fio').textContent=s.fio;
}
fetch('/api/demo').then(r=>r.json()).then(render).catch(()=>{$('veredito').textContent='API local fora do ar.'});
$('simular').addEventListener('click',()=>{
  let corpo; try{corpo=JSON.parse($('json').value)}catch(e){$('aviso').textContent='JSON inválido';return}
  fetch('/api/simular',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(corpo)})
    .then(r=>r.json()).then(s=>{if(s.erro){$('aviso').textContent=s.erro;return}$('aviso').textContent='replay com '+s.eventos.length+' boia(s).';render(s);window.scrollTo({top:380,behavior:'smooth'})});
});
</script>
</body>
</html>
"##;
