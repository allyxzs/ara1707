//! Trilingual page for ARA 1707 (EN default, PT, ES) — power curve hill.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1707 — Cycling Power Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#7f1d1d,transparent),radial-gradient(800px 500px at 110% 110%,#450a0a,transparent),#140606;color:#fff1f2}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px);flex-wrap:wrap}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffe4e6;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f87171,#fb923c);color:#450a0a}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#fecaca;max-width:760px;line-height:1.55}
.hero{position:relative;border-radius:30px;padding:24px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);backdrop-filter:blur(14px);overflow:hidden;margin-top:18px}
.hill{width:100%;height:230px;display:block}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:16px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.13);border-radius:22px;padding:18px}
.stat span{color:#fca5a5;font-size:13px;font-weight:800;letter-spacing:.08em;text-transform:uppercase}
.stat b{display:block;font-size:42px;margin-top:6px}
.zones{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;align-items:end;margin-top:18px}
.zone{border-radius:20px 20px 14px 14px;padding:16px;background:linear-gradient(180deg,rgba(248,113,113,.55),rgba(248,113,113,.12));border:1px solid rgba(248,113,113,.5)}
.zone b{font-size:28px;display:block}.zone small{color:#fecaca}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;margin-top:18px;backdrop-filter:blur(12px)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
label{font-size:14px;color:#fecaca;display:block}input{width:100%;margin-top:6px;padding:12px;border-radius:14px;border:1px solid rgba(255,255,255,.22);background:#1c0808;color:#fff1f2;font-size:17px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#f87171,#fb923c);color:#450a0a;cursor:pointer;margin-top:16px}
.note{color:#fca5a5;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1707</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="hero">
<svg class="hill" viewBox="0 0 900 230" preserveAspectRatio="none" aria-hidden="true"><path d="M0 210 C260 210 360 40 640 28 L900 18 L900 230 L0 230 Z" fill="rgba(248,113,113,.18)"/><path d="M0 210 C260 210 360 40 640 28 L900 18" fill="none" stroke="#f87171" stroke-width="6" stroke-linecap="round"/><circle id="rider" cx="430" cy="92" r="13" fill="#fff" stroke="#f87171" stroke-width="5"/></svg>
<div class="stats">
<div class="stat"><span data-i18n="ftp"></span><b id="ftp">–</b></div>
<div class="stat"><span data-i18n="wkg"></span><b id="wkg">–</b></div>
<div class="stat"><span data-i18n="climbtime"></span><b id="ctime">–</b></div>
<div class="stat"><span data-i18n="vam"></span><b id="vam">–</b></div>
</div>
<h2 data-i18n="zones"></h2><div class="zones" id="zones"></div>
</section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<div class="grid">
<label><span data-i18n="ftp"></span><input id="in-ftp" type="number" value="250"></label>
<label><span data-i18n="weight"></span><input id="in-weight" type="number" value="72"></label>
<label><span data-i18n="distance"></span><input id="in-dist" type="number" value="8" step="0.1"></label>
<label><span data-i18n="elevation"></span><input id="in-elev" type="number" value="480"></label>
<label><span data-i18n="power"></span><input id="in-power" type="number" value="260"></label>
</div>
<button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Cycling Power Lab",subtitle:"Power zones from your FTP, watts per kilo and a physics-based climb estimate up the power-curve hill — private and offline.",zones:"Power zones",try:"Your profile and climb",tryhint:"Adjust FTP, weight and the climb; the lab recomputes locally on your machine.",analyze:"Analyze",limits:"Honest limits: simplified physics (fixed bike mass, drag and rolling resistance) and common zone percentages. It does not replace a coach, power-meter calibration or medical guidance.",ftp:"FTP (W)",wkg:"W / kg",climbtime:"Climb time",vam:"VAM (m/h)",weight:"Weight (kg)",distance:"Climb (km)",elevation:"Elevation (m)",power:"Climb power (W)",recovery:"Recovery",endurance:"Endurance",tempo:"Tempo",threshold:"Threshold",vo2max:"VO2 max",anaerobic:"Anaerobic",ok:"Analysis updated.",err:"Invalid values — check the ranges."},
pt:{title:"Laboratório de Potência no Ciclismo",subtitle:"Zonas de potência a partir do seu FTP, watts por quilo e estimativa de subida com física simples na colina da curva de potência — privado e offline.",zones:"Zonas de potência",try:"Seu perfil e a subida",tryhint:"Ajuste FTP, peso e a subida; o laboratório recalcula localmente na sua máquina.",analyze:"Analisar",limits:"Limites honestos: física simplificada (massa da bike, arrasto e rolamento fixos) e percentuais de zona comuns. Não substitui treinador, calibração do medidor de potência nem orientação médica.",ftp:"FTP (W)",wkg:"W / kg",climbtime:"Tempo de subida",vam:"VAM (m/h)",weight:"Peso (kg)",distance:"Subida (km)",elevation:"Elevação (m)",power:"Potência na subida (W)",recovery:"Recuperação",endurance:"Resistência",tempo:"Ritmo",threshold:"Limiar",vo2max:"VO2 máx",anaerobic:"Anaeróbico",ok:"Análise atualizada.",err:"Valores inválidos — confira as faixas."},
es:{title:"Laboratorio de Potencia en Ciclismo",subtitle:"Zonas de potencia desde tu FTP, vatios por kilo y una estimación de subida con física simple en la colina de la curva de potencia — privado y sin conexión.",zones:"Zonas de potencia",try:"Tu perfil y la subida",tryhint:"Ajusta FTP, peso y la subida; el laboratorio recalcula localmente en tu máquina.",analyze:"Analizar",limits:"Límites honestos: física simplificada (masa de la bici, arrastre y rodadura fijos) y porcentajes de zona comunes. No sustituye a un entrenador, la calibración del potenciómetro ni la orientación médica.",ftp:"FTP (W)",wkg:"W / kg",climbtime:"Tiempo de subida",vam:"VAM (m/h)",weight:"Peso (kg)",distance:"Subida (km)",elevation:"Desnivel (m)",power:"Potencia en la subida (W)",recovery:"Recuperación",endurance:"Resistencia",tempo:"Ritmo",threshold:"Umbral",vo2max:"VO2 máx",anaerobic:"Anaeróbico",ok:"Análisis actualizado.",err:"Valores no válidos — revisa los rangos."}};
let lang=localStorage.getItem("ara1707-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("ftp").textContent=data.ftp_w.toFixed(0)+" W";
 document.getElementById("wkg").textContent=data.w_per_kg.toFixed(2);
 document.getElementById("ctime").textContent=data.climb.time_min.toFixed(1)+" min";
 document.getElementById("vam").textContent=data.climb.vam_m_h.toFixed(0);
 document.getElementById("zones").innerHTML=data.zones.map((z,i)=>'<div class="zone" style="min-height:'+(110+i*26)+'px"><small>Z'+z.zone+" · "+t[z.name]+'</small><b>'+z.low_w.toFixed(0)+"–"+z.high_w.toFixed(0)+' W</b><small>'+z.pct_low+"–"+z.pct_high+'% FTP</small></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1707-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{const body={ftp_w:+document.getElementById("in-ftp").value,weight_kg:+document.getElementById("in-weight").value,climb_distance_km:+document.getElementById("in-dist").value,climb_elevation_m:+document.getElementById("in-elev").value,climb_power_w:+document.getElementById("in-power").value};
 try{const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
