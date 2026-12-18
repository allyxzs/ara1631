use crate::nucleo::{analyze, demo, escape, to_json, AGENT, PORT, VERB};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Water Quality Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 15% -10%,#38bdf833,transparent),radial-gradient(800px 480px at 95% 0%,#34d3992b,transparent),#070b14;color:#eef2ff}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(28px,4.6vw,48px);margin:4px 0;line-height:1.05}
.slogan{color:#b9c4e4;max-width:640px;margin:0}
.pills{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.pill{border:1px solid #ffffff2e;background:#ffffff12;color:#eef2ff;border-radius:999px;padding:8px 16px;cursor:pointer;font-weight:700}
.pill.on{background:#38bdf8;color:#0a0f1c;border-color:transparent}
.badge{border:1px solid #38bdf888;color:#38bdf8;border-radius:999px;padding:6px 12px;font-size:13px;font-weight:700}
.layout{display:grid;grid-template-columns:1fr 340px;gap:18px;margin-top:22px}
@media(max-width:820px){.layout{grid-template-columns:1fr}}
.glass{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff22;border-radius:34px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px #0008}
.hero{order:2}.hero svg{width:100%;height:auto;display:block}
.big{font-size:clamp(44px,7vw,76px);font-weight:900;line-height:1;background:linear-gradient(90deg,#38bdf8,#34d399);-webkit-background-clip:text;background-clip:text;color:transparent}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px;margin-top:16px}
.card{background:#0d1424cc;border:1px solid #ffffff1f;border-radius:34px;padding:16px}
.card h3{margin:0 0 4px;font-size:18px}.muted{color:#9fb0d8;font-size:13px}
.bar{height:10px;border-radius:99px;background:#ffffff1a;margin:12px 0 8px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#38bdf8,#34d399);border-radius:99px}
.chip{display:inline-block;border-radius:999px;padding:3px 10px;font-size:12px;font-weight:800;background:#38bdf82e;color:#38bdf8}
button.act{background:linear-gradient(90deg,#38bdf8,#34d399);color:#0a0f1c;border:0;border-radius:999px;padding:11px 22px;font-weight:900;cursor:pointer}
textarea{width:100%;min-height:150px;background:#0a1120;color:#dbe7ff;border:1px solid #ffffff2a;border-radius:16px;padding:12px;font-family:ui-monospace,monospace;font-size:13px}
.kpis{display:flex;flex-wrap:wrap;gap:18px;margin-top:10px}.kpi b{font-size:24px;display:block}
footer{color:#93a5cf;font-size:13px;margin-top:22px}
</style></head><body><div class="wrap">
<header><div><span class="badge">ARA 1631 · 127.0.0.1:16310</span><h1 data-i18n="title"></h1><p class="slogan" data-i18n="slogan"></p></div>
<div class="pills"><span class="muted" data-i18n="lang"></span>
<button class="pill" data-lang="en">EN</button><button class="pill" data-lang="pt">PT</button><button class="pill" data-lang="es">ES</button></div></header>
<div class="layout">
<section class="glass hero"><svg viewBox="0 0 320 320" role="img" aria-label="sample vial rack"><rect x="42" y="70" width="38" height="215" rx="14" fill="rgba(255,255,255,0.05)" stroke="#34d399" stroke-width="3"/><rect x="47" y="135" width="28" height="144" rx="10" fill="#38bdf8" opacity="0.55"/><rect x="50" y="48" width="22" height="24" rx="5" fill="#34d399"/><rect x="98" y="70" width="38" height="215" rx="14" fill="rgba(255,255,255,0.05)" stroke="#34d399" stroke-width="3"/><rect x="103" y="80" width="28" height="199" rx="10" fill="#38bdf8" opacity="0.65"/><rect x="106" y="48" width="22" height="24" rx="5" fill="#34d399"/><rect x="154" y="70" width="38" height="215" rx="14" fill="rgba(255,255,255,0.05)" stroke="#34d399" stroke-width="3"/><rect x="159" y="190" width="28" height="89" rx="10" fill="#38bdf8" opacity="0.75"/><rect x="162" y="48" width="22" height="24" rx="5" fill="#34d399"/><rect x="210" y="70" width="38" height="215" rx="14" fill="rgba(255,255,255,0.05)" stroke="#34d399" stroke-width="3"/><rect x="215" y="110" width="28" height="169" rx="10" fill="#38bdf8" opacity="0.8500000000000001"/><rect x="218" y="48" width="22" height="24" rx="5" fill="#34d399"/><rect x="266" y="70" width="38" height="215" rx="14" fill="rgba(255,255,255,0.05)" stroke="#34d399" stroke-width="3"/><rect x="271" y="155" width="28" height="124" rx="10" fill="#38bdf8" opacity="0.9500000000000001"/><rect x="274" y="48" width="22" height="24" rx="5" fill="#34d399"/></svg><div class="muted" data-i18n="score_label"></div><div class="big" id="avg">–</div>
<div class="kpis"><div class="kpi"><span class="muted" data-i18n="items"></span><b id="kcount">–</b></div>
<div class="kpi"><span class="muted" data-i18n="top"></span><b id="ktop">–</b></div>
<div class="kpi"><span class="muted" data-i18n="lowest"></span><b id="klow">–</b></div></div></section>
<section class="glass"><div style="display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between">
<h2 data-i18n="results" style="margin:0"></h2><span class="muted" id="health"></span></div>
<div class="cards" id="cards"></div>
<h3 data-i18n="input"></h3><textarea id="inp" aria-label="JSON"></textarea>
<p><button class="act" id="analyze" data-i18n="analyze"></button> <button class="pill" id="demo" data-i18n="demo"></button></p>
<pre id="out" class="muted" style="white-space:pre-wrap"></pre></section>
</div><footer data-i18n="disclaimer"></footer></div>
<script>
const I18N=/*I18N_START*/{"en": {"demo": "Load demo", "analyze": "Analyze", "items": "Entries", "average": "Average", "top": "Top", "lowest": "Lowest", "total": "Total", "score": "Score", "group": "Group", "input": "Input JSON (editable)", "results": "Results", "health": "Local API healthy", "lang": "Language", "entries": "entries", "groups": "groups", "title": "Water Quality Lab", "slogan": "pH, turbidity and oxygen — sample vials scored against safe ranges.", "disclaimer": "Educational notebook — the index is a heuristic and never certifies water as safe to drink; use official testing.", "score_label": "Quality index", "class_high": "clear", "class_mid": "watch", "class_low": "murky", "f1": "pH", "f2": "Turbidity NTU", "f3": "Dissolved oxygen mg/L"}, "pt": {"demo": "Carregar demo", "analyze": "Analisar", "items": "Registros", "average": "Média", "top": "Maior", "lowest": "Menor", "total": "Total", "score": "Índice", "group": "Grupo", "input": "JSON de entrada (editável)", "results": "Resultados", "health": "API local ativa", "lang": "Idioma", "entries": "registros", "groups": "grupos", "title": "Laboratório de Qualidade da Água", "slogan": "pH, turbidez e oxigênio — frascos de amostra pontuados frente a faixas seguras.", "disclaimer": "Caderno educativo — o índice é uma heurística e nunca certifica água como potável; use análise oficial.", "score_label": "Índice de qualidade", "class_high": "limpa", "class_mid": "observar", "class_low": "turva", "f1": "pH", "f2": "Turbidez NTU", "f3": "Oxigênio dissolvido mg/L"}, "es": {"demo": "Cargar demo", "analyze": "Analizar", "items": "Registros", "average": "Promedio", "top": "Mayor", "lowest": "Menor", "total": "Total", "score": "Índice", "group": "Grupo", "input": "JSON de entrada (editable)", "results": "Resultados", "health": "API local activa", "lang": "Idioma", "entries": "registros", "groups": "grupos", "title": "Laboratorio de Calidad del Agua", "slogan": "pH, turbidez y oxígeno — viales de muestra puntuados frente a rangos seguros.", "disclaimer": "Cuaderno educativo — el índice es una heurística y nunca certifica el agua como potable; usa análisis oficial.", "score_label": "Índice de calidad", "class_high": "clara", "class_mid": "vigilar", "class_low": "turbia", "f1": "pH", "f2": "Turbidez NTU", "f3": "Oxígeno disuelto mg/L"}}/*I18N_END*/;
const KEY="ara1631-lang";let lang=localStorage.getItem(KEY)||"en";if(!I18N[lang])lang="en";
let last=null;
function t(k){return I18N[lang][k]||k}
function applyLang(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>{e.textContent=t(e.dataset.i18n)});
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(last)render(last);}
function fmt(v){return (Math.round(v*100)/100).toString()}
function render(d){last=d;const s=d.summary;
 document.getElementById("avg").textContent=fmt(s.average);
 document.getElementById("kcount").textContent=s.count;
 document.getElementById("ktop").textContent=s.top;
 document.getElementById("klow").textContent=s.lowest;
 const max=Math.max.apply(null,d.items.map(i=>Math.abs(i.score)))||1;
 document.getElementById("cards").innerHTML=d.items.map(i=>{
  const cls=i.class_index===0?t("class_high"):i.class_index===1?t("class_mid"):t("class_low");
  const fields=i.values.map((v,j)=>"<div class=muted>"+t("f"+(j+1))+": <b>"+fmt(v)+"</b></div>").join("");
  return "<article class=card><h3>"+i.name+"</h3><div class=muted>"+t("group")+": "+i.group+"</div>"+fields+
   "<div class=bar><i style='width:"+Math.max(4,Math.abs(i.score)/max*100)+"%'></i></div>"+
   "<div><b>"+fmt(i.score)+"</b> <span class=muted>"+t("score_label")+"</span> <span class=chip>"+cls+"</span></div></article>"}).join("");
 document.getElementById("out").textContent=t("average")+": "+fmt(s.average)+" · "+t("top")+": "+s.top+" ("+fmt(s.top_score)+") · "+t("lowest")+": "+s.lowest+" ("+fmt(s.lowest_score)+") · "+s.count+" "+t("entries")+" · "+s.groups+" "+t("groups");}
async function loadDemo(){const r=await fetch("/api/demo");const d=await r.json();
 document.getElementById("inp").value=JSON.stringify(d.input,null,2);render(d);}
document.getElementById("demo").onclick=loadDemo;
document.getElementById("analyze").onclick=async()=>{try{
 const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("inp").value});
 const d=await r.json();if(d.error){document.getElementById("out").textContent=d.error;return}render(d);
}catch(e){document.getElementById("out").textContent=String(e)}};
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem(KEY,lang);applyLang()});
fetch("/api/health").then(r=>r.json()).then(h=>{document.getElementById("health").textContent=t("health")+" · "+h.agente+":"+h.porta});
applyLang();loadDemo();
</script></body></html>
"##;

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE_HTML.to_string()),
        ("GET", "/api/health") => (200, "application/json", format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENT, PORT)),
        ("GET", "/api/demo") => (200, "application/json", to_json(&demo())),
        ("POST", p) if p == format!("/api/{}", VERB) || p == "/api/analyze" => match analyze(body) {
            Ok(res) => (200, "application/json", to_json(&res)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", escape(&e))),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1631 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = vec![0u8; 65536];
            let read = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..read]).to_string();
            let mut parts = req.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or("");
            let body = parts.next().unwrap_or("");
            let mut line = head.lines().next().unwrap_or("").split_whitespace();
            let method = line.next().unwrap_or("GET");
            let path = line.next().unwrap_or("/");
            let (status, ctype, payload) = handle(method, path, body);
            let reason = if status == 200 { "OK" } else if status == 400 { "Bad Request" } else { "Not Found" };
            let resp = format!("HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                status, reason, ctype, payload.len(), payload);
            let _ = s.write_all(resp.as_bytes());
        }
    }
    Ok(())
}
