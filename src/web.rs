//! Trilingual page (EN default, PT/ES, localStorage).
pub const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Inventory Consultant</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,rgba(224,138,76,.20),transparent),radial-gradient(700px 420px at -10% 110%,rgba(184,115,51,.12),transparent),#160d07;color:#f4f6fb;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:28px 20px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.pill{display:inline-block;padding:6px 14px;border:1px solid #e08a4c;border-radius:999px;color:#e08a4c;font-weight:700;letter-spacing:.08em;font-size:12px;background:rgba(255,255,255,.04)}
h1{font-size:clamp(28px,4.5vw,46px);margin:12px 0 6px;line-height:1.05}
.sub{color:#b9c2d4;max-width:680px;margin:0;font-size:16px;line-height:1.5}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:999px;padding:5px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#cbd5e1;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:linear-gradient(135deg,#e08a4c,#b87333);color:#10131c}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px;margin:26px 0}
.card{background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.13);border-radius:20px;padding:18px;backdrop-filter:blur(12px);box-shadow:0 18px 40px rgba(0,0,0,.35)}
.kpis .v{font-size:clamp(26px,3.4vw,38px);font-weight:800;color:#e08a4c;overflow-wrap:anywhere}
.kpis .l{color:#aeb9cc;font-size:13px;text-transform:uppercase;letter-spacing:.07em;margin-top:4px}
h2{font-size:20px;margin:8px 0 4px}.hint{color:#aeb9cc;margin:0 0 14px;line-height:1.5}
table{width:100%;border-collapse:collapse}.tbl{overflow-x:auto}
th,td{text-align:left;padding:11px 10px;border-bottom:1px solid rgba(255,255,255,.09);white-space:nowrap}
th{color:#93a2ba;font-size:12px;text-transform:uppercase;letter-spacing:.07em}
.badge{padding:4px 11px;border-radius:999px;font-size:12px;font-weight:700;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16)}
.badge.critical,.badge.unstable,.badge.bottleneck{color:#fda4af;border-color:#f43f5e}
.badge.warn,.badge.reorder,.badge.excess,.badge.dead{color:#fde68a;border-color:#f59e0b}
.badge.ok,.badge.stable{color:#86efac;border-color:#22c55e}
.meter{height:10px;background:rgba(255,255,255,.09);border-radius:99px;overflow:hidden;min-width:110px}
.meter i{display:block;height:100%;background:linear-gradient(90deg,#b87333,#e08a4c);border-radius:99px}
.btn{border:0;cursor:pointer;font-weight:800;padding:11px 20px;border-radius:999px;background:linear-gradient(135deg,#e08a4c,#b87333);color:#10131c}
.note{color:#93a2ba;line-height:1.55;margin-top:20px;font-size:14px}
input[type=range]{width:100%;accent-color:#e08a4c}
.zone{display:grid;grid-template-columns:minmax(120px,1fr) 2fr auto;gap:12px;align-items:center;width:100%;text-align:left;background:transparent;border:0;color:inherit;padding:10px 6px;cursor:pointer;border-radius:12px}.zone:hover{background:rgba(255,255,255,.05)}.zone .bar{height:16px;background:rgba(255,255,255,.09);border-radius:99px;overflow:hidden}.zone .bar i{display:block;height:100%;background:linear-gradient(90deg,#b87333,#e08a4c)}.zone.hot .bar i{background:linear-gradient(90deg,#e08a4c,#f43f5e)}#detail{margin-top:14px;color:#e7c9ae;line-height:1.6}
@media(max-width:640px){.wrap{padding:20px 14px 36px}th,td{padding:9px 7px}}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 1211 · 12xx</span>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<p class="hint" data-i18n="demo" style="margin-top:10px"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
</nav></header>
<section class="kpis" id="kpis"></section>
<section class="card"><h2 data-i18n="heroTitle"></h2><p class="hint" data-i18n="heroHint"></p>
<div id="hero"></div></section>
<section class="card" style="margin-top:16px"><h2 data-i18n="rows"></h2>
<div class="tbl"><table><thead><tr><th data-i18n="colName"></th><th data-i18n="colValue"></th>
<th data-i18n="colDetail"></th><th data-i18n="colStatus"></th><th></th></tr></thead>
<tbody id="rows"></tbody></table></div>
<p style="margin:16px 0 0"><button class="btn" id="reload" data-i18n="reload"></button></p></section>
<p class="note" data-i18n="note"></p></div>
<script>
const I18N={"en": {"demo": "Offline demo · fictional data · 2026-12-17", "reload": "Reload demo", "rows": "Details", "note": "Local and private: this page talks only to 127.0.0.1. Figures come from the numbers you provide — check them before deciding.", "colName": "Name", "colValue": "Main figure", "colDetail": "Detail", "colStatus": "Status", "st_ok": "OK", "st_warn": "Watch", "st_critical": "Critical", "st_excess": "Excess", "st_reorder": "Reorder", "st_unstable": "Unstable queue", "st_stable": "Stable", "st_bottleneck": "Bottleneck", "st_dead": "Dead stock", "lang": "Language", "loading": "Loading…", "title": "Inventory Consultant", "subtitle": "Diagnose warehouse bottlenecks and get ranked fixes: utilization, backlog days, error rate and a bottleneck score per zone.", "heroTitle": "Bottleneck map", "heroHint": "Copper bars are zone utilization. Click a zone to see its diagnosis and suggested fix.", "k1": "Zones", "k2": "Bottleneck", "k3": "Flow / day", "k4": "Weighted error"}, "pt": {"demo": "Demo offline · dados fictícios · 2026-12-17", "reload": "Recarregar demo", "rows": "Detalhes", "note": "Local e privado: esta página fala só com 127.0.0.1. Os números vêm dos dados que você fornece — confira antes de decidir.", "colName": "Nome", "colValue": "Número principal", "colDetail": "Detalhe", "colStatus": "Estado", "st_ok": "OK", "st_warn": "Atenção", "st_critical": "Crítico", "st_excess": "Excesso", "st_reorder": "Repor", "st_unstable": "Fila instável", "st_stable": "Estável", "st_bottleneck": "Gargalo", "st_dead": "Estoque parado", "lang": "Idioma", "loading": "Carregando…", "title": "Consultor de Estoque", "subtitle": "Diagnostique gargalos do armazém e receba correções ordenadas: utilização, dias de fila, taxa de erro e nota de gargalo por zona.", "heroTitle": "Mapa de gargalos", "heroHint": "As barras de cobre são a utilização de cada zona. Clique numa zona para ver o diagnóstico e a correção sugerida.", "k1": "Zonas", "k2": "Gargalo", "k3": "Fluxo / dia", "k4": "Erro ponderado"}, "es": {"demo": "Demo sin conexión · datos ficticios · 2026-12-17", "reload": "Recargar demo", "rows": "Detalles", "note": "Local y privado: esta página habla solo con 127.0.0.1. Las cifras vienen de los datos que aportas — revísalas antes de decidir.", "colName": "Nombre", "colValue": "Cifra principal", "colDetail": "Detalle", "colStatus": "Estado", "st_ok": "OK", "st_warn": "Atención", "st_critical": "Crítico", "st_excess": "Exceso", "st_reorder": "Reponer", "st_unstable": "Cola inestable", "st_stable": "Estable", "st_bottleneck": "Cuello de botella", "st_dead": "Stock inmovilizado", "lang": "Idioma", "loading": "Cargando…", "title": "Consultor de Inventario", "subtitle": "Diagnostica cuellos de botella del almacén y recibe correcciones ordenadas: utilización, días de cola, tasa de error y nota de cuello de botella por zona.", "heroTitle": "Mapa de cuellos de botella", "heroHint": "Las barras de cobre son la utilización de cada zona. Haz clic en una zona para ver su diagnóstico y la corrección sugerida.", "k1": "Zonas", "k2": "Cuello de botella", "k3": "Flujo / día", "k4": "Error ponderado"}};
let lang=localStorage.getItem("ara1211-lang")||"en";
if(!I18N[lang])lang="en";
let DATA=null;
const t=k=>(I18N[lang]&&I18N[lang][k])||I18N.en[k]||k;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]))}
function apply(){
 document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.title=t("title");
 document.querySelectorAll("[data-i18n]").forEach(el=>el.textContent=t(el.dataset.i18n));
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(DATA)render();
}
function render(){
 document.getElementById("kpis").innerHTML=DATA.kpis.map(k=>
  '<div class="card"><div class="v">'+esc(k.v)+'</div><div class="l">'+esc(t(k.k))+'</div></div>').join("");
 document.getElementById("rows").innerHTML=DATA.rows.map(r=>
  "<tr><td><strong>"+esc(r.name)+"</strong></td><td>"+esc(r.value)+"</td><td>"+esc(r.detail)+
  '</td><td><span class="badge '+esc(r.status)+'">'+esc(t("st_"+r.status))+
  '</span></td><td><div class="meter"><i style="width:'+Math.max(0,Math.min(100,r.fill))+'%"></i></div></td></tr>').join("");
 renderHero(DATA);
}

function renderHero(data){
 const h=document.getElementById("hero");
 h.innerHTML=data.rows.map(function(r,i){
  return '<button class="zone'+(r.fill>92?" hot":"")+'" data-i="'+i+'"><strong>'+esc(r.name)+
   '</strong><span class="bar"><i style="width:'+Math.min(100,r.fill)+'%"></i></span><span>'+
   esc(r.value)+"</span></button>";}).join("")+'<p id="detail"></p>';
 h.querySelectorAll(".zone").forEach(function(b){b.onclick=function(){
  const r=data.rows[+b.dataset.i];
  document.getElementById("detail").textContent=r.name+" — "+r.detail+" · "+t("st_"+r.status);};});
 const first=h.querySelector(".zone"); if(first)first.click();
}

async function load(){
 const r=await fetch("/api/demo"); DATA=await r.json(); render();
}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{
 lang=b.dataset.lang; localStorage.setItem("ara1211-lang",lang); apply();});
document.getElementById("reload").onclick=load;
apply(); load();
</script></body></html>
"#;
