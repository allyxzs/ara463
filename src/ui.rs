//! O teatro: página única, sem fontes nem CDN externos.
//! Palco com cortina de veludo, marionetes SVG penduradas por fios em
//! varões de madeira e o painel de bastidores para dirigir a peça.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 463 · Dublê — teatro de marionetes de APIs</title>
<style>
  :root{
    --veludo:#6d1420; --veludo-claro:#93202f; --veludo-escuro:#470c15;
    --madeira:#4a3220; --madeira-clara:#6b4a2c; --papel:#f3e9d2; --papel-escuro:#e4d5ae;
    --tinta:#2b1d12; --ouro:#c9a227; --foco:#ffd968;
  }
  *{box-sizing:border-box}
  body{margin:0;background:#241611;color:var(--tinta);
    font-family:Georgia,"Times New Roman",Times,serif}
  :focus-visible{outline:3px solid var(--foco);outline-offset:2px}
  header.cartaz{text-align:center;color:var(--papel);padding:1.1rem 1rem .4rem}
  header.cartaz .companhia{letter-spacing:.35em;font-size:.72rem;text-transform:uppercase;color:var(--ouro)}
  header.cartaz h1{margin:.15rem 0;font-size:2.6rem;font-variant:small-caps;letter-spacing:.06em}
  header.cartaz p{margin:0;font-style:italic;color:#d8c49a}
  main{display:grid;grid-template-columns:minmax(0,1fr) 340px;gap:0;max-width:1240px;margin:1rem auto 2rem;
    border:10px solid var(--madeira);border-radius:6px;overflow:hidden;background:#180d08;
    box-shadow:0 18px 50px rgba(0,0,0,.55)}
  @media (max-width:900px){main{grid-template-columns:1fr}}
  /* ---------- palco ---------- */
  section.palco{position:relative;background:
      radial-gradient(ellipse 90% 55% at 50% 0%, #ffe9b0 0%, #e8cf8f 26%, transparent 62%),
      linear-gradient(#3a2417,#241611 70%);
    min-height:560px;padding:0 3.4rem 1rem}
  .sanca{height:64px;margin:0 -3.4rem;background:
      repeating-linear-gradient(90deg,var(--veludo-escuro) 0 14px,var(--veludo-claro) 14px 30px,var(--veludo) 30px 46px);
    border-bottom:6px solid var(--ouro);border-radius:0 0 50% 50%/0 0 26px 26px}
  .cortina{position:absolute;top:0;bottom:0;width:3.4rem;z-index:2;
    background:repeating-linear-gradient(90deg,var(--veludo-escuro) 0 9px,var(--veludo-claro) 9px 20px,var(--veludo) 20px 30px)}
  .cortina.esq{left:0;border-radius:0 0 60% 0}
  .cortina.dir{right:0;border-radius:0 0 0 60%}
  .assoalho{position:absolute;left:0;right:0;bottom:0;height:74px;
    background:repeating-linear-gradient(0deg,#5a3d22 0 12px,#4a3220 12px 14px),
               repeating-linear-gradient(90deg,transparent 0 118px,rgba(0,0,0,.35) 118px 120px);
    border-top:4px solid #2e1d10}
  #elenco{position:relative;z-index:1;display:flex;flex-wrap:wrap;gap:1.2rem 1.6rem;
    justify-content:center;padding:1.4rem 0 5.5rem}
  figure.boneco{margin:0;width:132px;text-align:center;color:var(--papel)}
  figure.boneco svg{width:132px;height:196px;overflow:visible}
  figure.boneco figcaption{font-size:.82rem;line-height:1.25}
  figure.boneco .placa{display:inline-block;background:var(--papel);color:var(--tinta);
    border:1px solid #b39b62;border-radius:3px;padding:.12rem .45rem;margin-top:.25rem;
    font-family:"Courier New",Courier,monospace;font-size:.74rem;word-break:break-all}
  .palco-vazio{color:#e8d9b0;font-style:italic;text-align:center;padding:3rem 1rem}
  /* ---------- bastidores ---------- */
  aside.bastidores{background:
      repeating-linear-gradient(90deg,var(--madeira) 0 46px,var(--madeira-clara) 46px 48px);
    color:var(--papel);padding:1rem 1.1rem 1.4rem}
  aside.bastidores h2{font-variant:small-caps;letter-spacing:.08em;margin:.2rem 0 .7rem;
    border-bottom:2px solid var(--ouro);padding-bottom:.3rem;font-size:1.15rem}
  aside.bastidores label{display:block;font-size:.82rem;margin:.55rem 0 .2rem;color:#ecd9a8}
  aside.bastidores input,aside.bastidores select,aside.bastidores textarea{
    width:100%;padding:.42rem .5rem;border:1px solid #2e1d10;border-radius:3px;
    background:var(--papel);color:var(--tinta);font:inherit;font-size:.9rem}
  aside.bastidores textarea{font-family:"Courier New",Courier,monospace;font-size:.8rem;min-height:64px}
  .linha{display:grid;grid-template-columns:1fr 1fr;gap:.6rem}
  button{background:var(--veludo);color:#ffeec2;border:2px solid var(--ouro);border-radius:4px;
    padding:.5rem .9rem;font:inherit;font-variant:small-caps;letter-spacing:.05em;cursor:pointer;margin-top:.8rem}
  button:hover{background:var(--veludo-claro)}
  button.secundario{background:transparent}
  #aviso{min-height:1.3em;font-style:italic;color:#ffe9b0;font-size:.88rem;margin-top:.5rem}
  /* roteiro datilografado */
  .roteiro{background:var(--papel);color:var(--tinta);border-radius:2px;padding:.8rem .9rem;
    font-family:"Courier New",Courier,monospace;font-size:.8rem;line-height:1.55;
    box-shadow:2px 3px 0 rgba(0,0,0,.35);max-height:300px;overflow:auto}
  .roteiro .cena{white-space:pre-wrap;word-break:break-all}
  .roteiro .vazio{font-style:italic}
  footer{text-align:center;color:#b39b62;font-size:.85rem;padding-bottom:1.6rem;font-style:italic}
</style>
</head>
<body>
<header class="cartaz">
  <div class="companhia">Companhia ARA apresenta</div>
  <h1>Dublê</h1>
  <p>o teatro de marionetes das suas APIs — cada rota, um boneco; cada requisição, uma cena</p>
</header>

<main>
  <section class="palco" aria-label="Palco com as rotas em cena">
    <div class="sanca" aria-hidden="true"></div>
    <div class="cortina esq" aria-hidden="true"></div>
    <div class="cortina dir" aria-hidden="true"></div>
    <div id="elenco" aria-live="polite"></div>
    <div class="assoalho" aria-hidden="true"></div>
  </section>

  <aside class="bastidores" aria-label="Bastidores">
    <h2>Bastidores — novo boneco</h2>
    <form id="form-rota">
      <label for="f-nome">Nome do boneco</label>
      <input id="f-nome" name="nome" placeholder="Ex.: Lista de usuários">
      <div class="linha">
        <div>
          <label for="f-metodo">Figurino (método)</label>
          <select id="f-metodo" name="metodo">
            <option>GET</option><option>POST</option><option>PUT</option>
            <option>PATCH</option><option>DELETE</option><option>HEAD</option><option>OPTIONS</option>
          </select>
        </div>
        <div>
          <label for="f-status">Status</label>
          <input id="f-status" name="status" type="number" min="100" max="599" value="200">
        </div>
      </div>
      <label for="f-caminho">Caminho (use :id para parâmetro)</label>
      <input id="f-caminho" name="caminho" required placeholder="/api/usuarios/:id">
      <label for="f-atraso">Atraso dramático (ms)</label>
      <input id="f-atraso" name="atraso_ms" type="number" min="0" max="60000" value="0">
      <label for="f-corpo">Fala do boneco (corpo da resposta)</label>
      <textarea id="f-corpo" name="corpo" placeholder='{"id":"{{id}}","duble":true}'></textarea>
      <button type="submit">Pendurar no varão</button>
    </form>
    <p id="aviso" role="status"></p>

    <h2>Direção da peça</h2>
    <form id="form-modo">
      <label for="m-modo">Modo</label>
      <select id="m-modo" name="modo">
        <option value="mock">Mock — bonecos respondem</option>
        <option value="gravar">Gravar — proxy e salva em arquivo</option>
        <option value="replay">Replay — responde da gravação</option>
      </select>
      <label for="m-url">URL de origem (só no gravar, http://)</label>
      <input id="m-url" name="url" placeholder="http://127.0.0.1:8080">
      <label for="m-arquivo">Arquivo de gravação</label>
      <input id="m-arquivo" name="arquivo" placeholder="gravacao.json">
      <button type="submit" class="secundario">Trocar o modo</button>
    </form>

    <h2>Roteiro — cenas recentes</h2>
    <div class="roteiro" id="roteiro" aria-live="polite"><span class="vazio">(silêncio na plateia… nenhuma cena ainda)</span></div>
  </aside>
</main>
<footer>ARA 463 · Dublê — escuta só em 127.0.0.1:4630; segredos gravados são mascarados antes de ir ao disco.</footer>

<script>
"use strict";
const FIGURINO = {GET:"#2e6b4f",POST:"#274b73",PUT:"#7a5c1e",PATCH:"#5b3a75",
                  DELETE:"#93202f",HEAD:"#555049",OPTIONS:"#555049"};
function esc(s){return String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));}
function boneco(rota){
  const cor = FIGURINO[rota.metodo] || "#555049";
  return `<figure class="boneco">
  <svg viewBox="0 0 132 196" role="img" aria-label="Marionete ${esc(rota.nome)}">
    <rect x="16" y="6" width="100" height="7" rx="3" fill="#6b4a2c"/>
    <rect x="60" y="0" width="12" height="20" rx="3" fill="#4a3220"/>
    <g stroke="#e8d9b0" stroke-width="1.1">
      <line x1="26" y1="13" x2="34" y2="104"/><line x1="106" y1="13" x2="98" y2="104"/>
      <line x1="66" y1="13" x2="66" y2="52"/>
      <line x1="44" y1="13" x2="56" y2="158"/><line x1="88" y1="13" x2="76" y2="158"/>
    </g>
    <circle cx="66" cy="66" r="15" fill="#e9c496" stroke="#8a5a33" stroke-width="1.6"/>
    <path d="M51 62 q15 -16 30 0 l0 -6 q-15 -10 -30 0 z" fill="${cor}"/>
    <circle cx="60" cy="65" r="1.8" fill="#2b1d12"/><circle cx="72" cy="65" r="1.8" fill="#2b1d12"/>
    <path d="M60 74 q6 4 12 0" fill="none" stroke="#8a3b2e" stroke-width="1.8"/>
    <path d="M52 84 L80 84 L88 128 L44 128 Z" fill="${cor}" stroke="#2b1d12" stroke-width="1.4"/>
    <circle cx="66" cy="96" r="2.4" fill="#c9a227"/><circle cx="66" cy="108" r="2.4" fill="#c9a227"/>
    <line x1="54" y1="90" x2="34" y2="106" stroke="${cor}" stroke-width="7" stroke-linecap="round"/>
    <line x1="78" y1="90" x2="98" y2="106" stroke="${cor}" stroke-width="7" stroke-linecap="round"/>
    <line x1="58" y1="128" x2="56" y2="160" stroke="#3a2c1c" stroke-width="7" stroke-linecap="round"/>
    <line x1="74" y1="128" x2="76" y2="160" stroke="#3a2c1c" stroke-width="7" stroke-linecap="round"/>
    <ellipse cx="53" cy="164" rx="8" ry="3.4" fill="#2b1d12"/>
    <ellipse cx="79" cy="164" rx="8" ry="3.4" fill="#2b1d12"/>
  </svg>
  <figcaption>${esc(rota.nome)}<br>
    <span class="placa">${esc(rota.metodo)} ${esc(rota.caminho)} → ${esc(rota.status)}${rota.atraso_ms? " · "+esc(rota.atraso_ms)+"ms":""}</span>
  </figcaption></figure>`;
}
async function carregarElenco(){
  const r = await fetch("/api/rotas"); const dados = await r.json();
  const palco = document.getElementById("elenco");
  palco.innerHTML = dados.rotas.length
    ? dados.rotas.map(boneco).join("")
    : '<p class="palco-vazio">Palco vazio — pendure o primeiro boneco nos bastidores.</p>';
}
async function carregarRoteiro(){
  const r = await fetch("/api/cenas"); const dados = await r.json();
  const el = document.getElementById("roteiro");
  el.innerHTML = dados.cenas.length
    ? dados.cenas.map((c,i)=>`<div class="cena">CENA ${i+1}. ${esc(c.metodo)} ${esc(c.caminho)} → ${esc(c.status)} (${esc(c.origem)})</div>`).join("")
    : '<span class="vazio">(silêncio na plateia… nenhuma cena ainda)</span>';
}
document.getElementById("form-rota").addEventListener("submit", async ev=>{
  ev.preventDefault();
  const f = new FormData(ev.target);
  const rota = {nome:f.get("nome")||undefined, metodo:f.get("metodo"), caminho:f.get("caminho"),
    status:Number(f.get("status")), atraso_ms:Number(f.get("atraso_ms")), corpo:f.get("corpo")};
  const r = await fetch("/api/rotas",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(rota)});
  const dados = await r.json();
  document.getElementById("aviso").textContent = r.ok
    ? "Boneco pendurado: " + dados.rota.nome + "."
    : "Não deu: " + (dados.erro || r.status);
  if(r.ok){ ev.target.reset(); document.getElementById("f-status").value=200; document.getElementById("f-atraso").value=0; carregarElenco(); }
});
document.getElementById("form-modo").addEventListener("submit", async ev=>{
  ev.preventDefault();
  const f = new FormData(ev.target);
  const r = await fetch("/api/modo",{method:"POST",headers:{"Content-Type":"application/json"},
    body:JSON.stringify({modo:f.get("modo"), url:f.get("url")||undefined, arquivo:f.get("arquivo")||undefined})});
  const dados = await r.json();
  document.getElementById("aviso").textContent = r.ok
    ? "Modo agora: " + dados.modo + "."
    : "Não deu: " + (dados.erro || r.status);
});
carregarElenco(); carregarRoteiro();
setInterval(carregarRoteiro, 3000);
</script>
</body>
</html>
"##;
