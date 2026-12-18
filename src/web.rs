
// Local server (std TcpListener) + trilingual page. Binds 127.0.0.1 only.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::{json, nucleo};
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1515 — Debt Negotiation Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#a3e63533,transparent),radial-gradient(800px 500px at 112% 112%,#a3e63522,transparent),#0a0f14;color:#eef6f2}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7e1;font-weight:700;cursor:pointer}
.pill button.on{background:#a3e635;color:#0a1408}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 6px;line-height:1.05}.sub{color:#b9cdc4;max-width:760px;line-height:1.55;font-size:18px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(320px,100%),1fr));gap:16px;margin-top:18px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);min-width:0}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(150px,100%),1fr));gap:12px}
.stat{background:rgba(255,255,255,.06);border:1px solid #a3e63555;border-radius:20px;padding:16px;min-width:0}
.stat span{display:block;color:#a9bfb4;font-size:13px;overflow-wrap:anywhere}.stat b{font-size:clamp(24px,4vw,38px);display:block;margin-top:6px;color:#a3e635;overflow-wrap:anywhere}
.hero strong{font-size:clamp(34px,6vw,58px);color:#a3e635}
.scale{position:relative;min-height:190px}.beam{position:absolute;left:12%;right:12%;top:44px;height:8px;border-radius:99px;background:#a3e635;transform:rotate(-4deg)}.post{position:absolute;left:calc(50% - 5px);top:44px;width:10px;height:110px;background:rgba(255,255,255,.35);border-radius:99px}.pan{position:absolute;top:96px;width:120px;height:34px;border:4px solid #a3e635;border-top:0;border-radius:0 0 90px 90px}.pan.left{left:6%}.pan.right{right:6%;top:78px}.scale strong{position:absolute;left:0;right:0;bottom:2px;text-align:center}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.055);margin-top:10px;border:1px solid rgba(255,255,255,.08)}
.row small{color:#a9bfb4;flex:1 1 220px;overflow-wrap:anywhere}.row b{color:#a3e635;overflow-wrap:anywhere}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#0c141a;color:#eef6f2;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#a3e635,#a3e635bb);color:#0a1408;cursor:pointer;margin-top:12px;font-size:16px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0c141a;border-radius:16px;padding:16px;font-size:12.5px;max-height:420px;overflow:auto}
.note{color:#a9bfb4;font-size:14px;line-height:1.6;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 12px">ARA 1515</strong><span style="padding:8px 6px" data-i18n="localOnly"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid"><section class="card"><h2 data-i18n="hero"></h2><div class="hero scale"><div class="beam"></div><div class="pan left"></div><div class="pan right"></div><div class="post"></div><strong id="headline">–</strong></div></section>
<section class="card"><div class="stats">
<div class="stat"><span data-i18n="stat1"></span><b id="s1">–</b></div>
<div class="stat"><span data-i18n="stat2"></span><b id="s2">–</b></div>
<div class="stat"><span data-i18n="stat3"></span><b id="s3">–</b></div>
<div class="stat"><span data-i18n="stat4"></span><b id="s4">–</b></div>
</div></section></div>
<section class="card" style="margin-top:16px"><h2 data-i18n="rowsTitle"></h2><div id="rows"></div></section>
<section class="card" style="margin-top:16px"><h2 data-i18n="tryTitle"></h2><p class="note" data-i18n="tryHint"></p>
<textarea id="input" aria-label="JSON"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p>
<h3 data-i18n="resultTitle"></h3><pre id="out"></pre></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{"title": "Debt Negotiation Planner", "subtitle": "Weigh a lump-sum offer against installments before you sit at the table.", "hero": "Negotiation table", "stat1": "Total debt", "stat2": "Weighted rate / mo", "stat3": "Monthly budget", "stat4": "Best saving", "rowsTitle": "Proposals on the scale", "tryTitle": "Try it with your data", "tryHint": "Paste JSON with monthly_budget, lump_discount_pct and debts (name, balance, monthly_rate_pct, min_payment).", "run": "Simulate proposals", "ok": "Updated locally.", "err": "Invalid JSON or values — check the example shape.", "resultTitle": "Full result (JSON)", "limits": "Educational planning only — not financial or legal advice and not a negotiation service. Discounts, rates and acceptance depend entirely on each creditor; confirm any agreement in writing, check the total cost and your consumer rights, and seek a qualified professional or consumer-protection body before signing.", "localOnly": "Local only · 127.0.0.1 · no cloud, no telemetry"},
pt:{"title": "Planejador de Negociação de Dívidas", "subtitle": "Pese uma proposta à vista contra parcelas antes de sentar à mesa.", "hero": "Mesa de negociação", "stat1": "Dívida total", "stat2": "Taxa média / mês", "stat3": "Orçamento mensal", "stat4": "Maior economia", "rowsTitle": "Propostas na balança", "tryTitle": "Teste com seus dados", "tryHint": "Cole JSON com monthly_budget, lump_discount_pct e debts (name, balance, monthly_rate_pct, min_payment).", "run": "Simular propostas", "ok": "Atualizado localmente.", "err": "JSON ou valores inválidos — confira o formato do exemplo.", "resultTitle": "Resultado completo (JSON)", "limits": "Apenas planejamento educacional — não é aconselhamento financeiro nem jurídico e não é um serviço de negociação. Descontos, taxas e aceitação dependem de cada credor; confirme qualquer acordo por escrito, confira o custo total e seus direitos de consumidor e procure um profissional qualificado ou órgão de defesa do consumidor antes de assinar.", "localOnly": "Só local · 127.0.0.1 · sem nuvem, sem telemetria"},
es:{"title": "Planificador de Negociación de Deudas", "subtitle": "Pesa una oferta al contado frente a cuotas antes de sentarte a la mesa.", "hero": "Mesa de negociación", "stat1": "Deuda total", "stat2": "Tasa media / mes", "stat3": "Presupuesto mensual", "stat4": "Mayor ahorro", "rowsTitle": "Propuestas en la balanza", "tryTitle": "Pruébalo con tus datos", "tryHint": "Pega JSON con monthly_budget, lump_discount_pct y debts (name, balance, monthly_rate_pct, min_payment).", "run": "Simular propuestas", "ok": "Actualizado localmente.", "err": "JSON o valores no válidos: revisa el formato del ejemplo.", "resultTitle": "Resultado completo (JSON)", "limits": "Solo planificación educativa: no es asesoramiento financiero ni legal ni un servicio de negociación. Descuentos, tasas y aceptación dependen de cada acreedor; confirma todo acuerdo por escrito, revisa el costo total y tus derechos de consumidor y busca un profesional calificado o un organismo de defensa del consumidor antes de firmar.", "localOnly": "Solo local · 127.0.0.1 · sin nube ni telemetría"},
};
const EXAMPLE={"monthly_budget": 900, "lump_discount_pct": 40, "debts": [{"name": "Card A", "balance": 4200, "monthly_rate_pct": 8.5, "min_payment": 210}, {"name": "Store credit", "balance": 1800, "monthly_rate_pct": 3.2, "min_payment": 90}, {"name": "Loan B", "balance": 6000, "monthly_rate_pct": 1.9, "min_payment": 260}]};
let lang=localStorage.getItem("ara1515-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function render(){ if(!data)return;
 document.getElementById("headline").textContent=data.headline;
 data.stats.forEach(function(s,i){document.getElementById("s"+(i+1)).textContent=s.value;});
 document.getElementById("rows").innerHTML=data.rows.map(function(r){
   return '<div class="row"><strong>'+esc(r.title)+'</strong><small>'+esc(r.detail)+'</small><b>'+esc(r.value)+'</b></div>';}).join("");
 document.getElementById("out").textContent=JSON.stringify(data,null,2);
 var arc=document.getElementById("arc"); if(arc&&data.score){arc.style.strokeDashoffset=String(408*(1-(data.score-300)/700));}
}
function apply(){document.documentElement.lang=(lang==="pt"?"pt-BR":lang);
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n];});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 render();}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1515-lang",lang);apply();};});
document.getElementById("run").onclick=async function(){try{
 var r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw new Error("bad"); data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;
}catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify(EXAMPLE,null,2);
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
apply();
</script></body></html>
"#;
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 15150))?;
    println!("ARA 1515 at http://127.0.0.1:15150");
    for stream in listener.incoming() {
        if let Ok(mut st) = stream { let _ = handle(&mut st); }
    }
    Ok(())
}
fn handle(st: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_length = 0usize;
    loop {
        let n = st.read(&mut chunk)?; if n == 0 { break; }
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none() {
            if let Some(pos) = find(&buf, b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() { if let Some(v) = line.strip_prefix("content-length:") { content_length = v.trim().parse().unwrap_or(0); } }
            }
        }
        if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
        if buf.len() > 1_000_000 { break; }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("/");
    let (status, ctype, payload): (&str, &str, String) = match (method, path) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => ("200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1515\",\"porta\":15150}".into()),
        ("GET", "/api/demo") => ("200 OK", "application/json", nucleo::demo().to_json()),
        ("POST", "/api/plan") => match json::parse(body).and_then(|v| nucleo::analyze(&v)) {
            Ok(v) => ("200 OK", "application/json", v.to_json()),
            Err(e) => ("400 Bad Request", "application/json", json::obj(vec![("error", json::s(&e))]).to_json()),
        },
        _ => ("404 Not Found", "application/json", "{\"error\":\"not found\"}".into()),
    };
    write!(st, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", status, ctype, payload.len(), payload)
}
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> { hay.windows(needle.len()).position(|w| w == needle) }
